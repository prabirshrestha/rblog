use laravel::testing::prelude::*;

fn app_with_posts(dir: &'static str) -> Application {
    app::testing::configure()
        .with_envs([
            ("APP_ENV", "production"),
            ("APP_DEBUG", "false"),
            ("BLOG_POSTS_DIR", dir),
        ])
        .create()
}

fn hidden_files_app() -> Application {
    app_with_posts("tests/fixtures/posts")
}

fn broken_posts_app() -> Application {
    app_with_posts("tests/fixtures/broken")
}

#[laravel::test(app = hidden_files_app)]
async fn serves_attachments_but_not_hidden_files_or_the_source(app: Application) {
    let response = app.get("/posts/hidden/photo.txt").await;
    response.assert_ok();
    assert_eq!(response.text(), "photo\n");

    for path in ["/posts/hidden/.secret", "/posts/hidden/hidden.md"] {
        let response = app.get(path).await;
        response.assert_not_found();
        assert!(!response.text().contains("SECRET"), "{path}");
    }
}

#[laravel::test(app = broken_posts_app)]
async fn shows_the_5xx_page_when_posts_fail_to_load(app: Application) {
    for path in ["/", "/posts/broken/", "/rss"] {
        let response = app.get(path).await;
        response.assert_status(500);
        let body = response.text();
        assert!(body.contains("Something went wrong"), "{path}");
        assert!(!body.contains("time component"), "{path} leaks the parse error");
    }

    // The health check doesn't load posts, so it still answers.
    app.get("/up").await.assert_ok();
}
