//! The "In my own words" section of a study note, the only part of a note the app may edit.

const TITLE: &str = "## In my own words";

/// What the owner has written there. `None` if the note has no such section.
pub fn read(note: &str) -> Option<String> {
    let note = note.replace("\r\n", "\n");
    let (from, to) = section(&note)?;
    Some(note[from..to].trim().to_string())
}

/// The note with that section replaced and everything else left exactly as it was.
pub fn write(note: &str, words: &str) -> Result<String, &'static str> {
    let words = words.replace("\r\n", "\n");
    let heading = |l: &str| l.starts_with("# ") || l.starts_with("## ");
    if words.lines().any(heading) || words.contains("<!--") {
        return Err("A line cannot start with # or ##, and <!-- cannot be used here.");
    }
    let windows = note.contains("\r\n");
    let plain = note.replace("\r\n", "\n");
    let (from, to) = section(&plain).ok_or("This note has no section called In my own words.")?;
    let rest = &plain[to..];
    let words = match words.trim() {
        "" => String::new(),
        w => format!("\n{w}\n"),
    };
    let gap = if rest.is_empty() { "" } else { "\n" };
    let out = format!("{}\n{words}{gap}{rest}", plain[..from].trim_end());
    Ok(if windows {
        out.replace('\n', "\r\n")
    } else {
        out
    })
}

/// From after the heading and its comment to the next heading.
fn section(note: &str) -> Option<(usize, usize)> {
    let title = note.find(&format!("\n{TITLE}\n"))? + 1;
    let mut from = title + TITLE.len() + 1;
    let to = note[from..]
        .find("\n## ")
        .map_or(note.len(), |i| from + i + 1);
    if let Some(rest) = note[from..to].trim_start().strip_prefix("<!--") {
        from = to - rest.len() + rest.find("-->")? + 3;
    }
    Some((from, to))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE: &str = "# A\r\n\r\ntext\r\n\r\n## In my own words\r\n\r\n<!-- Only the owner. -->\r\n\r\n## Next\r\n\r\nmore\r\n";

    #[test]
    fn only_that_section_changes() {
        assert_eq!(read(NOTE).as_deref(), Some(""));
        let once = write(NOTE, "First.\nSecond.").unwrap();
        assert_eq!(read(&once).as_deref(), Some("First.\nSecond."));
        assert_eq!(
            once,
            NOTE.replace("-->\r\n", "-->\r\n\r\nFirst.\r\nSecond.\r\n")
        );
        assert_eq!(write(&once, "First.\nSecond.").unwrap(), once);
        assert_eq!(write(&once, "").unwrap(), NOTE);
    }

    #[test]
    fn works_as_the_last_section() {
        let note = "# A\n\n## In my own words\n\n<!-- Only the owner. -->\n";
        let once = write(note, "Mine").unwrap();
        assert_eq!(once, format!("{note}\nMine\n"));
        assert_eq!(write(&once, " ").unwrap(), note);
    }

    #[test]
    fn refuses_what_would_break_the_note() {
        assert!(write(NOTE, "fine\n## New section").is_err());
        assert!(write("# A\n", "x").is_err());
        assert_eq!(read("# A\n"), None);
    }
}
