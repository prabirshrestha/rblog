use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_NAME", "rblog"),
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("APP_URL", "http://localhost"),
        ("CACHE_STORE", "memory"),
        ("BLOG_POSTS_DIR", "posts"),
        // Tests turn on the optional integrations they need, so `.env` can't change the results.
        ("BLOG_GITHUB", ""),
        ("BLOG_TWITTER", ""),
        ("BLOG_MASTODON", ""),
        ("BLOG_SYNTAX_HIGHLIGHT", "false"),
        ("BLOG_DISQUS", ""),
        ("GOOGLE_ANALYTICS_MEASUREMENT_ID", ""),
        ("GISCUS_REPO", ""),
        ("GISCUS_REPO_ID", ""),
        ("GISCUS_CATEGORY", ""),
        ("GISCUS_CATEGORY_ID", ""),
    ])
}
