//! Pictures and text of the built PDFs, made by the Poppler tools that come with MiKTeX.

use axum::body::Bytes;
use dryad_core::pdf::{Page, pages};
use std::{
    collections::VecDeque,
    fs,
    io::Read,
    path::Path,
    process::{Command, Stdio},
    sync::{Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

/// Sharp at normal zoom on a high-density screen, and still quick to draw.
const DPI: &str = "180";

/// The latest results. The key includes the file's time, so a rebuilt PDF is read again.
static DONE: Mutex<VecDeque<(String, Bytes)>> = Mutex::new(VecDeque::new());
/// About 20 MB of pages.
const KEEP: usize = 60;
/// One tool runs at a time, which keeps a small laptop responsive and never makes a page twice.
static BUSY: Mutex<()> = Mutex::new(());
/// A page takes about a second, so a tool still running after this long is stuck.
const WAIT: Duration = Duration::from_secs(20);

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
    let until = Instant::now() + WAIT;
    // Git for Windows has an older `pdftotext` that lacks `-bbox`, so MiKTeX's name goes first.
    let out = [format!("miktex-{tool}"), tool.to_string()]
        .iter()
        .find_map(|name| output(Command::new(name).args(args), until))?;
    let out = Bytes::from(out);
    let mut all = DONE.lock().ok()?;
    all.push_back((key, out.clone()));
    if all.len() > KEEP {
        all.pop_front();
    }
    Some(out)
}

/// What a command prints, or nothing if it fails or is still running at the given time.
fn output(command: &mut Command, until: Instant) -> Option<Vec<u8>> {
    let quiet = command.stdin(Stdio::null()).stderr(Stdio::null());
    let mut child = quiet.stdout(Stdio::piped()).spawn().ok()?;
    let mut pipe = child.stdout.take()?;
    let (send, printed) = mpsc::channel();
    thread::spawn(move || {
        let mut out = vec![];
        let read = pipe.read_to_end(&mut out);
        let _ = send.send(read.is_ok().then_some(out));
    });
    let left = || until.saturating_duration_since(Instant::now());
    let out = printed.recv_timeout(left()).ok().flatten();
    // A tool can close its output and still not end, so its exit has the same limit.
    while !left().is_zero() && out.is_some() {
        if let Some(ended) = child.try_wait().ok()? {
            return out.filter(|o| ended.success() && !o.is_empty());
        }
        thread::sleep(Duration::from_millis(5));
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

/// Windows adds `\\?\` to full paths, which these tools cannot open.
fn plain(path: &Path) -> String {
    let path = path.to_string_lossy();
    path.strip_prefix(r"\\?\").unwrap_or(&path).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stuck_tool_is_stopped() {
        let start = Instant::now();
        // The test program itself stands in for a tool that never finishes.
        let mut stuck = Command::new(std::env::current_exe().unwrap());
        stuck.args(["--ignored", "--exact", "pdf::tests::sleeps"]);
        assert_eq!(output(&mut stuck, start + Duration::from_millis(300)), None);
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    #[ignore = "only run by a_stuck_tool_is_stopped"]
    fn sleeps() {
        thread::sleep(Duration::from_secs(10));
    }

    #[test]
    fn a_working_tool_gives_its_output() {
        let mut list = Command::new(std::env::current_exe().unwrap());
        let out = output(list.arg("--list"), Instant::now() + Duration::from_secs(10)).unwrap();
        assert!(String::from_utf8_lossy(&out).contains("a_stuck_tool_is_stopped"));
    }
}
