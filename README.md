# rblog

Blog engine written in rust.

## Installing

```bash
cargo install rblog
```

## Running from source code

```
git clone https://github.com/prabirshrestha/rblog.git
cp .env.example .env
npm install && npm run build
cargo run -- serve
```

Configuration is read from environment variables or `.env`; see `.env.example`.

## Reloading posts

rblog picks up post changes without a restart. After `BLOG_RELOAD_INTERVAL` seconds (default `1`), the next request checks the posts directory and reloads it if any file changed. Set it to `0` to load posts only at startup.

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
docker run -e APP_KEY=base64:$(openssl rand -base64 32) -e APP_URL=http://localhost:8080 -p 8080:8080 prabirshrestha/rblog:nightly
```

## Tracing

rblog exports traces with OpenTelemetry when `OTEL_EXPORTER_OTLP_ENDPOINT` is set. Each request becomes a span named after its route, such as `GET /posts/{slug}/`. Without an endpoint, rblog exports nothing.

```bash
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318 rblog serve
```

`OTEL_SERVICE_NAME` defaults to `APP_NAME`. rblog reads the other standard `OTEL_*` variables too, such as `OTEL_EXPORTER_OTLP_HEADERS` and `OTEL_TRACES_SAMPLER`.

## License

MIT
