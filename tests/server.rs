//! Starts the real `rblog serve` binary on a free port and checks it over HTTP.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Server {
    child: Child,
    port: u16,
}

impl Server {
    fn start() -> Self {
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let child = Command::new(env!("CARGO_BIN_EXE_rblog"))
            .arg("serve")
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .env("APP_NAME", "Smoke Test")
            .env("APP_ENV", "production")
            .env("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=")
            .env("APP_URL", format!("http://127.0.0.1:{port}"))
            .env("SERVER_HOST", "127.0.0.1")
            .env("SERVER_PORT", port.to_string())
            .env("CACHE_STORE", "memory")
            .env("SESSION_DRIVER", "memory")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut server = Self { child, port };

        let deadline = Instant::now() + Duration::from_secs(30);
        while server.try_get("/up").is_none_or(|(status, _)| status != 200) {
            assert!(server.child.try_wait().unwrap().is_none(), "server stopped early");
            assert!(Instant::now() < deadline, "timed out waiting for /up");
            std::thread::sleep(Duration::from_millis(100));
        }
        server
    }

    fn try_get(&self, path: &str) -> Option<(u16, Vec<u8>)> {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).ok()?;
        stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
            self.port
        );
        stream.write_all(request.as_bytes()).ok()?;
        let mut response = Vec::new();
        stream.read_to_end(&mut response).ok()?;

        let end = response.windows(4).position(|window| window == b"\r\n\r\n")?;
        let head = String::from_utf8_lossy(&response[..end]);
        let status = head.split(' ').nth(1)?.parse().ok()?;
        let mut body = response[end + 4..].to_vec();
        if head.to_ascii_lowercase().contains("transfer-encoding: chunked") {
            body = dechunk(&body);
        }
        Some((status, body))
    }

    fn get(&self, path: &str) -> (u16, String) {
        let (status, body) = self.try_get(path).unwrap_or_else(|| panic!("GET {path} failed"));
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    fn stop(mut self) {
        #[cfg(unix)]
        {
            let status = Command::new("kill")
                .args(["-TERM", &self.child.id().to_string()])
                .status()
                .unwrap();
            assert!(status.success());
            assert!(self.child.wait().unwrap().success(), "graceful shutdown failed");
        }
        #[cfg(not(unix))]
        {
            self.child.kill().unwrap();
            self.child.wait().unwrap();
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn dechunk(mut body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    while let Some(line_end) = body.windows(2).position(|window| window == b"\r\n") {
        let size = usize::from_str_radix(std::str::from_utf8(&body[..line_end]).unwrap().trim(), 16).unwrap();
        if size == 0 {
            break;
        }
        out.extend_from_slice(&body[line_end + 2..line_end + 2 + size]);
        body = &body[line_end + 2 + size + 2..];
    }
    out
}

#[test]
fn serves_blog_from_real_binary() {
    let server = Server::start();

    let (status, home) = server.get("/");
    assert_eq!(status, 200);
    assert!(home.contains("Smoke Test"));
    assert!(home.contains("Welcome"));

    for (path, expected) in [
        ("/posts/welcome/", "Welcome"),
        ("/rss", "<rss"),
        ("/robots.txt", "Disallow: /up"),
    ] {
        let (status, body) = server.get(path);
        assert_eq!(status, 200, "{path}");
        assert!(body.contains(expected), "{path}");
    }

    let attachment = std::fs::read(Path::new("posts").join("welcome").join("attachment.txt")).unwrap();
    let (status, body) = server.try_get("/posts/welcome/attachment.txt").unwrap();
    assert_eq!(status, 200);
    assert_eq!(body, attachment);

    if let Some(stylesheet) = home
        .split('"')
        .find(|value| value.starts_with("/build/assets/") && value.ends_with(".css"))
    {
        assert_eq!(server.get(stylesheet).0, 200);
    }

    assert_eq!(server.get("/posts/missing/").0, 404);

    server.stop();
}
