use crate::graph::{Files, page, resolve};
use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd};
use pulldown_latex::{Parser as Latex, RenderConfig, Storage, config::DisplayMode, push_mathml};

/// Markdown to safe HTML. `dir` is the note's folder, used to resolve relative links.
/// A link to a page that is not in `files` becomes plain text.
///
/// Raw HTML is escaped except for the quiz tags, links go only to the web or to pages here,
/// and images load only from this repo, so a note cannot run code or call other sites.
pub fn html(markdown: &str, dir: &str, files: &Files) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_MATH;
    let mut events: Vec<Event> = vec![];
    let mut image: Option<(Option<String>, String)> = None;
    let mut open_links = vec![];
    for event in Parser::new_ext(markdown, options) {
        if let Some((_, alt)) = &mut image
            && !matches!(event, Event::End(TagEnd::Image))
        {
            if let Event::Text(t) | Event::Code(t) = &event {
                *alt += t;
            }
            continue;
        }
        events.push(match event {
            Event::Start(Tag::Image { dest_url, .. }) => {
                let src = (!dest_url.contains(':'))
                    .then(|| resolve(dir, &dest_url))
                    .flatten();
                image = Some((src, String::new()));
                continue;
            }
            Event::End(TagEnd::Image) => {
                let (src, alt) = image.take().unwrap_or_default();
                let alt = escape(&alt);
                raw(match src {
                    Some(s) => format!(
                        "<img src=\"/files/{}\" alt=\"{alt}\"><span class=\"caption\">{alt}</span>",
                        escape(&s)
                    ),
                    None => alt,
                })
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                let tag = link(&dest_url, dir, files);
                open_links.push(tag.is_some());
                raw(tag.unwrap_or_default())
            }
            Event::End(TagEnd::Link) => raw(if open_links.pop() == Some(true) {
                "</a>".into()
            } else {
                String::new()
            }),
            Event::Html(h) | Event::InlineHtml(h) => raw(quiz_tags_only(&h)),
            Event::InlineMath(m) => raw(math(&m, DisplayMode::Inline)),
            Event::DisplayMath(m) => raw(math(&m, DisplayMode::Block)),
            other => other,
        });
    }
    let mut out = String::new();
    pulldown_cmark::html::push_html(&mut out, events.into_iter());
    out
}

fn raw<'a>(s: String) -> Event<'a> {
    Event::InlineHtml(CowStr::from(s))
}

fn link(url: &str, dir: &str, files: &Files) -> Option<String> {
    if url.starts_with("https://") || url.starts_with("http://") {
        return Some(format!(
            "<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">",
            escape(url)
        ));
    }
    let path = resolve(dir, url)?;
    Some(format!(
        "<a href=\"#{}\">",
        escape(
            path.strip_suffix(".md")
                .filter(|id| page(files, id).is_some())?
        )
    ))
}

fn math(latex: &str, display_mode: DisplayMode) -> String {
    // As commands, so no raw angle bracket can reach the page as HTML.
    let safe = latex.replace('<', r"\lt ").replace('>', r"\gt ");
    let storage = Storage::new();
    let config = RenderConfig {
        display_mode,
        ..Default::default()
    };
    let mut out = String::new();
    match push_mathml(&mut out, Latex::new(&safe, &storage), config) {
        Ok(()) if !out.contains("merror") => out,
        _ => format!("<code>{}</code>", escape(latex)),
    }
}

fn quiz_tags_only(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        out += &escape(&rest[..at]);
        rest = &rest[at..];
        if let Some(end) = rest.starts_with("<!--").then(|| rest.find("-->")).flatten() {
            rest = &rest[end + 3..];
        } else if let Some(tag) = ["<details>", "</details>", "<summary>", "</summary>"]
            .iter()
            .find(|t| rest.starts_with(**t))
        {
            out += tag;
            rest = &rest[tag.len()..];
        } else {
            out += "&lt;";
            rest = &rest[1..];
        }
    }
    out + &escape(rest)
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
