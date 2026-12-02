use laravel::http::Method;
use laravel::testing::prelude::*;

fn app_with_failing_route(debug: &'static str) -> Application {
    app::testing::configure()
        .with_envs([("APP_ENV", "production"), ("APP_DEBUG", debug)])
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/fail", async || -> laravel::Result<&'static str> {
                    Err(laravel::Error::msg("secret database password"))
                });
            });
        })
        .create()
}

fn production_app() -> Application {
    app_with_failing_route("false")
}

#[laravel::test]
async fn renders_custom_404_page(app: Application) {
    for path in ["/missing", "/posts/missing/", "/posts/welcome/missing.txt"] {
        let response = app.get(path).await;
        response.assert_not_found();
        let body = response.text();
        assert!(body.contains("Uh oh..."), "{path}");
        assert!(body.contains("<title>Not Found · rblog</title>"), "{path}");
        assert!(
            body.contains(r#"<meta name="robots" content="noindex, follow">"#),
            "{path}"
        );
    }
}

#[laravel::test]
async fn renders_4xx_page_for_other_client_errors(app: Application) {
    for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
        let response = app.request(method.clone(), "/").await;
        response.assert_status(405);
        let body = response.text();
        assert!(body.contains("<h1>405</h1>"), "{method}");
        assert!(body.contains("Go to homepage"), "{method}");
        assert!(body.contains("<title>Method Not Allowed · rblog</title>"), "{method}");
    }
}

#[laravel::test(app = production_app)]
async fn renders_5xx_page_without_details(app: Application) {
    let response = app.get("/fail").await;
    response.assert_status(500);
    let body = response.text();
    assert!(body.contains("Something went wrong"));
    assert!(body.contains("Go to homepage"));
    assert!(!body.contains("secret database password"));
    assert!(!body.contains("src/"));
}

#[laravel::test(app = production_app)]
async fn keeps_routes_working_after_an_error(app: Application) {
    app.get("/fail").await.assert_status(500);
    app.get("/").await.assert_ok();
}
