use laravel::prelude::*;
use laravel::view::View;

use crate::services::posts::Posts;

pub async fn show(posts: Inject<Posts>) -> View {
    let posts = posts.current();
    let posts = posts.published();

    view("feeds.rss", data! { posts }).with_header("content-type", "application/rss+xml")
}
