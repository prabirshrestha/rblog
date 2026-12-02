use laravel::http::File;
use laravel::prelude::*;

use crate::services::posts::Posts;

pub async fn show(Params((slug, name)): Params<(String, String)>, posts: Inject<Posts>) -> laravel::Result<Response> {
    let lowercase = slug.to_lowercase();
    if slug != lowercase {
        return Ok(Redirect::to(format!("/posts/{lowercase}/{name}"))
            .status(308)
            .into_response());
    }

    let posts = posts.current();
    let attachment = posts
        .find(&slug)
        .and_then(|post| post.attachments.get(&name))
        .or_abort(404)?;

    Ok(File::new(&attachment.path).into_response())
}
