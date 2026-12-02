# rblog

rblog is a blog engine that serves Markdown posts as HTML pages and an RSS feed. It is built on [Laravel for Rust](https://github.com/laravel/rust) (`laravel-rust` 0.1). The server renders every page with Jinja views. rblog has no database, no JavaScript frontend, and no user accounts.

## Posts

A post is a Markdown file in `BLOG_POSTS_DIR`, which defaults to `posts/`. The file starts with YAML front matter:

```markdown
---
title: Welcome
subtitle: Hello World!
date: 2020-04-26T00:00:00Z
---
Post body in Markdown.
```

- `title` is required. `slug` is optional, and rblog derives it from the title when it is missing.
- A post without a `date` is a draft. It is missing from the home page and the RSS feed, but its URL still works.
- To attach files to a post, put the `.md` file and the files in one directory. rblog serves each file at `/posts/{slug}/{file}`.
- The `Posts` singleton in `src/services/posts.rs` loads every post at startup. Requests read posts from memory. While the server runs, a `notify` file watcher on a background thread reloads the posts 250 ms after the posts directory stops changing; `BLOG_WATCH=false` turns it off. It also watches the parent of each symlink in the path, so a swapped symlink, as git-sync makes, reloads the posts and moves the watch to the new directory. If the new files fail to parse, rblog logs a warning and keeps serving the last good posts.

## Configuration

rblog reads its settings from environment variables and `.env`. `.env.example` lists every variable.

- `APP_NAME` is the blog title. `APP_URL` is the public URL, and the RSS feed uses it for absolute links.
- `BLOG_*` variables set the social links, syntax highlighting, and Disqus. `GISCUS_*` variables set Giscus comments. `GOOGLE_ANALYTICS_MEASUREMENT_ID` turns on Google Analytics.
- `src/app.rs` shares these settings with every view as `blog` and `giscus`.
- A relative `BLOG_POSTS_DIR` resolves against `APP_BASE_PATH`, the same as `public` and `resources`.

A production server needs the `posts`, `resources/views`, and `public` directories in the directory the server starts from. rblog reads them from disk at runtime. If a process manager starts rblog somewhere else, set `APP_BASE_PATH` in its environment; `.env` can't set it.

rblog has no session, cookies, or CSRF protection. `src/app.rs` removes that middleware because the blog has no forms or logins, so responses set no cookies. Page titles and other `<head>` tags come from Laravel's head metadata (`with_head` in `src/app.rs` and `head::merge` in handlers), rendered by `{{ head() }}` in the layout.

## Project layout

- `src/app.rs`: application setup: routes, middleware, head defaults, and shared view data.
- `src/routes/web.rs`: the route list.
- `src/http/handlers/`: one module per resource (`posts`, `post_attachments`, `feeds`).
- `src/models/post.rs`: the `Post` model and the Markdown parser.
- `src/services/posts.rs`: the `Posts` singleton.
- `src/config/`: configuration sections (`Blog` and `Giscus`).
- `resources/views/`: Jinja views (`layouts`, `posts`, `feeds`, `errors`, and `partials`).
- `public/`: files served as they are, such as `robots.txt`. `npm run build` writes CSS to `public/build`.
- `resources/css/app.css`: the stylesheet. The layout loads it with `{{ vite("resources/css/app.css") }}`.
- `tests/`: HTTP feature tests, post-loading tests, and `server.rs`, which starts the real binary.

## Commands

Run `mise install` once to get the pinned Laravel CLI and Node. The project's `.npmrc` sets `min-release-age`, which needs npm 11.14 or later; the pinned Node 24.22 ships npm 11.19. `.cargo/config.toml` applies the same 7-day limit to crates.

- Build the CSS: `npm install && npm run build`
- Run the tests: `cargo test`. `tests/server.rs` checks the built CSS only after `npm run build`.
- Start the server: `cargo run -- serve`
- Create `.env` once per checkout: `cp .env.example .env`. `.worktreeinclude` copies `.env` into new worktrees.
- Start the server and Vite with hot reload: `laravel dev` (or `npm run dev`). Open `http://localhost:8000`. The server restarts when Rust code or `.env` changes. Without `.env`, `APP_ENV` defaults to `production`, and Laravel rejects hosts other than the `APP_URL` host, such as `127.0.0.1`, with `400 Bad Request`.
- List routes and other commands: `laravel route:list` and `laravel list`, or `cargo run -- <command>`
- Lint and format: `cargo clippy --all-targets` and `cargo fmt`

## Conventions

- Read the installed framework docs before you use a Laravel for Rust API. The `writing-laravel-rust-apps` skill shows where they are. Don't copy APIs from Laravel PHP or other Rust frameworks.
- Match the patterns in sibling files. Add a folder only for a new domain.
- Keep handlers small and resource-oriented: `index`, `show`, and the other standard actions. If an action doesn't fit those names, add a sub-resource module, such as `post_attachments`.
- Write direct Rust with clear names and short functions. Add a comment only to explain a non-obvious reason.
- Keep rblog cross-platform. Releases target Linux, macOS, and Windows. Join paths with `Path` and `PathBuf`, and keep parsers tolerant of CRLF line endings.
- Test app behavior through HTTP with `app.get` and `app.delete`, using the posts in `posts/`. Don't test framework behavior.
- Write commit messages as [Conventional Commits](https://www.conventionalcommits.org/): `type(scope): summary`, such as `feat(posts): reload posts on change` or `fix(ci): include posts in release archives`. Mark a breaking change with `!` after the type or scope and a `BREAKING CHANGE:` footer.

## Skills

Load a skill from `.agents/skills/` before you work in its area:

- `writing-laravel-rust-apps`: framework docs for the installed version, app structure, handlers, and Rust style.
- `testing-laravel-rust-apps`: feature tests. rblog has no database, so skip the database, factory, and seeder sections.
