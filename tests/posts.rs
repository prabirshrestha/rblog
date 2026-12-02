use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use app::models::Post;
use app::services::posts::{Catalog, Posts};

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("rblog-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn write(&self, path: &str, content: &str) -> &Self {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
        self
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn derives_slug_from_title() {
    let post = Post::parse("---\ntitle: Hello World Again\n---\nBody").unwrap();

    assert_eq!(post.slug, "hello-world-again");
    assert_eq!(post.content, "Body");
}

#[test]
fn lowercases_explicit_slug() {
    let post = Post::parse("---\ntitle: T\nslug: ' My-Post '\nsubtitle: Sub\n---\nBody").unwrap();

    assert_eq!(post.slug, "my-post");
    assert_eq!(post.subtitle.as_deref(), Some("Sub"));
}

#[test]
fn rejects_post_without_front_matter() {
    assert!(Post::parse("# No front matter").is_err());
    assert!(Post::parse("---\ntitle: Unclosed").is_err());
    assert!(Post::parse("---\nsubtitle: no title\n---\nBody").is_err());
}

#[test]
fn renders_markdown_extensions() {
    let post = Post::parse("---\ntitle: T\n---\n~~gone~~\n\n| a |\n|---|\n| b |\n\n- [x] done").unwrap();

    assert!(post.html.contains("<del>gone</del>"));
    assert!(post.html.contains("<table>"));
    assert!(post.html.contains(r#"type="checkbox""#));
}

#[test]
fn orders_published_posts_newest_first_and_hides_undated() {
    let dir = TempDir::new("order");
    dir.write("old.md", "---\ntitle: Old\ndate: 2020-01-01T00:00:00Z\n---\nOld")
        .write("new.md", "---\ntitle: New\ndate: 2024-01-01T00:00:00Z\n---\nNew")
        .write("draft.md", "---\ntitle: Draft\n---\nDraft")
        .write("notes.txt", "ignored");

    let posts = Catalog::load(dir.path()).unwrap();
    let titles: Vec<&str> = posts.published().iter().map(|post| post.title.as_str()).collect();

    assert_eq!(titles, ["New", "Old"]);
    assert!(posts.find("draft").is_some(), "undated posts stay reachable by URL");
    assert!(posts.find("notes").is_none());
}

#[test]
fn loads_directory_posts_with_attachments() {
    let dir = TempDir::new("attachments");
    dir.write(
        "trip/post.md",
        "---\ntitle: Trip\ndate: 2024-01-01T00:00:00Z\n---\n![x](./photo.jpg)",
    )
    .write("trip/photo.jpg", "jpg");

    let posts = Catalog::load(dir.path()).unwrap();
    let post = posts.find("trip").unwrap();

    assert_eq!(post.attachments.len(), 1);
    assert!(post.attachments["photo.jpg"].path.ends_with("trip/photo.jpg"));
}

#[test]
fn rejects_duplicate_slugs_and_empty_post_directories() {
    let dir = TempDir::new("duplicate");
    dir.write("a.md", "---\ntitle: Same\n---\nA")
        .write("b.md", "---\ntitle: Same\n---\nB");
    assert!(Catalog::load(dir.path()).is_err());

    let dir = TempDir::new("empty");
    dir.write("folder/photo.jpg", "jpg");
    assert!(Catalog::load(dir.path()).is_err());
}

#[test]
fn parses_windows_line_endings() {
    let post = Post::parse("---\r\ntitle: Crlf\r\ndate: 2024-01-01T00:00:00Z\r\n---\r\nBody\r\n").unwrap();

    assert_eq!(post.slug, "crlf");
    assert_eq!(post.content, "Body");
    assert!(post.date.is_some());
}

/// Waits up to 10 seconds for the watcher to reload the posts.
fn eventually(posts: &Posts, check: impl Fn(&Catalog) -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if check(&posts.current()) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn reloads_when_posts_change() {
    let dir = TempDir::new("reload");
    dir.write("first.md", "---\ntitle: First\ndate: 2024-01-01T00:00:00Z\n---\nbody\n");
    let posts = Posts::new(dir.path().to_path_buf(), true).unwrap();
    assert!(posts.current().find("first").is_some());

    dir.write(
        "second.md",
        "---\ntitle: Second\ndate: 2024-02-01T00:00:00Z\n---\nbody\n",
    );
    assert!(eventually(&posts, |posts| posts.find("second").is_some()), "new post");

    dir.write(
        "first.md",
        "---\ntitle: First\ndate: 2024-01-01T00:00:00Z\n---\nedited\n",
    );
    assert!(
        eventually(&posts, |posts| posts.find("first").unwrap().content == "edited"),
        "edited post"
    );

    std::fs::remove_file(dir.path().join("second.md")).unwrap();
    assert!(
        eventually(&posts, |posts| posts.find("second").is_none()),
        "deleted post"
    );

    // A broken post keeps the last good posts, and fixing it reloads them.
    dir.write("broken.md", "no front matter");
    std::thread::sleep(Duration::from_millis(600));
    assert!(posts.current().find("first").is_some());
    dir.write("broken.md", "---\ntitle: Fixed\n---\nbody\n");
    assert!(eventually(&posts, |posts| posts.find("fixed").is_some()), "fixed post");
}

#[test]
fn reloads_attachments_in_new_post_directories() {
    let dir = TempDir::new("reload-dir");
    dir.write("first.md", "---\ntitle: First\n---\nbody\n");
    let posts = Posts::new(dir.path().to_path_buf(), true).unwrap();

    dir.write("trip/trip.md", "---\ntitle: Trip\n---\nbody\n")
        .write("trip/photo.jpg", "jpg");
    assert!(eventually(&posts, |posts| {
        posts
            .find("trip")
            .is_some_and(|post| post.attachments.contains_key("photo.jpg"))
    }));
}

#[test]
fn does_not_reload_when_watching_is_off() {
    let dir = TempDir::new("no-reload");
    dir.write("first.md", "---\ntitle: First\n---\nbody\n");
    let posts = Posts::new(dir.path().to_path_buf(), false).unwrap();

    dir.write("second.md", "---\ntitle: Second\n---\nbody\n");
    std::thread::sleep(Duration::from_millis(600));
    assert!(posts.current().find("second").is_none());
}

#[test]
fn skips_hidden_files_in_post_directories() {
    let dir = TempDir::new("hidden");
    dir.write("post/post.md", "---\ntitle: Post\n---\nBody")
        .write("post/photo.jpg", "jpg")
        .write("post/.DS_Store", "x")
        .write("post/.env", "SECRET=1");

    let posts = Catalog::load(dir.path()).unwrap();
    let mut names: Vec<&String> = posts.find("post").unwrap().attachments.keys().collect();
    names.sort();

    assert_eq!(names, ["photo.jpg"]);
}

#[test]
fn requires_a_full_timestamp_for_dates() {
    assert!(Post::parse("---\ntitle: T\ndate: 2024-01-01\n---\nBody").is_err());
    assert!(Post::parse("---\ntitle: T\ndate: 2024-01-01T08:30:00-07:00\n---\nBody").is_ok());
}

#[test]
fn fails_to_load_a_missing_directory() {
    let dir = TempDir::new("missing");
    assert!(Posts::new(dir.path().join("nope"), true).is_err());
}

#[test]
fn stops_watching_when_dropped() {
    let dir = TempDir::new("drop");
    dir.write("first.md", "---\ntitle: First\n---\nbody\n");
    let posts = Posts::new(dir.path().to_path_buf(), true).unwrap();
    let before = thread_count();
    drop(posts);

    // The watcher thread exits, so dropping it doesn't leak a thread.
    let deadline = Instant::now() + Duration::from_secs(5);
    while before.is_some() && thread_count() >= before && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(before.is_none() || thread_count() < before);
}

/// The number of threads in this process, where the platform reports it.
fn thread_count() -> Option<usize> {
    std::fs::read_dir("/proc/self/task").ok().map(|tasks| tasks.count())
}

#[cfg(unix)]
#[test]
fn reloads_when_a_symlinked_directory_is_swapped() {
    let dir = TempDir::new("symlink");
    dir.write("a/first.md", "---\ntitle: First\n---\nbody\n")
        .write("b/second.md", "---\ntitle: Second\n---\nbody\n");
    let link = dir.path().join("current");
    std::os::unix::fs::symlink(dir.path().join("a"), &link).unwrap();
    let posts = Posts::new(link.clone(), true).unwrap();
    assert!(posts.current().find("first").is_some());

    // git-sync swaps the symlink atomically.
    let next = dir.path().join("next");
    std::os::unix::fs::symlink(dir.path().join("b"), &next).unwrap();
    std::fs::rename(&next, &link).unwrap();
    assert!(eventually(&posts, |posts| posts.find("second").is_some()
        && posts.find("first").is_none()));

    // After the swap, it watches the new directory. A new watch takes a moment to start, and
    // slow CI runners can miss an edit made right away, so wait before editing.
    std::thread::sleep(Duration::from_secs(3));
    dir.write("b/third.md", "---\ntitle: Third\n---\nbody\n");
    assert!(
        eventually(&posts, |posts| posts.find("third").is_some()),
        "watches the new target"
    );

    // git-sync swaps the symlink again on the next sync.
    dir.write("c/fourth.md", "---\ntitle: Fourth\n---\nbody\n");
    std::os::unix::fs::symlink(dir.path().join("c"), &next).unwrap();
    std::fs::rename(&next, &link).unwrap();
    assert!(
        eventually(&posts, |posts| posts.find("fourth").is_some()
            && posts.find("third").is_none()),
        "second swap"
    );
}

#[test]
fn keeps_raw_html_and_escapes_nothing_else() {
    // Posts are trusted content, so raw HTML passes through, as it did before the migration.
    let post = Post::parse("---\ntitle: T\n---\n<video src=\"a.mp4\"></video>\n\n2 < 3 & 4").unwrap();

    assert!(post.html.contains(r#"<video src="a.mp4"></video>"#));
    assert!(post.html.contains("2 &lt; 3 &amp; 4"));
}
