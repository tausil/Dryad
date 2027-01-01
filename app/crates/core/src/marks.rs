//! Highlights and notes: how they are stored, changed, and found again in an edited text.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Why something was marked. Each has its own colour and its name in words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Label {
    #[default]
    Important,
    Question,
    Build,
}

impl Label {
    pub const ALL: [Label; 3] = [Label::Important, Label::Question, Label::Build];

    pub fn name(self) -> &'static str {
        match self {
            Label::Important => "Important",
            Label::Question => "Question",
            Label::Build => "To build",
        }
    }
}

/// One highlight with an optional note. Without a quote it is a note on the whole page.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub id: String,
    pub created: String,
    pub label: Label,
    pub quote: String,
    /// The words just before and after the quote, to find it again.
    pub before: String,
    pub after: String,
    pub note: String,
}

/// A new, edited or deleted mark. `was` is what the app believes is saved now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub was: Option<Mark>,
    pub now: Option<Mark>,
}

impl Change {
    /// Apply to the saved marks. If the saved mark is not what the app expected, nothing
    /// changes and the saved one is returned, so neither version is lost.
    pub fn apply(self, all: &mut Vec<Mark>) -> Result<(), Box<Option<Mark>>> {
        let Some(id) = self.was.as_ref().or(self.now.as_ref()).map(|m| &m.id) else {
            return Ok(());
        };
        let place = all.iter().position(|m| m.id == *id);
        let saved = place.map(|i| all[i].clone());
        if saved == self.now {
            return Ok(()); // already saved, for example when an answer got lost
        }
        if saved != self.was {
            return Err(saved.into());
        }
        match (place, self.now) {
            (Some(i), Some(m)) if m.id == all[i].id => all[i] = m,
            (Some(i), None) => drop(all.remove(i)),
            (None, Some(m)) => all.push(m),
            _ => return Err(saved.into()),
        }
        Ok(())
    }
}

/// The file for one page, as a W3C Web Annotation page.
pub fn write(source: &str, all: &[Mark]) -> String {
    let items: Vec<Value> = all
        .iter()
        .map(|m| {
            let mut body = vec![];
            // A note on the whole page has no label on screen, so the file has none either.
            if !m.quote.is_empty() {
                body.push(json!({
                    "type": "TextualBody", "purpose": "tagging", "value": m.label.name()
                }));
            }
            if !m.note.is_empty() {
                body.push(json!({
                    "type": "TextualBody", "purpose": "commenting",
                    "format": "text/plain", "value": m.note
                }));
            }
            let mut target = json!({ "source": source });
            if !m.quote.is_empty() {
                target["selector"] = json!({
                    "type": "TextQuoteSelector",
                    "exact": m.quote, "prefix": m.before, "suffix": m.after
                });
            }
            json!({
                "id": m.id, "type": "Annotation", "created": m.created,
                "motivation": if m.quote.is_empty() { "commenting" } else { "highlighting" },
                "body": body, "target": target
            })
        })
        .collect();
    let page = json!({
        "@context": "http://www.w3.org/ns/anno.jsonld", "type": "AnnotationPage", "items": items
    });
    format!("{page:#}\n")
}

/// Read such a file. `None` if any part is not understood, so it is never saved over.
pub fn read(text: &str) -> Option<Vec<Mark>> {
    let page: Value = serde_json::from_str(text).ok()?;
    let word = |v: &Value| v.as_str().map(String::from);
    let one = |a: &Value| {
        let body = a["body"].as_array()?;
        let of = |purpose| body.iter().find(|b| b["purpose"] == purpose);
        let quote = &a["target"]["selector"];
        let label = match of("tagging") {
            Some(tag) => Label::ALL.into_iter().find(|l| tag["value"] == l.name())?,
            None if quote.is_null() => Label::default(),
            None => return None,
        };
        let part = |name: &str| {
            let empty = || Some(String::new());
            if quote.is_null() {
                empty()
            } else {
                word(&quote[name])
            }
        };
        Some(Mark {
            id: word(&a["id"])?,
            created: word(&a["created"])?,
            label,
            quote: part("exact")?,
            before: part("prefix")?,
            after: part("suffix")?,
            note: of("commenting").map_or(Some(String::new()), |b| word(&b["value"]))?,
        })
    };
    page["items"].as_array()?.iter().map(one).collect()
}

/// How many characters of the surroundings are kept on each side.
const AROUND: usize = 60;
/// Enough matching characters beside a quote to trust it. A long quote needs fewer, but never
/// none: the same sentence can stand in two places.
const SURE: usize = 12;
const LONG: usize = 50;
const SURE_LONG: usize = 4;

/// A text prepared for finding quotes. Spaces, line breaks and hyphens are ignored, because
/// the PDF pages and the plain text of one note break their lines differently.
pub struct Text {
    chars: Vec<char>,
    /// The characters that count, and where each one sits in `chars`.
    solid: Vec<char>,
    at: Vec<usize>,
}

impl Text {
    pub fn new(text: &str) -> Self {
        let chars: Vec<char> = text.chars().collect();
        let (mut solid, mut at) = (vec![], vec![]);
        for (i, &c) in chars.iter().enumerate() {
            let next = chars[i + 1..].iter().find(|c| !c.is_whitespace());
            // A minus before a number changes its meaning, so it stays.
            let dash = matches!(c, '-' | '\u{2010}' | '\u{2011}' | '\u{2212}');
            let skip = c.is_whitespace()
                || matches!(c, '\u{ad}' | '\u{200b}' | '•')
                || (dash && !next.is_some_and(char::is_ascii_digit));
            if skip {
                continue;
            }
            let same = match c {
                '‘' | '’' => "'",
                '“' | '”' => "\"",
                'ﬁ' => "fi",
                'ﬂ' => "fl",
                'ﬀ' => "ff",
                'ﬃ' => "ffi",
                'ﬄ' => "ffl",
                '–' | '—' | '-' | '\u{2010}' | '\u{2011}' | '\u{2212}' => "-",
                _ => "",
            };
            if same.is_empty() {
                solid.push(c);
                at.push(i);
            }
            for s in same.chars() {
                solid.push(s);
                at.push(i);
            }
        }
        Self { chars, solid, at }
    }

    /// Where the marked words are, as a range of characters. `None` unless one place is
    /// clearly the right one.
    pub fn find(&self, mark: &Mark) -> Option<(usize, usize)> {
        let (quote, before, after) = (
            Text::new(&mark.quote).solid,
            Text::new(&mark.before).solid,
            Text::new(&mark.after).solid,
        );
        if quote.is_empty() {
            return None;
        }
        let n = quote.len();
        let need = if n >= LONG { SURE_LONG } else { SURE };
        let mut best: Option<(usize, usize)> = None;
        let mut tied = false;
        for i in 0..(self.solid.len() + 1).saturating_sub(n) {
            if self.solid[i..i + n] != quote[..] {
                continue;
            }
            let (start, end) = (self.at[i], self.at[i + n - 1] + 1);
            if self.inside_word(start) || self.inside_word(end) {
                continue;
            }
            let same = |(a, b): &(&char, &char)| a == b;
            let left = self.solid[..i].iter().rev().zip(before.iter().rev());
            let right = self.solid[i + n..].iter().zip(&after);
            let (left, right) = (
                left.take_while(same).count(),
                right.take_while(same).count(),
            );
            // Surroundings that match to their very end are as good as they can be.
            let all_of = |got: usize, all: &[char]| got >= need.min(all.len().max(1));
            let sure = all_of(left, &before)
                || all_of(right, &after)
                || (before.is_empty() && after.is_empty());
            if !sure {
                continue;
            }
            let score = left + right;
            tied = best.is_some_and(|(s, _)| s == score)
                || (tied && best.is_some_and(|(s, _)| s > score));
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, i));
            }
        }
        let (_, i) = best.filter(|_| !tied)?;
        Some((self.at[i], self.at[i + n - 1] + 1))
    }

    /// A new mark for a selected range, widened to whole words. `None` if it holds no words.
    pub fn mark(&self, mut start: usize, mut end: usize) -> Option<Mark> {
        end = end.min(self.chars.len());
        let blank = |c: &char| c.is_whitespace();
        while start < end && blank(&self.chars[start]) {
            start += 1;
        }
        while start < end && blank(&self.chars[end - 1]) {
            end -= 1;
        }
        if start >= end {
            return None;
        }
        while self.inside_word(start) {
            start -= 1;
        }
        while self.inside_word(end) {
            end += 1;
        }
        let piece = |a: usize, b: usize| tidy(&self.chars[a..b]);
        let quote = piece(start, end);
        quote.chars().any(char::is_alphanumeric).then(|| Mark {
            quote,
            before: piece(start.saturating_sub(AROUND), start),
            after: piece(end, (end + AROUND).min(self.chars.len())),
            ..Default::default()
        })
    }

    fn inside_word(&self, i: usize) -> bool {
        i > 0
            && i < self.chars.len()
            && self.chars[i - 1].is_alphanumeric()
            && self.chars[i].is_alphanumeric()
    }
}

/// One line of text, with words that were split at a line end joined again.
fn tidy(chars: &[char]) -> String {
    let text: String = chars.iter().collect();
    let mut out = String::new();
    for line in text.lines() {
        let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            continue;
        }
        let split = out.ends_with('-') && line.starts_with(char::is_lowercase);
        if split {
            out.pop();
        } else if !out.is_empty() {
            out.push(' ');
        }
        out += &line;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE: &str = "The glasses remove a cue after 0.5 s. An empty display could suggest a clear road. \
        The model was tested once. Later, the model was tested again outdoors.";

    fn select(text: &str, words: &str) -> Mark {
        let byte = text.find(words).unwrap();
        let start = text[..byte].chars().count();
        Text::new(text)
            .mark(start, start + words.chars().count())
            .unwrap()
    }

    fn found(text: &str, mark: &Mark) -> Option<String> {
        let (a, b) = Text::new(text).find(mark)?;
        Some(text.chars().skip(a).take(b - a).collect())
    }

    #[test]
    fn an_edit_elsewhere_keeps_the_highlight() {
        let mark = select(NOTE, "An empty display");
        let edited = NOTE.replace(
            "The glasses remove",
            "After a pause, the new glasses take away",
        );
        assert_eq!(found(&edited, &mark).as_deref(), Some("An empty display"));
    }

    #[test]
    fn an_edited_quote_is_not_guessed() {
        let mark = select(NOTE, "could suggest a clear road");
        for now in [
            "might suggest a clear road",
            "could suggest a clear roadway",
            "could not suggest a clear road",
        ] {
            let edited = NOTE.replace("could suggest a clear road", now);
            assert_eq!(found(&edited, &mark), None, "{now}");
        }
    }

    #[test]
    fn repeated_words_go_to_the_right_place() {
        let second = NOTE.rfind("model").unwrap();
        let mark = Text::new(NOTE).mark(second, second + 5).unwrap();
        assert_eq!(Text::new(NOTE).find(&mark), Some((second, second + 5)));
        // Once that sentence is gone, the other "model" must not inherit the highlight.
        let edited = NOTE.replace(" Later, the model was tested again outdoors.", "");
        assert_eq!(found(&edited, &mark), None);
        // Two places with the same surroundings are not a clear match either.
        let twice = format!("{NOTE} {NOTE}");
        assert_eq!(found(&twice, &select(NOTE, "An empty display")), None);
    }

    #[test]
    fn a_long_sentence_does_not_move_to_its_twin() {
        let twin = "The warning must disappear when the data behind it is too old to trust.";
        let text = format!("First part. {twin} Then the test. Second part: {twin} The end.");
        let at = text.rfind(twin).unwrap();
        let mark = Text::new(&text).mark(at, at + twin.len()).unwrap();
        assert_eq!(Text::new(&text).find(&mark), Some((at, at + twin.len())));
        let edited = format!("First part. {twin} Then the test.");
        assert_eq!(found(&edited, &mark), None);
    }

    #[test]
    fn page_line_breaks_do_not_matter() {
        let mark = select(
            "A margin stops the blind-spot switching back \u{201c}and forth\u{201d}.",
            "blind-spot switching",
        );
        let page = "A margin stops the blind-\nspot switch-\ning back \"and forth\".";
        assert_eq!(
            found(page, &mark).as_deref(),
            Some("blind-\nspot switch-\ning")
        );
        let mark = select(page, "switch-\ning");
        assert_eq!(mark.quote, "switching");
    }

    #[test]
    fn a_minus_before_a_number_counts() {
        let mark = select("The change was -5 points on the second test.", "-5 points");
        assert_eq!(
            found("The change was 5 points on the second test.", &mark),
            None
        );
    }

    #[test]
    fn selections_grow_to_whole_words() {
        let start = NOTE.find("mpty").unwrap();
        let mark = Text::new(NOTE).mark(start, start + 7).unwrap();
        assert_eq!(mark.quote, "empty display");
        assert_eq!(Text::new("a  . b").mark(1, 4), None);
    }

    #[test]
    fn files_keep_everything_and_damaged_ones_are_refused() {
        let mut mark = select(NOTE, "An empty display");
        (mark.id, mark.created) = ("urn:dryad:1".into(), "2027-01-01T00:00:00Z".into());
        (mark.note, mark.label) = ("Ask a \"real\" walker\nabout this".into(), Label::Question);
        let page = Mark {
            id: "urn:dryad:2".into(),
            note: "Whole page".into(),
            ..Default::default()
        };
        let all = vec![mark, page];
        let file = write("papers/a.md", &all);
        assert_eq!(read(&file), Some(all));
        assert_eq!(read(&file.replace("\"exact\"", "\"exacct\"")), None);
        assert_eq!(read(&file[..file.len() / 2]), None);
    }

    #[test]
    fn a_change_never_overwrites_another_version() {
        let one = Mark {
            id: "1".into(),
            ..Default::default()
        };
        let mine = Mark {
            note: "mine".into(),
            ..one.clone()
        };
        let theirs = Mark {
            note: "theirs".into(),
            ..one.clone()
        };
        let change = |was: Option<&Mark>, now: Option<&Mark>| Change {
            was: was.cloned(),
            now: now.cloned(),
        };
        let mut all = vec![];
        assert_eq!(change(None, Some(&one)).apply(&mut all), Ok(()));
        assert_eq!(change(Some(&one), Some(&theirs)).apply(&mut all), Ok(()));
        assert_eq!(
            change(Some(&one), Some(&mine)).apply(&mut all),
            Err(Some(theirs.clone()).into())
        );
        assert_eq!(
            change(Some(&one), None).apply(&mut all),
            Err(Some(theirs.clone()).into())
        );
        assert_eq!(all, std::slice::from_ref(&theirs));
        assert_eq!(change(Some(&theirs), None).apply(&mut all), Ok(()));
        assert_eq!(
            change(Some(&theirs), Some(&mine)).apply(&mut all),
            Err(None.into())
        );
        // Sending the same change twice is harmless.
        assert_eq!(change(Some(&theirs), None).apply(&mut all), Ok(()));
    }
}
