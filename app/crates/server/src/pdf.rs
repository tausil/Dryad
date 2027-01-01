//! Pictures and text of the built PDFs, made by the Poppler tools that come with MiKTeX.

use axum::body::Bytes;
use dryad_core::pdf::{Page, pages};
use std::{
    collections::HashMap,
    fs,
    path::Path,
    process::Command,
    sync::{LazyLock, Mutex},
};

/// Sharp at normal zoom on a high-density screen, and still quick to draw.
const DPI: &str = "180";

/// Finished results, kept until the server stops. The key includes the file's time, so a
/// rebuilt PDF is read again.
static DONE: LazyLock<Mutex<HashMap<String, Bytes>>> = LazyLock::new(Default::default);

pub fn text(pdf: &Path) -> Option<Vec<Page>> {
    let out = run("pdftotext", &["-bbox", &plain(pdf), "-"], pdf)?;
    Some(pages(&String::from_utf8_lossy(&out))).filter(|p| !p.is_empty())
}

pub fn picture(pdf: &Path, page: u32) -> Option<Bytes> {
    let n = page.to_string();
    run(
        "pdftoppm",
        &["-png", "-r", DPI, "-f", &n, "-l", &n, &plain(pdf)],
        pdf,
    )
}

fn run(tool: &str, args: &[&str], pdf: &Path) -> Option<Bytes> {
    let changed = fs::metadata(pdf).ok()?.modified().ok()?;
    let key = format!("{tool} {args:?} {changed:?}");
    if let Some(done) = DONE.lock().ok()?.get(&key) {
        return Some(done.clone());
    }
    // Git for Windows has an older `pdftotext` that lacks `-bbox`, so MiKTeX's name goes first.
    let out = [format!("miktex-{tool}"), tool.to_string()]
        .iter()
        .filter_map(|name| Command::new(name).args(args).output().ok())
        .find(|out| out.status.success() && !out.stdout.is_empty())?;
    let out = Bytes::from(out.stdout);
    DONE.lock().ok()?.insert(key, out.clone());
    Some(out)
}

/// Windows adds `\\?\` to full paths, which these tools cannot open.
fn plain(path: &Path) -> String {
    let path = path.to_string_lossy();
    path.strip_prefix(r"\\?\").unwrap_or(&path).to_string()
}
