use app::models::Post;

#[test]
fn renders_header_with_id() {
    let post = Post::parse("---\ntitle: T\n---\n# Heading 1 {#heading1}").unwrap();
    assert_eq!(post.html, "<h1 id=\"heading1\">Heading 1</h1>\n");
}
