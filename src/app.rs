use laravel::Application;
use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::head::{Feed, Head, Icon, Robots};
use laravel::http::middleware::PreventRequestForgery;
use laravel::session::StartSession;

use crate::config::blog::Blog;
use crate::config::services::Giscus;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
        // The blog is read-only and has no logins or forms, so it needs no session, cookies, or
        // CSRF tokens. Without them, responses set no cookies and caches may store them.
        .with_middleware(|middleware, _| {
            middleware.remove::<StartSession>();
            middleware.remove::<PreventRequestForgery>();
            middleware.remove::<EncryptCookies>();
        })
        .with_head(|head, config| {
            head.defaults(
                Head::new()
                    .color_scheme("light dark")
                    // An empty icon stops browsers from requesting /favicon.ico.
                    .icon(Icon::new("data:;base64,iVBORw0KGgo="))
                    .feed(Feed::rss("/rss").title(&config.app.name)),
            );
            head.errors(Head::new().robots([Robots::NoIndex, Robots::Follow]));
        })
        .with_views(|views, config| {
            views.share("blog", config.section::<Blog>().clone());
            views.share("giscus", config.section::<Giscus>().clone());
        })
}

pub fn create() -> Application {
    configure().create()
}
