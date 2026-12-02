use std::collections::HashMap;
use std::path::{Path, PathBuf};

use laravel::time::Timestamp;
use pulldown_cmark::{Options, Parser, html};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct Post {
    pub title: String,
    pub subtitle: Option<String>,
    pub slug: String,
    pub date: Option<Timestamp>,
    pub content: String,
    pub html: String,
    #[serde(skip)]
    pub attachments: HashMap<String, Attachment>,
}

#[derive(Debug, Clone)]
pub struct Attachment {
    pub path: PathBuf,
}

#[derive(Deserialize)]
struct FrontMatter {
    title: String,
    subtitle: Option<String>,
    slug: Option<String>,
    date: Option<Timestamp>,
}

impl Post {
    pub fn load_all(dir: &Path) -> laravel::Result<HashMap<String, Post>> {
        let mut posts = HashMap::new();

        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            let post = if path.is_dir() {
                Self::load_dir(&path)?
            } else if path.extension().is_some_and(|extension| extension == "md") {
                Self::load_file(&path)?
            } else {
                continue;
            };

            if posts.contains_key(&post.slug) {
                return Err(laravel::Error::msg(format!("post {path:?} already exists")));
            }
            posts.insert(post.slug.clone(), post);
        }

        Ok(posts)
    }

    pub fn url(&self) -> String {
        format!("/posts/{}/", self.slug)
    }

    fn load_dir(dir: &Path) -> laravel::Result<Post> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_file())
            .collect();
        files.sort();

        let markdown = files
            .iter()
            .find(|path| path.extension().is_some_and(|extension| extension == "md"))
            .ok_or_else(|| laravel::Error::msg(format!("no markdown file found in {dir:?}")))?
            .clone();
        let mut post = Self::load_file(&markdown)?;

        for path in files.into_iter().filter(|path| *path != markdown) {
            // Hidden files, such as `.DS_Store` or editor swap files, aren't attachments.
            if let Some(name) = path.file_name().and_then(|name| name.to_str())
                && !name.starts_with('.')
            {
                post.attachments.insert(name.to_owned(), Attachment { path });
            }
        }

        Ok(post)
    }

    fn load_file(path: &Path) -> laravel::Result<Post> {
        Self::parse(&std::fs::read_to_string(path)?)
    }

    pub fn parse(raw: &str) -> laravel::Result<Post> {
        let invalid = || laravel::Error::msg("a post must start with a `---` front matter block");
        let rest = raw.trim_start().strip_prefix("---").ok_or_else(invalid)?;
        let (header, content) = rest.split_once("---").ok_or_else(invalid)?;
        let front: FrontMatter = serde_yaml::from_str(header)?;
        let content = content.trim();

        Ok(Post {
            slug: match front.slug {
                Some(slug) => slug.trim().to_lowercase(),
                None => slug::slugify(&front.title),
            },
            title: front.title,
            subtitle: front.subtitle,
            date: front.date,
            html: markdown_to_html(content),
            content: content.to_owned(),
            attachments: HashMap::new(),
        })
    }
}

fn markdown_to_html(markdown: &str) -> String {
    let options = Options::ENABLE_FOOTNOTES
        | Options::ENABLE_HEADING_ATTRIBUTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS;
    let mut output = String::with_capacity(markdown.len() * 3 / 2);
    html::push_html(&mut output, Parser::new_ext(markdown, options));

    output
}
