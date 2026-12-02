use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use laravel::config::Section;
use laravel::container::singleton;

use crate::config::blog::Blog;
use crate::models::Post;

/// The posts the blog serves. When reloading is on, the posts directory is checked at most once
/// per interval, on the next request, and reloaded if any file changed. This also catches a
/// symlinked directory being swapped, as git-sync does.
pub struct Posts {
    dir: PathBuf,
    interval: Option<Duration>,
    current: RwLock<Arc<Catalog>>,
    last_check: Mutex<(Instant, u64)>,
}

/// A loaded set of posts.
pub struct Catalog {
    posts: HashMap<String, Post>,
    published: Vec<String>,
}

#[singleton]
async fn posts(blog: Section<Blog>) -> laravel::Result<Posts> {
    // Resolve a relative directory against APP_BASE_PATH, like Laravel does for `public` and `resources`.
    let dir = laravel::config().app.base_path.join(&blog.posts_dir);
    let interval = (blog.reload_interval > 0).then(|| Duration::from_secs(blog.reload_interval));
    Posts::new(dir, interval)
}

impl Posts {
    pub fn new(dir: PathBuf, interval: Option<Duration>) -> laravel::Result<Self> {
        let catalog = load(&dir)?;
        let fingerprint = fingerprint(&dir);

        Ok(Self {
            dir,
            interval,
            current: RwLock::new(Arc::new(catalog)),
            last_check: Mutex::new((Instant::now(), fingerprint)),
        })
    }

    /// Returns the current posts, reloading them first if the directory changed.
    pub fn current(&self) -> Arc<Catalog> {
        if let Some(interval) = self.interval {
            self.reload_if_changed(interval);
        }
        self.current.read().unwrap().clone()
    }

    fn reload_if_changed(&self, interval: Duration) {
        // One request checks at a time; the others keep serving the current posts.
        let Ok(mut last_check) = self.last_check.try_lock() else {
            return;
        };
        if last_check.0.elapsed() < interval {
            return;
        }
        last_check.0 = Instant::now();

        let fingerprint = fingerprint(&self.dir);
        if fingerprint == last_check.1 {
            return;
        }
        last_check.1 = fingerprint;

        match load(&self.dir) {
            Ok(catalog) => {
                *self.current.write().unwrap() = Arc::new(catalog);
                tracing::info!(dir = ?self.dir, "reloaded posts");
            }
            // Keep serving the last good posts until the files are fixed.
            Err(error) => tracing::warn!(dir = ?self.dir, %error, "cannot reload posts"),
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

/// Hashes the resolved directory and the path, size, and modified time of every file under it.
fn fingerprint(dir: &Path) -> u64 {
    let mut hasher = DefaultHasher::new();
    std::fs::canonicalize(dir).ok().hash(&mut hasher);
    hash_dir(dir, &mut hasher);
    hasher.finish()
}

fn hash_dir(dir: &Path, hasher: &mut DefaultHasher) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    paths.sort();

    for path in paths {
        let Ok(metadata) = std::fs::metadata(&path) else {
            continue;
        };
        path.hash(hasher);
        if metadata.is_dir() {
            hash_dir(&path, hasher);
        } else {
            metadata.len().hash(hasher);
            metadata.modified().ok().hash(hasher);
        }
    }
}
