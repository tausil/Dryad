//! Runs against the real notes in this repo, so a format change that breaks the app fails here.
use dryad_core::{
    graph::{self, Files, Kind},
    layout::Layout,
    render,
};
use std::{fs, path::Path};

fn repo() -> Files {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    [
        "README.md",
        "ideas.md",
        "papers/agent-undo.md",
        "papers/security-api-misuse.md",
    ]
    .iter()
    .map(|p| (p.to_string(), fs::read_to_string(root.join(p)).unwrap()))
    .collect()
}
fn files(list: &[(&str, &str)]) -> Files {
    list.iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

#[test]
fn shows_every_paper_and_idea() {
    let g = graph::build(&repo());
    let count = |k| g.nodes.iter().filter(|n| n.kind == k).count();
    assert_eq!(
        (count(Kind::Paper), count(Kind::Unread), count(Kind::Idea)),
        (2, 3, 6)
    );
    let undo = g
        .nodes
        .iter()
        .find(|n| n.id == "papers/agent-undo")
        .unwrap();
    assert_eq!(
        (undo.topic.as_str(), undo.url.as_str()),
        ("Agents", "https://arxiv.org/abs/2612.48887")
    );
}

#[test]
fn every_edge_joins_real_nodes_and_says_why() {
    let g = graph::build(&repo());
    assert_eq!(g.edges.len(), 7, "{:#?}", g.edges);
    for e in &g.edges {
        assert!(
            g.nodes.iter().any(|n| n.id == e.from) && g.nodes.iter().any(|n| n.id == e.to),
            "{e:?}"
        );
        assert!(e.why.len() > 10 && !e.why.starts_with('('), "{e:?}");
    }
}

#[test]
fn idea_links_to_an_unread_paper_by_its_web_address() {
    let g = graph::build(&files(&[
        (
            "README.md",
            "## Security\n\n- [APIs](https://arxiv.org/abs/2306.08869)\n  Someone (2023)\n\n## Using this repo\n\n- **Credit:** x\n",
        ),
        (
            "ideas.md",
            "## 2. Undoing\n\n- [APIs](https://arxiv.org/abs/2306.08869) (Part). Calls it under-explored.\n- [Other](https://arxiv.org/abs/1) (Abstract). Not in the library.\n",
        ),
    ]));
    assert_eq!(g.nodes.len(), 2);
    assert_eq!(g.edges.len(), 1);
    assert_eq!(g.edges[0].why, "Calls it under-explored.");
}

#[test]
fn concept_files_join_the_papers_they_link() {
    let g = graph::build(&files(&[
        (
            "README.md",
            "## A\n\n- [P](https://x.org/1)\n  **[Study note](papers/p.md)**\n",
        ),
        ("papers/p.md", "# P\n"),
        (
            "concepts/c.md",
            "# Agreement\n\nUsed in [P](../papers/p.md) to decide when to commit.\n",
        ),
    ]));
    assert!(
        g.nodes
            .iter()
            .any(|n| n.id == "concepts/c" && n.kind == Kind::Concept && n.title == "Agreement")
    );
    assert_eq!(
        (g.edges[0].from.as_str(), g.edges[0].to.as_str()),
        ("concepts/c", "papers/p")
    );
}

#[test]
fn page_returns_one_idea_or_a_whole_note() {
    let f = repo();
    let idea = graph::page(&f, "ideas/3").unwrap();
    assert!(idea.contains("When the Warning Is Old") && !idea.contains("The Missing Explanation"));
    assert!(
        graph::page(&f, "papers/agent-undo")
            .unwrap()
            .contains("## Quiz")
    );
    assert!(graph::page(&f, "papers/../AGENTS").is_none());
    assert!(graph::page(&f, "ideas/99").is_none());
}

#[test]
fn note_renders_figures_equations_tables_and_quiz() {
    let f = repo();
    let h = render::html(&f["papers/agent-undo.md"], "papers", &f);
    assert_eq!(h.matches("<img").count(), 4);
    assert!(h.contains("src=\"/files/papers/figures/agent-undo/loop.png\""));
    assert_eq!(
        h.matches("display=\"block\"").count(),
        6,
        "one per display equation"
    );
    assert!(
        !h.contains("$") && !h.contains("merror"),
        "every equation must convert"
    );
    assert_eq!(h.matches("<details>").count(), 6);
    assert!(h.contains("<table>") && h.contains("href=\"#ideas\""));
    assert!(
        !h.contains("Only the owner writes here"),
        "comments stay hidden"
    );
}

#[test]
fn unsafe_html_and_links_do_not_survive() {
    let h = render::html(
        "<script>alert(1)</script>\n\n<img src=x onerror=alert(1)>\n\n$\\text{<script>x</script>}$ a <b onclick=x>b</b> [c](javascript:alert(1)) ![d](https://t.co/x.png) [e](../../secret.md)",
        "papers",
        &Files::new(),
    );
    for bad in [
        "<script",
        "<img src=x",
        "<b onclick",
        "href=\"javascript",
        "t.co",
        "secret",
    ] {
        assert!(!h.contains(bad), "{bad} in {h}");
    }
}

#[test]
fn layout_settles_without_overlaps() {
    let mut l = Layout::new(10, vec![(0, 1), (1, 2), (0, 3)]);
    let mut frames = 0;
    while l.step(None) {
        frames += 1;
        assert!(frames < 2000, "never settles");
    }
    for i in 0..10 {
        for j in 0..i {
            let (a, b) = (l.pos[i], l.pos[j]);
            assert!(
                a.0.is_finite() && (a.0 - b.0).hypot(a.1 - b.1) > 40.0,
                "{i} and {j} overlap"
            );
        }
    }
    l.reheat();
    let before = l.pos[4];
    l.step(Some(4));
    assert_eq!(before, l.pos[4], "a held node must not move");
}

#[test]
fn no_node_sits_on_a_line_it_does_not_belong_to() {
    let g = graph::build(&repo());
    let at = |id: &str| g.nodes.iter().position(|n| n.id == id).unwrap();
    let edges: Vec<_> = g.edges.iter().map(|e| (at(&e.from), at(&e.to))).collect();
    let mut l = Layout::new(g.nodes.len(), edges.clone());
    while l.step(None) {}
    for (a, b) in edges {
        for i in (0..g.nodes.len()).filter(|i| *i != a && *i != b) {
            let (a, b, p) = (l.pos[a], l.pos[b], l.pos[i]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            let gap = (a.0 + t * dx - p.0).hypot(a.1 + t * dy - p.1);
            assert!(
                gap > 30.0,
                "{} is {gap:.0} from a line it is not part of",
                g.nodes[i].title
            );
        }
    }
}

#[test]
fn links_work_or_become_plain_text() {
    let h = render::html(
        "[readme](../README.md) [ideas](../ideas.md) [gone](missing.md)",
        "papers",
        &repo(),
    );
    assert!(
        !h.contains("#README") && h.contains("readme") && h.contains("href=\"#ideas\""),
        "{h}"
    );
    assert!(h.contains("gone") && !h.contains("#papers/missing"), "{h}");
    let g = graph::build(&files(&[(
        "README.md",
        "## A\n\n- [P](https://x.org/a_(b)) and more\n",
    )]));
    assert_eq!(g.nodes[0].url, "https://x.org/a_(b)");
    let g = graph::build(&files(&[
        (
            "README.md",
            "## A\n\n- [B](https://x.org/b)\n  **[Study note](papers/b.md)**\n",
        ),
        ("papers/b.md", "# B\n"),
        (
            "concepts/c.md",
            "# C\n\n[A](https://x.org/a_(b) and [B](../papers/b.md)\n",
        ),
    ]));
    assert_eq!(g.edges.len(), 1, "a broken link must not hide the next one");
}

#[test]
fn security_note_renders_completely() {
    let f = repo();
    let h = render::html(&f["papers/security-api-misuse.md"], "papers", &f);
    let count = |s: &str| h.matches(s).count();
    assert_eq!(
        (
            count("<img"),
            count("display=\"block\""),
            count("<details>")
        ),
        (4, 6, 7)
    );
    assert!(!h.contains("$") && !h.contains("merror"));
    assert!(h.contains("href=\"#papers/agent-undo\""));
}
