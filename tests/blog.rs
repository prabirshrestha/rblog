use laravel::testing::prelude::*;

#[laravel::test]
async fn renders_homepage_and_post(app: Application) {
    for path in ["/", "/posts/welcome/"] {
        let response = app.get(path).await;
        response.assert_ok();
        assert!(response.header("content-type").unwrap().starts_with("text/html"));
        assert!(response.text().contains("Welcome"));
    }
}

#[laravel::test]
async fn renders_markdown_post(app: Application) {
    let response = app.get("/posts/welcome/").await;
    let body = response.text();
    assert!(body.contains("<h2>What is Lorem Ipsum?</h2>"));
    assert!(body.contains("<del>popular</del>"));
}

#[laravel::test]
async fn serves_health_check_and_robots(app: Application) {
    app.get("/up").await.assert_ok();

    let response = app.get("/robots.txt").await;
    response.assert_ok();
    assert!(response.text().contains("Disallow: /up"));
}

#[laravel::test]
async fn serves_rss(app: Application) {
    let response = app.get("/rss").await;
    response.assert_ok();
    assert_eq!(response.header("content-type"), Some("application/rss+xml"));
    let body = response.text();
    assert!(body.contains("<rss"));
    assert!(body.contains("<title>Welcome</title>"));
    assert!(body.contains("<pubDate>Sun, 26 Apr 2020 00:00:00 +0000</pubDate>"));
}

#[laravel::test]
async fn redirects_mixed_case_post_and_attachment(app: Application) {
    for (path, status, location) in [
        ("/posts/Welcome/", 308, "/posts/welcome/"),
        ("/posts/Welcome/attachment.txt", 303, "/posts/welcome/attachment.txt"),
    ] {
        let response = app.get(path).await;
        response.assert_status(status);
        assert!(response.header("location").unwrap().ends_with(location));
    }
}

#[laravel::test]
async fn serves_attachment_and_byte_range(app: Application) {
    let expected = std::fs::read("posts/welcome/attachment.txt").unwrap();

    let response = app.get("/posts/welcome/attachment.txt").await;
    response.assert_ok();
    assert_eq!(response.text().as_bytes(), expected.as_slice());

    let response = app
        .get("/posts/welcome/attachment.txt")
        .header("range", "bytes=0-3")
        .await;
    response.assert_status(206);
    assert_eq!(
        response.header("content-range").unwrap(),
        format!("bytes 0-3/{}", expected.len())
    );
    assert_eq!(response.text().as_bytes(), &expected[..4]);
}

#[laravel::test]
async fn links_vite_stylesheet(app: Application) {
    let body = app.get("/").await.text();
    let stylesheet = body
        .split('"')
        .find(|value| value.starts_with("/build/assets/") && value.ends_with(".css"))
        .expect("layout links the Vite stylesheet");

    let response = app.get(stylesheet).await;
    response.assert_ok();
    assert!(response.header("content-type").unwrap().starts_with("text/css"));
}

#[laravel::test]
async fn returns_not_found_for_missing_resources(app: Application) {
    for path in ["/missing", "/posts/missing/", "/posts/welcome/missing.txt"] {
        let response = app.get(path).await;
        response.assert_not_found();
        assert!(response.text().contains("Uh oh..."));
    }
}

#[laravel::test]
async fn rejects_unsupported_method(app: Application) {
    app.delete("/posts/welcome/").await.assert_status(405);
}

#[laravel::test]
async fn sets_no_session_cookies(app: Application) {
    for path in ["/", "/posts/welcome/", "/rss"] {
        app.get(path).await.assert_ok().assert_header_missing("set-cookie");
    }
}

#[laravel::test]
async fn renders_head_metadata(app: Application) {
    app.get("/posts/welcome/")
        .await
        .assert_head()
        .title("Welcome · Laravel")
        .link("alternate", "/rss")
        .missing("robots");

    app.get("/missing").await.assert_head().has("robots");
}

#[laravel::test]
async fn keeps_existing_post_urls(app: Application) {
    // Published URLs must not change: the home page links to `/posts/{slug}/`, and both forms serve the post.
    let home = app.get("/").await.text();
    assert!(home.contains(r#"href="/posts/welcome/""#));

    for path in ["/posts/welcome/", "/posts/welcome"] {
        let response = app.get(path).await;
        response.assert_ok();
        assert!(response.text().contains("<h1>Welcome</h1>"));
    }

    let rss = app.get("/rss").await.text();
    assert!(rss.contains("/posts/welcome/</link>"));
}
