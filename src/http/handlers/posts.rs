use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::{Html, View};

use crate::services::posts::Posts;

pub async fn index(posts: Inject<Posts>) -> View {
    let posts = posts.current();
    let posts = posts.published();

    view("posts.index", data! { posts })
}

pub async fn show(Params(slug): Params<String>, posts: Inject<Posts>) -> laravel::Result<Response> {
    let lowercase = slug.to_lowercase();
    if slug != lowercase {
        return Ok(Redirect::to(format!("/posts/{lowercase}/")).status(308).into_response());
    }

    let posts = posts.current();
    let post = posts.find(&slug).or_abort(404)?;
    let mut meta = Head::new().title(&post.title);
    if let Some(subtitle) = &post.subtitle {
        meta = meta.description(subtitle);
    }
    head::merge(meta);

    let content = Html::raw(post.html.clone());

    Ok(view("posts.show", data! { post })
        .with_html("content", content)
        .into_response())
}
