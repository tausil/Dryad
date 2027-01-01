//! The only code that writes files: private marks, and the owner's own words in a note.

use dryad_core::{
    marks::{self, Change, Mark},
    words,
};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

/// Why nothing was saved.
#[derive(Debug, PartialEq)]
pub enum Refused<T> {
    /// It was changed elsewhere. Holds the saved version.
    Changed(T),
    /// A sentence for the person.
    Failed(String),
}

/// One save at a time, so two tabs cannot undo each other's work.
static BUSY: Mutex<()> = Mutex::new(());

/// The file for a page's marks. Pages are in one folder, with letters, digits and hyphens in
/// their names, so nothing outside `annotations/` can be reached.
fn marks_file(repo: &Path, id: &str) -> Option<PathBuf> {
    let (folder, name) = id.split_once('/')?;
    let safe = |c: char| c.is_ascii_alphanumeric() || c == '-';
    let ok = matches!(folder, "papers" | "concepts" | "ideas")
        && !name.is_empty()
        && name.chars().all(safe);
    ok.then(|| {
        repo.join("annotations")
            .join(folder)
            .join(format!("{name}.json"))
    })
}

pub fn marks(repo: &Path, id: &str) -> Result<Vec<Mark>, String> {
    let path = marks_file(repo, id).ok_or("This page cannot be marked.")?;
    let shown = format!("annotations/{id}.json");
    match fs::read_to_string(path) {
        Ok(text) => marks::read(&text).ok_or(format!(
            "{shown} could not be read, so nothing will be saved over it. Repair or move that file, then reload."
        )),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(vec![]),
        Err(_) => Err(format!("{shown} could not be opened.")),
    }
}

pub fn change(repo: &Path, id: &str, change: Change) -> Result<(), Refused<Box<Option<Mark>>>> {
    let _turn = BUSY.lock();
    let path = marks_file(repo, id).ok_or(Refused::Failed("This page cannot be marked.".into()))?;
    let seen = fs::read_to_string(&path).ok();
    let mut all = marks(repo, id).map_err(Refused::Failed)?;
    change.apply(&mut all).map_err(Refused::Changed)?;
    let source = match id.starts_with("ideas/") {
        true => "ideas.md".to_string(),
        false => format!("{id}.md"),
    };
    swap(&path, seen.as_deref(), &marks::write(&source, &all)).map_err(Refused::Failed)
}

fn note_file(repo: &Path, id: &str) -> Option<PathBuf> {
    marks_file(repo, id).filter(|_| id.starts_with("papers/"))?;
    Some(repo.join(format!("{id}.md"))).filter(|p| p.is_file())
}

/// What the owner wrote in a note's own section.
pub fn words(repo: &Path, id: &str) -> Option<String> {
    words::read(&fs::read_to_string(note_file(repo, id)?).ok()?)
}

pub fn set_words(repo: &Path, id: &str, was: &str, now: &str) -> Result<(), Refused<String>> {
    let fail = |why: &str| Refused::Failed(why.to_string());
    let _turn = BUSY.lock();
    let path = note_file(repo, id).ok_or(fail("This note was not found."))?;
    let note = fs::read_to_string(&path).map_err(|_| fail("The note could not be opened."))?;
    let saved =
        words::read(&note).ok_or(fail("This note has no section called In my own words."))?;
    if saved == now.trim() {
        return Ok(());
    }
    if saved != was.trim() {
        return Err(Refused::Changed(saved));
    }
    let new = words::write(&note, now).map_err(fail)?;
    swap(&path, Some(&note), &new).map_err(Refused::Failed)
}

/// Write beside the file, then swap it in, so a crash never leaves half a file. `seen` is what
/// the file held when this save began: an editor may have saved the same file since.
fn swap(path: &Path, seen: Option<&str>, text: &str) -> Result<(), String> {
    let new = path.with_extension("saving");
    let save = || {
        fs::create_dir_all(path.parent().unwrap_or(path))?;
        let mut file = fs::File::create(&new)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        if fs::read_to_string(path).ok().as_deref() != seen {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        fs::rename(&new, path)
    };
    save().map_err(|e: io::Error| {
        let _ = fs::remove_file(&new);
        if e.kind() == io::ErrorKind::AlreadyExists {
            return "Another program saved this file at the same moment, so nothing was written over it. Try again.".into();
        }
        "The file could not be written. Check that the disk is not full and that no other program has the file open.".into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let repo = std::env::temp_dir().join(format!("dryad-{name}-{}", std::process::id()));
        fs::create_dir_all(repo.join("papers")).unwrap();
        repo
    }

    #[test]
    fn a_save_by_another_program_is_not_overwritten() {
        let path = folder("meanwhile").join("note.md");
        fs::write(&path, "theirs").unwrap();
        assert!(swap(&path, Some("before"), "mine").is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "theirs");
        assert!(!path.with_extension("saving").exists());
        assert_eq!(swap(&path, Some("theirs"), "mine"), Ok(()));
    }

    #[test]
    fn marks_survive_and_damaged_files_are_left_alone() {
        let repo = folder("marks");
        let one = Mark {
            id: "1".into(),
            note: "Mine".into(),
            ..Default::default()
        };
        let add = Change {
            was: None,
            now: Some(one.clone()),
        };
        let results = (
            marks(&repo, "papers/a"),
            change(&repo, "papers/a", add.clone()),
            marks(&repo, "papers/a"),
        );
        let file = repo.join("annotations/papers/a.json");
        let left: Vec<_> = fs::read_dir(file.parent().unwrap()).unwrap().collect();
        fs::write(&file, "{ broken").unwrap();
        let refused = change(&repo, "papers/a", add);
        let after = fs::read_to_string(&file).unwrap();
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(results, (Ok(vec![]), Ok(()), Ok(vec![one])));
        assert_eq!(left.len(), 1, "no half-written file stays behind");
        assert!(matches!(refused, Err(Refused::Failed(_))));
        assert_eq!(after, "{ broken");
    }

    #[test]
    fn own_words_are_saved_unless_the_note_changed() {
        let repo = folder("words");
        let file = repo.join("papers/a.md");
        fs::write(&file, "# A\n\n## In my own words\n").unwrap();
        let first = set_words(&repo, "papers/a", "", "Mine");
        let stale = set_words(&repo, "papers/a", "", "Other");
        let read = words(&repo, "papers/a");
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(first, Ok(()));
        assert_eq!(stale, Err(Refused::Changed("Mine".into())));
        assert_eq!(read.as_deref(), Some("Mine"));
    }

    #[test]
    fn nothing_outside_the_two_places_can_be_written() {
        let repo = folder("paths");
        fs::write(repo.join("README.md"), "# A\n\n## In my own words\n").unwrap();
        for id in [
            "README",
            "papers/",
            "papers/../README",
            "papers/a/b",
            "ideas/1.x",
            "https://arxiv.org/abs/1",
            "papers\\a",
        ] {
            assert_eq!(marks_file(&repo, id), None, "{id}");
            assert_eq!(note_file(&repo, id), None, "{id}");
        }
        assert_eq!(note_file(&repo, "ideas/1"), None);
        fs::remove_dir_all(&repo).unwrap();
        let ignored = include_str!("../../../../.gitignore");
        assert!(
            ignored.lines().any(|l| l == "/annotations/"),
            "marks must stay out of git"
        );
    }
}
