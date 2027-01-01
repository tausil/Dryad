//! The text of a PDF and where it sits, so a page picture can be selected and searched.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub width: f64,
    pub height: f64,
    pub lines: Vec<Line>,
}

/// One printed line: its left edge, its bottom edge, its size and its words.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub text: String,
}

/// Read the output of `pdftotext -bbox`, joining neighbouring words into lines.
pub fn pages(bbox: &str) -> Vec<Page> {
    let mut out: Vec<Page> = vec![];
    for row in bbox.lines().map(str::trim) {
        if row.starts_with("<page ") {
            out.push(Page {
                width: number(row, "width"),
                height: number(row, "height"),
                lines: vec![],
            });
        } else if row.starts_with("<word ")
            && let Some(page) = out.last_mut()
            && let Some((_, rest)) = row.split_once('>')
        {
            let text = plain(rest.trim_end_matches("</word>"));
            let (x0, x1) = (number(row, "xMin"), number(row, "xMax"));
            let (y0, y1) = (number(row, "yMin"), number(row, "yMax"));
            match page.lines.last_mut() {
                Some(l)
                    if (l.y - y1).abs() < 2.0
                        && (-1.0..l.height).contains(&(x0 - l.x - l.width)) =>
                {
                    l.text += " ";
                    l.text += &text;
                    l.width = x1 - l.x;
                }
                _ => page.lines.push(Line {
                    x: x0,
                    y: y1,
                    width: x1 - x0,
                    height: y1 - y0,
                    text,
                }),
            }
        }
    }
    out
}

fn number(row: &str, name: &str) -> f64 {
    row.split_once(&format!("{name}=\""))
        .and_then(|(_, rest)| rest.split('"').next())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0)
}

fn plain(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_become_lines_but_columns_stay_apart() {
        let p = pages(
            r#"<page width="612.0" height="792.0">
    <word xMin="50" yMin="100" xMax="80" yMax="110">R&amp;D</word>
    <word xMin="83" yMin="100" xMax="110" yMax="110">notes</word>
    <word xMin="320" yMin="100" xMax="350" yMax="110">Right</word>
    <word xMin="50" yMin="112" xMax="80" yMax="122">next</word>
  </page>
  <page width="612.0" height="792.0">
  </page>"#,
        );
        assert_eq!((p.len(), p[0].width, p[0].height), (2, 612.0, 792.0));
        let text: Vec<_> = p[0].lines.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(text, ["R&D notes", "Right", "next"]);
        assert_eq!((p[0].lines[0].x, p[0].lines[0].width), (50.0, 60.0));
    }
}
