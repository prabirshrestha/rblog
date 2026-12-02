use laravel::config::Section;

#[derive(Debug, Clone, Section, serde::Serialize)]
pub struct Blog {
    #[env("BLOG_POSTS_DIR", default = "posts")]
    pub posts_dir: String,

    /// How often, in seconds, to check the posts directory for changes. `0` turns reloading off.
    #[env("BLOG_RELOAD_INTERVAL", default = 1)]
    pub reload_interval: u64,

    #[env("BLOG_GITHUB")]
    pub github: Option<String>,

    #[env("BLOG_MASTODON")]
    pub mastodon: Option<String>,

    #[env("BLOG_TWITTER")]
    pub twitter: Option<String>,

    #[env("BLOG_SYNTAX_HIGHLIGHT", default = false)]
    pub syntax_highlight: bool,

    #[env("BLOG_DISQUS")]
    pub disqus: Option<String>,

    #[env("GOOGLE_ANALYTICS_MEASUREMENT_ID")]
    pub google_analytics: Option<String>,
}
