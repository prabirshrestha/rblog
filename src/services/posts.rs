use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use laravel::config::Section;
use laravel::container::singleton;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::config::blog::Blog;
use crate::models::Post;

/// How long the directory must stay quiet before a change reloads the posts, so a burst of
/// writes, such as a git pull, reloads once.
const DEBOUNCE: Duration = Duration::from_millis(250);

/// How long a new watch gets to start before the posts are reloaded once more.
const SETTLE: Duration = Duration::from_secs(1);

/// The posts the blog serves, kept in memory, so requests never read post files. When watching
/// is on, a file watcher reloads the posts after the posts directory changes. It also watches the
/// parent of each symlink in the path, so a swapped symlink, as git-sync makes, reloads them too.
pub struct Posts {
    current: Arc<RwLock<Arc<Catalog>>>,
    events: Option<Sender<Message>>,
}

/// A loaded set of posts.
pub struct Catalog {
    posts: HashMap<String, Post>,
    published: Vec<String>,
}

enum Message {
    Changed(notify::Result<notify::Event>),
    Stop,
}

#[singleton]
async fn posts(blog: Section<Blog>) -> laravel::Result<Posts> {
    // Resolve a relative directory against APP_BASE_PATH, like Laravel does for `public` and `resources`.
    let dir = laravel::config().app.base_path.join(&blog.posts_dir);
    Posts::new(dir, blog.watch)
}

impl Posts {
    pub fn new(dir: PathBuf, watch: bool) -> laravel::Result<Self> {
        let current = Arc::new(RwLock::new(Arc::new(load(&dir)?)));
        let events = if watch {
            start_watcher(dir, current.clone())
        } else {
            None
        };

        Ok(Self { current, events })
    }

    /// Returns the current posts.
    pub fn current(&self) -> Arc<Catalog> {
        self.current.read().unwrap().clone()
    }
}

impl Drop for Posts {
    fn drop(&mut self) {
        if let Some(events) = &self.events {
            let _ = events.send(Message::Stop);
        }
    }
}

/// Starts watching on a background thread. When the directory can't be watched, logs a warning
/// and returns `None`, so the posts loaded at startup keep being served.
fn start_watcher(dir: PathBuf, current: Arc<RwLock<Arc<Catalog>>>) -> Option<Sender<Message>> {
    let (events, receiver) = mpsc::channel();
    // Resolve the symlink before watching, so a swap that happens while the thread starts is
    // seen as a change.
    let resolved = std::fs::canonicalize(&dir).ok();
    let watcher = match watch(&dir, &events) {
        Ok(watcher) => watcher,
        Err(error) => {
            tracing::warn!(?dir, %error, "cannot watch posts; changes need a restart");
            return None;
        }
    };

    let thread_events = events.clone();
    let spawned = std::thread::Builder::new()
        .name("posts-watcher".into())
        .spawn(move || run(dir, resolved, current, watcher, thread_events, receiver));
    if let Err(error) = spawned {
        tracing::warn!(%error, "cannot start the posts watcher; changes need a restart");
        return None;
    }

    Some(events)
}

/// Watches the directory recursively and the parent of each symlink in its path.
fn watch(dir: &Path, events: &Sender<Message>) -> notify::Result<RecommendedWatcher> {
    let events = events.clone();
    let mut watcher = notify::recommended_watcher(move |event| {
        let _ = events.send(Message::Changed(event));
    })?;
    watcher.watch(dir, RecursiveMode::Recursive)?;
    for parent in symlink_parents(dir) {
        if let Err(error) = watcher.watch(&parent, RecursiveMode::NonRecursive) {
            tracing::warn!(?parent, %error, "cannot watch a symlink's parent");
        }
    }

    Ok(watcher)
}

fn run(
    dir: PathBuf,
    mut resolved: Option<PathBuf>,
    current: Arc<RwLock<Arc<Catalog>>>,
    mut watcher: RecommendedWatcher,
    events: Sender<Message>,
    receiver: Receiver<Message>,
) {
    loop {
        match receiver.recv() {
            // Reading the directory makes access events, so they'd reload the posts forever.
            Ok(Message::Changed(Ok(event))) if matches!(event.kind, EventKind::Access(_)) => continue,
            Ok(Message::Changed(Ok(_))) => {}
            Ok(Message::Changed(Err(error))) => {
                tracing::warn!(?dir, %error, "posts watcher error");
                continue;
            }
            Ok(Message::Stop) | Err(_) => return,
        }

        // Wait until the directory stays quiet, then reload once.
        loop {
            match receiver.recv_timeout(DEBOUNCE) {
                Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(Message::Changed(_)) => {}
                Err(RecvTimeoutError::Timeout) => break,
            }
        }

        // After a symlink swap, the old watch follows the old directory, so watch the new one.
        // Watch it before reloading, so a change made during the reload isn't missed.
        let now = std::fs::canonicalize(&dir).ok();
        let rewatched = now != resolved;
        if rewatched {
            resolved = now;
            match watch(&dir, &events) {
                // Replacing the watcher drops the old one, which stops its watches.
                Ok(new) => drop(std::mem::replace(&mut watcher, new)),
                Err(error) => tracing::warn!(?dir, %error, "cannot watch the new posts directory"),
            }
        }

        reload(&dir, &current);

        // A new watch can miss changes made while it starts, such as on macOS, so reload once
        // more after it settles.
        if rewatched {
            match receiver.recv_timeout(SETTLE) {
                Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                // A change starts the normal debounce on the next pass.
                Ok(Message::Changed(_)) => {
                    let _ = events.send(Message::Changed(Ok(notify::Event::default())));
                }
                Err(RecvTimeoutError::Timeout) => reload(&dir, &current),
            }
        }
    }
}

fn reload(dir: &Path, current: &RwLock<Arc<Catalog>>) {
    match load(dir) {
        Ok(catalog) => {
            *current.write().unwrap() = Arc::new(catalog);
            tracing::info!(?dir, "reloaded posts");
        }
        // Keep serving the last good posts until the files are fixed.
        Err(error) => tracing::warn!(?dir, %error, "cannot reload posts"),
    }
}

/// The parent directory of each symlink in the path. Renaming a symlink, as git-sync does to swap
/// it, changes its parent.
fn symlink_parents(path: &Path) -> Vec<PathBuf> {
    let mut parents = Vec::new();
    let mut current = path.to_path_buf();
    loop {
        let is_symlink = std::fs::symlink_metadata(&current).is_ok_and(|metadata| metadata.is_symlink());
        if is_symlink
            && let Some(parent) = current.parent()
            && !parents.iter().any(|known| known == parent)
        {
            parents.push(parent.to_path_buf());
        }
        if !current.pop() {
            return parents;
        }
    }
}

fn load(dir: &Path) -> laravel::Result<Catalog> {
    Catalog::load(dir).map_err(|error| laravel::Error::msg(format!("cannot load posts from {dir:?}: {error}")))
}

impl Catalog {
    pub fn load(dir: &Path) -> laravel::Result<Self> {
        let posts = Post::load_all(dir)?;

        let mut dated: Vec<&Post> = posts.values().filter(|post| post.date.is_some()).collect();
        dated.sort_by_key(|post| std::cmp::Reverse(post.date));
        let published = dated.into_iter().map(|post| post.slug.clone()).collect();

        Ok(Self { posts, published })
    }

    pub fn published(&self) -> Vec<&Post> {
        self.published.iter().filter_map(|slug| self.posts.get(slug)).collect()
    }

    pub fn find(&self, slug: &str) -> Option<&Post> {
        self.posts.get(slug)
    }
}
