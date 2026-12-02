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
        ("/posts/Welcome/attachment.txt", 308, "/posts/welcome/attachment.txt"),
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
    // While `npm run dev` runs, `public/hot` points the layout at Vite's dev server instead.
    if std::path::Path::new("public/hot").exists() {
        assert!(
            body.contains("/resources/css/app.css"),
            "layout links Vite's dev server"
        );
        return;
    }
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
        .title("Welcome · rblog")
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

#[laravel::test]
async fn rss_escapes_post_html(app: Application) {
    let body = app.get("/rss").await.text();
    assert!(body.contains("<guid isPermaLink=\"true\">http://localhost/posts/welcome/</guid>"));
    assert!(body.contains("&lt;h2&gt;What is Lorem Ipsum?&lt;/h2&gt;"));
    assert!(!body.contains("CDATA[---"));
}

#[laravel::test]
async fn does_not_serve_files_outside_attachments(app: Application) {
    for path in [
        "/posts/welcome/welcome.md",
        "/posts/welcome/..%2Fwelcome.md",
        "/posts/welcome/..%2F..%2FCargo.toml",
        "/posts/%2e%2e/",
        "/posts/welcome/%2e%2e%2f%2e%2e%2f.env",
        "/.env",
        "/../Cargo.toml",
    ] {
        let response = app.get(path).await;
        assert!(
            matches!(response.status().as_u16(), 400 | 404),
            "{path} returned {}",
            response.status()
        );
    }
}

#[laravel::test]
async fn sets_no_cookies_and_safe_headers(app: Application) {
    for path in ["/", "/posts/welcome/", "/rss", "/missing"] {
        let response = app.get(path).await;
        assert!(response.header("set-cookie").is_none(), "{path} sets a cookie");
        assert_eq!(response.header("x-content-type-options"), Some("nosniff"));
        assert_eq!(response.header("x-frame-options"), Some("SAMEORIGIN"));
    }
}

#[laravel::test]
async fn serves_empty_favicon(app: Application) {
    let response = app.get("/favicon.ico").await;
    response.assert_ok();
    assert!(response.text().is_empty());
}

#[laravel::test]
async fn uses_subtitle_as_description(app: Application) {
    app.get("/posts/welcome/")
        .await
        .assert_head()
        .meta("description", "Hello World!");
}

#[laravel::test]
async fn answers_head_requests_without_a_body(app: Application) {
    for path in ["/", "/posts/welcome/", "/rss", "/posts/welcome/attachment.txt"] {
        let response = app.request(laravel::http::Method::HEAD, path).await;
        response.assert_ok();
        assert!(response.text().is_empty(), "{path}");
    }
}

#[laravel::test]
async fn shows_dated_posts_on_home_and_in_feed(app: Application) {
    let home = app.get("/").await.text();
    assert!(home.contains(r#"<time datetime="2020-04-26T00:00Z">26-Apr-2020</time>"#));

    let post = app.get("/posts/welcome/").await.text();
    assert!(post.contains(r#"<time datetime="2020-04-26T00:00Z">26-Apr-2020</time>"#));
}

#[laravel::test]
async fn does_not_serve_hidden_files_or_the_post_source(app: Application) {
    for path in ["/posts/welcome/.DS_Store", "/posts/welcome/welcome.md"] {
        app.get(path).await.assert_not_found();
    }
}
