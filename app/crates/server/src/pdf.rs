//! Pictures and text of the built PDFs, made by the Poppler tools that come with MiKTeX.

use axum::body::Bytes;
use dryad_core::pdf::{Page, pages};
use std::{collections::VecDeque, fs, path::Path, process::Command, sync::Mutex};

/// Sharp at normal zoom on a high-density screen, and still quick to draw.
const DPI: &str = "180";

/// The latest results. The key includes the file's time, so a rebuilt PDF is read again.
static DONE: Mutex<VecDeque<(String, Bytes)>> = Mutex::new(VecDeque::new());
/// About 20 MB of pages.
const KEEP: usize = 60;
/// One tool runs at a time, which keeps a small laptop responsive and never makes a page twice.
static BUSY: Mutex<()> = Mutex::new(());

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
    let done = || {
        let all = DONE.lock().ok()?;
        all.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone())
    };
    if let Some(out) = done() {
        return Some(out);
    }
    let _turn = BUSY.lock().ok()?;
    if let Some(out) = done() {
        return Some(out);
    }
    // Git for Windows has an older `pdftotext` that lacks `-bbox`, so MiKTeX's name goes first.
    let out = [format!("miktex-{tool}"), tool.to_string()]
        .iter()
        .filter_map(|name| Command::new(name).args(args).output().ok())
        .find(|out| out.status.success() && !out.stdout.is_empty())?;
    let out = Bytes::from(out.stdout);
    let mut all = DONE.lock().ok()?;
    all.push_back((key, out.clone()));
    if all.len() > KEEP {
        all.pop_front();
    }
    Some(out)
}

/// Windows adds `\\?\` to full paths, which these tools cannot open.
fn plain(path: &Path) -> String {
    let path = path.to_string_lossy();
    path.strip_prefix(r"\\?\").unwrap_or(&path).to_string()
}
