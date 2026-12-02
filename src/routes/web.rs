use laravel::prelude::*;

use crate::http::handlers::{feeds, post_attachments, posts};

pub fn routes(route: &mut Router) {
    route.get("/", posts::index);
    route.get("/posts/{slug}", posts::show);
    route.get("/posts/{slug}/{attachment}", post_attachments::show);
    route.get("/rss", feeds::show);

    route.fallback(async || laravel::abort(404));
}
