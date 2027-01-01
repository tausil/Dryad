use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Paper,
    Unread,
    Concept,
    Idea,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub title: String,
    pub kind: Kind,
    pub topic: String,
    pub url: String,
}

/// A connection and the reason for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub why: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

/// Repo-relative path (with `/`) to file text.
pub type Files = BTreeMap<String, String>;

pub fn build(files: &Files) -> Graph {
    let mut g = Graph::default();
    if let Some(readme) = files.get("README.md") {
        papers(readme, &mut g.nodes);
    }
    for (path, text) in files {
        let Some(id) = path.strip_suffix(".md") else {
            continue;
        };
        let kind = match id.split_once('/') {
            Some(("papers", _)) => Kind::Paper,
            Some(("concepts", _)) => Kind::Concept,
            _ => continue,
        };
        if !g.nodes.iter().any(|n| n.id == id) {
            g.nodes.push(node(id, heading(text), kind, "", ""));
        }
    }
    let ideas = files.get("ideas.md").map_or(vec![], |t| sections(t));
    for (number, title, _) in &ideas {
        g.nodes
            .push(node(&format!("ideas/{number}"), title, Kind::Idea, "", ""));
    }
    for (number, _, text) in &ideas {
        connect(&mut g, &format!("ideas/{number}"), "", text);
    }
    for (path, text) in files.range("concepts/".to_string().."concepts0".to_string()) {
        connect(&mut g, path.trim_end_matches(".md"), "concepts", text);
    }
    g
}

/// The Markdown behind a node, or `None` if it has no page here.
pub fn page(files: &Files, id: &str) -> Option<String> {
    if id == "ideas" {
        return files.get("ideas.md").cloned();
    }
    if let Some(number) = id.strip_prefix("ideas/") {
        let all = sections(files.get("ideas.md")?);
        return all
            .into_iter()
            .find(|s| s.0 == number)
            .map(|(_, title, text)| format!("# {title}\n{text}"));
    }
    (id.starts_with("papers/") || id.starts_with("concepts/"))
        .then(|| files.get(&format!("{id}.md")).cloned())?
}

/// Ids the reader can open.
pub fn is_page(id: &str) -> bool {
    id == "ideas"
        || ["ideas/", "papers/", "concepts/"]
            .iter()
            .any(|d| id.starts_with(d))
}

/// Resolve a relative link from `dir` to a repo path. `None` if it leaves the repo.
pub fn resolve(dir: &str, link: &str) -> Option<String> {
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for p in link.split('#').next()?.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ if p.contains(['\\', ':']) => return None,
            _ => parts.push(p),
        }
    }
    Some(parts.join("/"))
}

fn node(id: &str, title: &str, kind: Kind, topic: &str, url: &str) -> Node {
    Node {
        id: id.into(),
        title: title.into(),
        kind,
        topic: topic.into(),
        url: url.into(),
    }
}

fn heading(text: &str) -> &str {
    text.lines()
        .find_map(|l| l.strip_prefix("# "))
        .unwrap_or("Untitled")
}

/// README entries look like `- [Title](url)` under a `## Topic`, with details on indented lines.
fn papers(readme: &str, nodes: &mut Vec<Node>) {
    let mut topic = "";
    let mut open = false;
    for line in readme.lines() {
        if let Some(t) = line.strip_prefix("## ") {
            topic = t;
            open = false;
        } else if line.starts_with("- [") {
            let link = &links(line)[..];
            open = !link.is_empty();
            if let Some(l) = link.first() {
                nodes.push(node(l.url, l.text, Kind::Unread, topic, l.url));
            }
        } else if open && line.starts_with("  ") {
            let note = links(line).iter().find_map(|l| {
                l.url
                    .strip_suffix(".md")
                    .filter(|u| u.starts_with("papers/"))
            });
            if let (Some(id), Some(n)) = (note, nodes.last_mut()) {
                n.id = id.into();
                n.kind = Kind::Paper;
            }
        } else {
            open = false;
        }
    }
}

/// `## 3. Title` sections of ideas.md, as (number, title, body).
fn sections(text: &str) -> Vec<(&str, &str, &str)> {
    let mut out = vec![];
    for part in text
        .split("\n## ")
        .skip(usize::from(!text.starts_with("## ")))
    {
        let part = part.trim_start_matches("## ");
        let (head, body) = part.split_once('\n').unwrap_or((part, ""));
        if let Some((number, title)) = head.split_once(". ")
            && number.chars().all(|c| c.is_ascii_digit())
        {
            out.push((number, title, body));
        }
    }
    out
}

fn connect(g: &mut Graph, from: &str, dir: &str, text: &str) {
    for line in text.lines() {
        for link in links(line) {
            let target = g.nodes.iter().find(|n| {
                n.url == link.url
                    || resolve(dir, link.url).is_some_and(|p| p.strip_suffix(".md") == Some(&n.id))
            });
            let Some(to) = target.map(|n| n.id.clone()).filter(|t| t != from) else {
                continue;
            };
            if !g.edges.iter().any(|e| e.from == from && e.to == to) {
                g.edges.push(Edge {
                    from: from.into(),
                    to,
                    why: reason(line, &link),
                });
            }
        }
    }
}

/// `[Paper](link) (Read). Because...` gives the part after the evidence label; otherwise the whole line.
fn reason(line: &str, link: &Link) -> String {
    let after = line[link.end..].trim_start();
    if let Some((_, why)) = after.strip_prefix('(').and_then(|a| a.split_once("). ")) {
        return why.trim().into();
    }
    let mut plain = String::new();
    let mut at = 0;
    for l in links(line) {
        plain += &line[at..l.start];
        plain += l.text;
        at = l.end;
    }
    plain += &line[at..];
    plain
        .replace("**", "")
        .trim_start_matches("- ")
        .trim()
        .into()
}

struct Link<'a> {
    text: &'a str,
    url: &'a str,
    start: usize,
    end: usize,
}

fn links(line: &str) -> Vec<Link<'_>> {
    let mut out: Vec<Link> = vec![];
    let mut at = 0;
    while let Some(mid) = line[at..].find("](").map(|i| i + at) {
        let Some(close) = closing(&line[mid..]).map(|i| i + mid) else {
            break;
        };
        if let Some(start) = line[at..mid].rfind('[').map(|i| i + at) {
            out.push(Link {
                text: &line[start + 1..mid],
                url: &line[mid + 2..close],
                start,
                end: close + 1,
            });
        }
        at = close + 1;
    }
    out
}

/// Position of the `)` that ends a link, allowing balanced pairs inside the address.
fn closing(text: &str) -> Option<usize> {
    let mut depth = 0;
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 1 => return Some(i),
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}
