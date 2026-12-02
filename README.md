# rblog

Blog engine written in rust.

## Installing

```bash
cargo install rblog
```

## Running from source code

```bash
git clone https://github.com/prabirshrestha/rblog.git
cd rblog
mise install
cp .env.example .env
npm install
npm run dev
```

`npm run dev` (or `laravel dev`) starts the server at `http://localhost:8000` and Vite. It restarts the server when Rust code or `.env` changes, and reloads the page when CSS or views change. `.worktreeinclude` copies `.env` into new git worktrees that Codex or Claude Code creates.

To run the server without Vite, build the CSS first: `npm run build && cargo run -- serve`.

Configuration is read from environment variables or `.env`; see `.env.example`. Keep `APP_ENV=local` from `.env.example` for local work. When `APP_ENV` isn't set, rblog runs as `production` and answers only the host in `APP_URL`; other hosts, such as `127.0.0.1` when `APP_URL` uses `localhost`, get `400 Bad Request`.

`mise install` installs the pinned Node version. The project's `.npmrc` and `.cargo/config.toml` only allow package versions released at least 7 days ago. The `.npmrc` setting needs npm 11.14 or later.

## Reloading posts

rblog keeps posts in memory and picks up changes without a restart. A file watcher reloads the posts shortly after a file in the posts directory changes, with no polling. It also notices when a symlinked posts directory is swapped, as git-sync does. Set `BLOG_WATCH=false` to load posts only at startup.

The check also follows symlinks, so you can point `BLOG_POSTS_DIR` at a directory that a sync tool swaps atomically, such as [git-sync](https://github.com/kubernetes/git-sync)'s `current` link:

```bash
BLOG_POSTS_DIR=/data/current/posts rblog serve
```

If a changed post fails to parse, rblog logs a warning and keeps serving the last good posts.

### Running in docker

#### Running tagged docker image

```bash
docker run -v ./posts:/data/posts --env-file .env -p 8080:8080 prabirshrestha/rblog:v0.264.0
```

#### Running latest docker image

```bash
docker run -v ./posts:/data/posts --env-file .env -p 8080:8080 prabirshrestha/rblog:latest
```
#### Running nightly docker image

```bash
docker run -v ./posts:/data/posts --env-file .env -p 8080:8080 prabirshrestha/rblog:nightly
```

*For demos ignore the volume mappings.*

```bash
docker run -e APP_URL=http://localhost:8080 -p 8080:8080 prabirshrestha/rblog:nightly
```

## Tracing

rblog exports traces with OpenTelemetry when `OTEL_EXPORTER_OTLP_ENDPOINT` is set. Each request becomes a span named after its route, such as `GET /posts/{slug}/`. Without an endpoint, rblog exports nothing.

```bash
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318 rblog serve
```

`OTEL_SERVICE_NAME` defaults to `APP_NAME`. rblog reads the other standard `OTEL_*` variables too, such as `OTEL_EXPORTER_OTLP_HEADERS` and `OTEL_TRACES_SAMPLER`.

## License

MIT
