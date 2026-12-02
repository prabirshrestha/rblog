use laravel::testing::prelude::*;

fn app_with_blog_settings() -> Application {
    app::testing::configure()
        .with_envs([
            ("APP_NAME", "Prabir's Blog"),
            ("BLOG_GITHUB", "prabirshrestha"),
            ("BLOG_TWITTER", "prabirtwitter"),
            ("BLOG_MASTODON", "https://mastodon.social/@prabir"),
            ("BLOG_SYNTAX_HIGHLIGHT", "true"),
            ("BLOG_DISQUS", "rblog-disqus"),
            ("GOOGLE_ANALYTICS_MEASUREMENT_ID", "G-TEST123"),
            ("GISCUS_REPO", "prabirshrestha/rblog"),
            ("GISCUS_REPO_ID", "R_test"),
            ("GISCUS_CATEGORY", "Announcements"),
            ("GISCUS_CATEGORY_ID", "DIC_test"),
        ])
        .create()
}

#[laravel::test(app = app_with_blog_settings)]
async fn renders_blog_settings_in_layout(app: Application) {
    let body = app.get("/").await.text();

    assert!(body.contains("<title>Prabir&#039;s Blog</title>"));
    assert!(body.contains(r#"href="https://github.com/prabirshrestha""#));
    assert!(body.contains(r#"href="https://x.com/prabirtwitter""#));
    assert!(body.contains(r#"href="https://mastodon.social/@prabir""#));
    assert!(body.contains("highlight.min.js"));
    assert!(body.contains("googletagmanager.com/gtag/js?id=G-TEST123"));
}

#[laravel::test(app = app_with_blog_settings)]
async fn renders_comments_on_posts(app: Application) {
    let body = app.get("/posts/welcome/").await.text();

    assert!(body.contains(r#"data-repo="prabirshrestha/rblog""#));
    assert!(body.contains(r#"data-repo-id="R_test""#));
    assert!(body.contains(r#"data-category-id="DIC_test""#));
    assert!(body.contains(r#"data-mapping="pathname""#));
    assert!(body.contains(r#"var disqus_shortname = "rblog-disqus";"#));
}

#[laravel::test]
async fn omits_optional_integrations_by_default(app: Application) {
    let body = app.get("/posts/welcome/").await.text();

    for missing in [
        "github.com",
        "x.com",
        "Mastodon",
        "highlight.min.js",
        "googletagmanager",
        "giscus",
        "disqus",
    ] {
        assert!(!body.contains(missing), "unexpected {missing}");
    }
}

#[laravel::test(app = app_with_blog_settings)]
async fn uses_app_name_and_url_in_feed(app: Application) {
    let body = app.get("/rss").await.text();

    assert!(body.contains("<title>Prabir"));
    assert!(body.contains("<link>http://localhost/posts/welcome/</link>"));
}

fn app_with_unsafe_settings() -> Application {
    app::testing::configure()
        .with_envs([
            ("APP_NAME", "<script>alert(1)</script>"),
            ("BLOG_MASTODON", r#"https://m.social/@a" onmouseover="alert(1)"#),
            ("BLOG_DISQUS", "x\";alert(1);//"),
            ("GOOGLE_ANALYTICS_MEASUREMENT_ID", "</script><script>alert(1)</script>"),
        ])
        .create()
}

#[laravel::test(app = app_with_unsafe_settings)]
async fn escapes_settings_in_html_and_scripts(app: Application) {
    let body = app.get("/posts/welcome/").await.text();

    assert!(!body.contains("<script>alert(1)"));
    assert!(!body.contains(r#"" onmouseover=""#));
    assert!(body.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(body.contains(r#"var disqus_shortname = "x\";alert(1);//";"#));

    let rss = app.get("/rss").await.text();
    assert!(!rss.contains("<script>alert(1)"));
}
