//! Serves the app and the notes to this laptop only. Read-only for now.

use axum::{
    Json, Router,
    extract::{Path as UrlPath, Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use dryad_core::graph::{self, Files, Graph};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

const ADDRESS: &str = "127.0.0.1:4747";

#[tokio::main]
async fn main() {
    let app_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let repo = app_dir.join("..").canonicalize().expect("repo folder");
    let listener = tokio::net::TcpListener::bind(ADDRESS)
        .await
        .expect("port 4747 is in use; is Dryad already running?");
    println!("Dryad is open at http://{ADDRESS}  (Ctrl+C to stop)");
    axum::serve(listener, router(repo, app_dir.join("crates/web/dist")))
        .await
        .expect("server");
}

struct Dirs {
    repo: PathBuf,
    web: PathBuf,
}

fn router(repo: PathBuf, web: PathBuf) -> Router {
    Router::new()
        .route("/api/graph", get(graph_json))
        .route("/api/page/{*id}", get(page))
        .route("/files/{*path}", get(figure))
        .fallback(get(web_file))
        .layer(middleware::from_fn(guard))
        .with_state(Arc::new(Dirs { repo, web }))
}

/// Only answer requests addressed to this laptop, so another website cannot reach the
/// notes by pointing its own domain name here. Also stops pages loading anything external.
async fn guard(request: Request, next: Next) -> Response {
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    if host != ADDRESS && host != "localhost:4747" {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; \
             img-src 'self' data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'",
        ),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response
}

async fn graph_json(State(dirs): State<Arc<Dirs>>) -> Json<Graph> {
    Json(graph::build(&notes(&dirs.repo)))
}

async fn page(
    State(dirs): State<Arc<Dirs>>,
    UrlPath(id): UrlPath<String>,
) -> Result<Html<String>, StatusCode> {
    let text = graph::page(&notes(&dirs.repo), &id).ok_or(StatusCode::NOT_FOUND)?;
    let dir = if id.starts_with("ideas") {
        ""
    } else {
        id.rsplit_once('/').map_or("", |(d, _)| d)
    };
    Ok(Html(dryad_core::render::html(&text, dir)))
}

async fn figure(State(dirs): State<Arc<Dirs>>, UrlPath(path): UrlPath<String>) -> Response {
    if !path.starts_with("papers/figures/") || !path.ends_with(".png") {
        return StatusCode::NOT_FOUND.into_response();
    }
    file(&dirs.repo, &path)
}

async fn web_file(State(dirs): State<Arc<Dirs>>, request: Request) -> Response {
    match request.uri().path().trim_start_matches('/') {
        "" => file(&dirs.web, "index.html"),
        path => file(&dirs.web, path),
    }
}

/// Send a file, but only if it really is inside `root` after following `..` and links.
fn file(root: &Path, path: &str) -> Response {
    let kind = match path.rsplit_once('.').map(|(_, ext)| ext) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("wasm") => "application/wasm",
        Some("png") => "image/png",
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    let found = root.canonicalize().and_then(|root| {
        let full = root.join(path).canonicalize()?;
        if full.starts_with(&root) {
            fs::read(full)
        } else {
            Err(std::io::ErrorKind::NotFound.into())
        }
    });
    match found {
        Ok(bytes) => ([(header::CONTENT_TYPE, kind)], bytes).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Read the notes fresh each time, so edits made in another program show up on reload.
fn notes(repo: &Path) -> Files {
    let mut paths = vec!["README.md".to_string(), "ideas.md".to_string()];
    for dir in ["papers", "concepts"] {
        for entry in fs::read_dir(repo.join(dir)).into_iter().flatten().flatten() {
            paths.push(format!("{dir}/{}", entry.file_name().to_string_lossy()));
        }
    }
    paths
        .into_iter()
        .filter(|p| p.ends_with(".md"))
        .filter_map(|p| {
            fs::read_to_string(repo.join(&p))
                .ok()
                .map(|text| (p, text.replace("\r\n", "\n")))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use tower::ServiceExt;

    async fn status(host: &str, path: &str) -> StatusCode {
        let app = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let request = Request::builder()
            .uri(path)
            .header(header::HOST, host)
            .body(Body::empty())
            .unwrap();
        router(app.join(".."), app.join("crates/web/dist"))
            .oneshot(request)
            .await
            .unwrap()
            .status()
    }

    #[tokio::test]
    async fn serves_the_graph_pages_and_figures() {
        for path in [
            "/api/graph",
            "/api/page/papers/agent-undo",
            "/api/page/ideas/1",
            "/files/papers/figures/agent-undo/loop.png",
        ] {
            assert_eq!(status(ADDRESS, path).await, StatusCode::OK, "{path}");
        }
    }

    #[tokio::test]
    async fn refuses_other_websites() {
        assert_eq!(
            status("evil.example", "/api/graph").await,
            StatusCode::FORBIDDEN
        );
    }

    #[tokio::test]
    async fn refuses_files_outside_the_notes() {
        for path in [
            "/api/page/AGENTS",
            "/api/page/papers/../AGENTS",
            "/files/papers/figures/../../AGENTS.md",
            "/files/papers/figures/%2e%2e/%2e%2e/.git/config",
            "/files/papers/agent-undo.pdf",
            "/..%2f..%2fCargo.toml",
            "/%2e%2e/src/index.html",
        ] {
            assert_eq!(status(ADDRESS, path).await, StatusCode::NOT_FOUND, "{path}");
        }
    }
}
