//! Serves the app and the notes to this laptop only. `store` does all the writing.

mod openalex;
mod pdf;
mod store;

use axum::{
    Json, Router,
    extract::{Path as UrlPath, Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use base64::prelude::*;
use dryad_core::{
    graph::{self, Files, Graph},
    marks::Change,
    related::{self, Found},
};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use store::Refused;

const ADDRESS: &str = "127.0.0.1:4747";

#[tokio::main]
async fn main() {
    let app_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // DRYAD_REPO points to another copy of the notes, so tests never touch the real ones.
    let repo = std::env::var_os("DRYAD_REPO").map_or(app_dir.join(".."), PathBuf::from);
    let repo = repo.canonicalize().expect("repo folder");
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
    /// Searches already made since the server started, by paper.
    found: Mutex<HashMap<String, Vec<Found>>>,
}

fn router(repo: PathBuf, web: PathBuf) -> Router {
    Router::new()
        .route("/api/graph", get(graph_json))
        .route("/api/page/{*id}", get(page))
        .route("/files/{*path}", get(figure))
        .route("/api/marks/{*id}", get(marks).put(change_marks))
        .route("/api/words/{*id}", get(words).put(change_words))
        .route("/api/related/{*id}", get(related_papers))
        .route("/api/pdf/{*id}", get(pdf_text))
        .route("/page/{number}/{*id}", get(pdf_page))
        .route("/pdf/{*id}", get(pdf_file))
        .fallback(get(web_file))
        .layer(middleware::from_fn(guard))
        .with_state(Arc::new(Dirs {
            repo,
            web,
            found: Mutex::default(),
        }))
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
    // Browsers name the website behind every change. Only Dryad's own pages may make one.
    let own =
        |o: &HeaderValue| o.to_str().ok().and_then(|o| o.strip_prefix("http://")) == Some(host);
    let reads = request.method().is_safe();
    if !reads && !request.headers().get(header::ORIGIN).is_some_and(own) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers
        .entry(header::CONTENT_SECURITY_POLICY)
        .or_insert_with(|| HeaderValue::from_str(&policy("")).expect("plain text"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response
}

/// What a page may load. Of the scripts written inside `page`, only those exact ones may run.
fn policy(page: &str) -> String {
    let own: String = page
        .split("<script type=\"module\">")
        .skip(1)
        .filter_map(|part| part.split_once("</script>"))
        .map(|(script, _)| {
            format!(
                " 'sha256-{}'",
                BASE64_STANDARD.encode(Sha256::digest(script))
            )
        })
        .collect();
    format!(
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'{own}; style-src 'self' 'unsafe-inline'; \
         img-src 'self' data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'"
    )
}

async fn graph_json(State(dirs): State<Arc<Dirs>>) -> Json<Graph> {
    Json(graph::build(&notes(&dirs.repo)))
}

async fn page(
    State(dirs): State<Arc<Dirs>>,
    UrlPath(id): UrlPath<String>,
) -> Result<Html<String>, StatusCode> {
    let files = notes(&dirs.repo);
    let text = graph::page(&files, &id).ok_or(StatusCode::NOT_FOUND)?;
    let dir = if id.starts_with("ideas") {
        ""
    } else {
        id.rsplit_once('/').map_or("", |(d, _)| d)
    };
    Ok(Html(dryad_core::render::html(&text, dir, &files)))
}

async fn marks(State(dirs): State<Arc<Dirs>>, UrlPath(id): UrlPath<String>) -> Response {
    if !known(&dirs, &id) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match store::marks(&dirs.repo, &id) {
        Ok(all) => Json(all).into_response(),
        Err(why) => (StatusCode::INTERNAL_SERVER_ERROR, why).into_response(),
    }
}

async fn change_marks(
    State(dirs): State<Arc<Dirs>>,
    UrlPath(id): UrlPath<String>,
    Json(change): Json<Change>,
) -> Response {
    if !known(&dirs, &id) {
        return StatusCode::NOT_FOUND.into_response();
    }
    saved(store::change(&dirs.repo, &id, change))
}

async fn words(
    State(dirs): State<Arc<Dirs>>,
    UrlPath(id): UrlPath<String>,
) -> Result<Json<String>, StatusCode> {
    let found = store::words(&dirs.repo, &id);
    found.map(Json).ok_or(StatusCode::NOT_FOUND)
}

async fn change_words(
    State(dirs): State<Arc<Dirs>>,
    UrlPath(id): UrlPath<String>,
    Json((was, now)): Json<(String, String)>,
) -> Response {
    saved(store::set_words(&dirs.repo, &id, &was, &now))
}

/// Whether the library has a page to mark under this name.
fn known(dirs: &Dirs, id: &str) -> bool {
    graph::page(&notes(&dirs.repo), id).is_some()
}

fn saved<T: serde::Serialize>(result: Result<(), Refused<T>>) -> Response {
    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(Refused::Changed(now)) => (StatusCode::CONFLICT, Json(now)).into_response(),
        Err(Refused::Failed(why)) => (StatusCode::INTERNAL_SERVER_ERROR, why).into_response(),
    }
}

async fn figure(State(dirs): State<Arc<Dirs>>, UrlPath(path): UrlPath<String>) -> Response {
    match path
        .strip_prefix("papers/figures/")
        .filter(|p| p.ends_with(".png"))
    {
        Some(inside) => file(&dirs.repo.join("papers/figures"), inside),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Papers close to one in the library, or a sentence saying why there are none.
async fn related_papers(State(dirs): State<Arc<Dirs>>, UrlPath(id): UrlPath<String>) -> Response {
    let g = graph::build(&notes(&dirs.repo));
    let Some(node) = g.nodes.iter().find(|n| n.id == id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let saved = dirs.found.lock().ok().and_then(|f| f.get(&id).cloned());
    if let Some(found) = saved {
        return Json(found).into_response();
    }
    let url = node.url.clone();
    let known = g.nodes.iter().flat_map(|n| [&n.title, &n.url]);
    let known: Vec<String> = known.cloned().collect();
    let search = move || {
        let (paper, others) = openalex::near(&url)?;
        Ok(related::rank(&paper, others, &known))
    };
    let answer: Result<Vec<Found>, String> = tokio::task::spawn_blocking(search)
        .await
        .unwrap_or_else(|_| Err("The search stopped unexpectedly. Try again.".into()));
    match answer {
        Ok(found) => {
            if let Ok(mut all) = dirs.found.lock() {
                all.insert(id, found.clone());
            }
            Json(found).into_response()
        }
        Err(why) => (StatusCode::BAD_GATEWAY, why).into_response(),
    }
}

/// The built PDF of a study note. The name may hold only letters, digits and hyphens, so no
/// other folder can be reached.
fn pdf_of(repo: &Path, id: &str) -> Option<PathBuf> {
    let name = id.strip_prefix("papers/")?;
    let safe = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    let note = repo.join("papers").join(name).with_extension("md");
    let pdf = note.with_extension("pdf");
    (safe && note.is_file() && pdf.is_file()).then_some(pdf)
}

async fn pdf_text(State(dirs): State<Arc<Dirs>>, UrlPath(id): UrlPath<String>) -> Response {
    let work = move || pdf::text(&pdf_of(&dirs.repo, &id)?);
    match tokio::task::spawn_blocking(work).await {
        Ok(Some(pages)) => Json(pages).into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn pdf_page(
    State(dirs): State<Arc<Dirs>>,
    UrlPath((number, id)): UrlPath<(u32, String)>,
) -> Response {
    let work = move || pdf::picture(&pdf_of(&dirs.repo, &id)?, number);
    match tokio::task::spawn_blocking(work).await {
        Ok(Some(png)) => ([(header::CONTENT_TYPE, "image/png")], png).into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn pdf_file(State(dirs): State<Arc<Dirs>>, UrlPath(id): UrlPath<String>) -> Response {
    match pdf_of(&dirs.repo, &id).and_then(|pdf| fs::read(pdf).ok()) {
        Some(bytes) => ([(header::CONTENT_TYPE, "application/pdf")], bytes).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn web_file(State(dirs): State<Arc<Dirs>>, request: Request) -> Response {
    match request.uri().path().trim_start_matches('/') {
        "" | "index.html" => match fs::read_to_string(dirs.web.join("index.html")) {
            Ok(page) => {
                let page = page.replace("\r\n", "\n");
                (
                    [(header::CONTENT_SECURITY_POLICY, policy(&page))],
                    Html(page),
                )
                    .into_response()
            }
            Err(_) => (
                StatusCode::NOT_FOUND,
                "Build the app first: see app/README.md",
            )
                .into_response(),
        },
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
        Some("woff2") => "font/woff2",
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
    async fn only_its_own_pages_may_save() {
        let repo = std::env::temp_dir().join(format!("dryad-save-{}", std::process::id()));
        fs::create_dir_all(repo.join("papers")).unwrap();
        fs::write(repo.join("papers/a.md"), "# A\n\n## In my own words\n").unwrap();
        let put = async |path: &str, origin: Option<&str>| {
            let mut request = Request::builder()
                .method("PUT")
                .uri(path)
                .header(header::HOST, ADDRESS)
                .header(header::CONTENT_TYPE, "application/json");
            if let Some(o) = origin {
                request = request.header(header::ORIGIN, o);
            }
            let request = request.body(Body::from(r#"["","Mine"]"#)).unwrap();
            let app = router(repo.clone(), repo.clone());
            app.oneshot(request).await.unwrap().status()
        };
        let own = format!("http://{ADDRESS}");
        let results = [
            put("/api/words/papers/a", Some("http://evil.example")).await,
            put("/api/words/papers/a", None).await,
            put("/api/words/papers/a", Some(&own)).await,
            put("/api/page/papers/a", Some(&own)).await,
        ];
        let note = fs::read_to_string(repo.join("papers/a.md")).unwrap();
        fs::remove_dir_all(&repo).unwrap();
        let codes = results.map(|s| s.as_u16());
        assert_eq!(codes, [403, 403, 204, 405]);
        assert!(note.contains("Mine"));
    }

    #[tokio::test]
    async fn refuses_files_outside_the_notes() {
        for path in [
            "/api/page/AGENTS",
            "/api/page/papers/../AGENTS",
            "/files/papers/figures/../../AGENTS.md",
            "/files/papers/figures/%2e%2e/%2e%2e/.git/config",
            "/files/papers/agent-undo.pdf",
            "/pdf/Detecting%20Misuse%20of%20Security%20APIs",
            "/pdf/papers/missing",
            "/pdf/papers/../../private",
            "/pdf/papers%2f..%2f..%2fprivate",
            "/page/1/ideas/1",
            "/api/related/https://arxiv.org/abs/0000.00000",
            "/api/pdf/README",
            "/api/marks/README",
            "/api/marks/papers/../AGENTS",
            "/api/words/ideas/1",
            "/..%2f..%2fCargo.toml",
            "/%2e%2e/src/index.html",
        ] {
            assert_eq!(status(ADDRESS, path).await, StatusCode::NOT_FOUND, "{path}");
        }
    }

    #[test]
    fn opens_only_pdfs_inside_the_papers_folder() {
        let repo = std::env::temp_dir().join(format!("dryad-pdf-{}", std::process::id()));
        fs::create_dir_all(repo.join("papers")).unwrap();
        for name in ["papers", "papers/a", "private"] {
            fs::write(repo.join(name).with_extension("md"), "x").unwrap();
            fs::write(repo.join(name).with_extension("pdf"), "x").unwrap();
        }
        let ids = ["papers/a", "papers/", "papers/../private"];
        let found = ids.map(|id| pdf_of(&repo, id).is_some());
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(found, [true, false, false]);
    }

    #[tokio::test]
    async fn serves_only_pngs_inside_the_figures_folder() {
        let repo = std::env::temp_dir().join(format!("dryad-test-{}", std::process::id()));
        fs::create_dir_all(repo.join("papers/figures/a")).unwrap();
        fs::write(repo.join("private.png"), "x").unwrap();
        fs::write(repo.join("papers/figures/a/ok.png"), "x").unwrap();
        let get = async |path: &str| {
            let request = Request::builder()
                .uri(path)
                .header(header::HOST, ADDRESS)
                .body(Body::empty())
                .unwrap();
            router(repo.clone(), repo.clone())
                .oneshot(request)
                .await
                .unwrap()
                .status()
        };
        let results = [
            get("/files/papers/figures/a/ok.png").await,
            get("/files/papers/figures/../../private.png").await,
            get("/files/papers/figures/%2e%2e/%2e%2e/private.png").await,
        ];
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            results,
            [StatusCode::OK, StatusCode::NOT_FOUND, StatusCode::NOT_FOUND]
        );
    }

    #[tokio::test]
    async fn both_start_addresses_allow_the_script_they_send() {
        let web = std::env::temp_dir().join(format!("dryad-web-{}", std::process::id()));
        fs::create_dir_all(&web).unwrap();
        let sent = "<script type=\"module\">\r\nrun()\r\n</script>";
        fs::write(web.join("index.html"), sent).unwrap();
        let mut found = vec![];
        for path in ["/", "/index.html"] {
            let request = Request::builder()
                .uri(path)
                .header(header::HOST, ADDRESS)
                .body(Body::empty())
                .unwrap();
            let response = router(web.clone(), web.clone())
                .oneshot(request)
                .await
                .unwrap();
            let allowed = response.headers()[header::CONTENT_SECURITY_POLICY].clone();
            let body = axum::body::to_bytes(response.into_body(), 1000)
                .await
                .unwrap();
            found.push((allowed, String::from_utf8(body.to_vec()).unwrap()));
        }
        fs::remove_dir_all(&web).unwrap();
        for (allowed, body) in found {
            assert!(body.contains("run()") && allowed.to_str().unwrap().contains("'sha256-"));
            assert_eq!(allowed.to_str().unwrap(), policy(&body));
        }
    }

    #[test]
    fn start_page_allows_only_its_own_script() {
        let policy = policy("<script type=\"module\">\nrun()\n</script>");
        // echo -en '\nrun()\n' | openssl dgst -sha256 -binary | base64
        assert!(
            policy.contains("'sha256-X8AAKgaI44zC2JgsZRJ4adpbl777tdE6qoD0mpUQwV4='"),
            "{policy}"
        );
        assert!(
            !policy
                .split("style-src")
                .next()
                .unwrap()
                .contains("unsafe-inline")
        );
    }
}
