//! Ranks papers from OpenAlex by how closely their sources match a paper in the library.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// The parts of an OpenAlex record used here.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Work {
    pub id: String,
    pub doi: Option<String>,
    pub title: Option<String>,
    pub publication_year: Option<u32>,
    #[serde(default)]
    pub cited_by_count: u32,
    #[serde(default)]
    pub referenced_works: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Found {
    pub id: String,
    pub title: String,
    pub url: String,
    pub why: String,
}

const KEEP: usize = 8;

/// The closest papers first. `known` holds the titles and links already in the library.
pub fn rank(paper: &Work, others: Vec<Work>, known: &[String]) -> Vec<Found> {
    let sources: HashSet<&String> = paper.referenced_works.iter().collect();
    let mut seen: HashSet<String> = known.iter().map(|t| plain(t)).collect();
    seen.insert(plain(paper.title.as_deref().unwrap_or("")));
    let mut scored: Vec<(f64, Found)> = vec![];
    for w in others {
        let title = w.title.clone().unwrap_or_default();
        if title.is_empty() || w.id == paper.id {
            continue;
        }
        let shared = w.referenced_works.iter().filter(|r| sources.contains(r));
        let shared = shared.count();
        let cites = w.referenced_works.contains(&paper.id);
        if shared < 2 && !cites {
            continue;
        }
        // Dividing by the length of its own list stops long surveys from always winning.
        let close = shared as f64 / (w.referenced_works.len().max(1) as f64).sqrt();
        let score = close + if cites { 0.5 } else { 0.0 };
        // Two shared sources can be chance, so those papers only fill the places left over.
        let score = if cites || shared > 2 {
            score + 100.0
        } else {
            score
        };
        scored.push((score, found(w, title, shared, sources.len(), cites)));
    }
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    // Sorted first, so the best of several records for one paper is the one that stays.
    let ranked = scored.into_iter().map(|(_, f)| f);
    let fresh = ranked.filter(|f| {
        let title = seen.insert(plain(&f.title));
        seen.insert(plain(&f.url)) && title
    });
    fresh.take(KEEP).collect()
}

fn found(w: Work, title: String, shared: usize, of: usize, cites: bool) -> Found {
    let mut why = match (cites, shared) {
        (true, 0) => "Cites this paper.".to_string(),
        (true, n) => format!("Cites this paper and shares {n} of its {of} sources."),
        (false, n) => format!("Shares {n} of its {of} sources."),
    };
    if let Some(year) = w.publication_year {
        let cited = match w.cited_by_count {
            0 => "not cited yet".to_string(),
            1 => "cited once".to_string(),
            n => format!("cited {n} times"),
        };
        why += &format!(" Published {year}, {cited}.");
    }
    let doi = w.doi.filter(|d| d.starts_with("https://doi.org/"));
    let url = doi.unwrap_or_else(|| w.id.clone());
    let arxiv = url.to_lowercase();
    let arxiv = arxiv.strip_prefix("https://doi.org/10.48550/arxiv.");
    Found {
        url: arxiv.map_or(url.clone(), |a| format!("https://arxiv.org/abs/{a}")),
        id: w.id,
        title: title.split_whitespace().collect::<Vec<_>>().join(" "),
        why,
    }
}

fn plain(title: &str) -> String {
    let letters = title.chars().filter(|c| c.is_alphanumeric());
    letters.flat_map(char::to_lowercase).collect()
}

/// The identifier in an arXiv link, such as `2306.08869`.
pub fn arxiv_id(url: &str) -> Option<&str> {
    let id = url.strip_prefix("https://arxiv.org/abs/")?;
    let ok = id.contains('.') && id.chars().all(|c| c.is_ascii_digit() || c == '.');
    ok.then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn work(id: &str, title: &str, refs: &[&str]) -> Work {
        Work {
            id: id.into(),
            title: Some(title.into()),
            publication_year: Some(2026),
            referenced_works: refs.iter().map(|r| r.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn close_papers_beat_long_surveys_and_known_ones_are_left_out() {
        let me = work("P", "Mine", &["a", "b", "c"]);
        let mut survey: Vec<String> = (0..400).map(|i| i.to_string()).collect();
        survey.extend(["a", "b", "c"].map(String::from));
        let survey: Vec<&str> = survey.iter().map(String::as_str).collect();
        let all = vec![
            work("S", "Survey", &survey),
            work("C", "Close", &["a", "b", "c", "z"]),
            work("K", "Already Here", &["a", "b", "c"]),
            work("X", "Citing", &["P"]),
            work("W", "Weak", &["a"]),
            work("P2", "MINE", &["a", "b"]),
        ];
        let found = rank(&me, all, &["Already here!".into()]);
        let ids: Vec<_> = found.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["C", "X", "S"]);
        assert_eq!(
            found[0].why,
            "Shares 3 of its 3 sources. Published 2026, not cited yet."
        );
    }

    #[test]
    fn two_shared_sources_only_fill_the_gaps() {
        let me = work("P", "Mine", &["a", "b", "c"]);
        let long = ["a", "b", "c", "1", "2", "3", "4", "5", "6", "7"];
        let all = vec![
            work("Two", "Shares two", &["a", "b"]),
            work("Three", "Shares three", &long),
        ];
        let ids: Vec<_> = rank(&me, all, &[]).into_iter().map(|f| f.id).collect();
        assert_eq!(ids, ["Three", "Two"]);
    }

    #[test]
    fn a_weak_record_does_not_hide_a_better_one() {
        let me = work("P", "Mine", &["a", "b", "c"]);
        let all = vec![
            work("Weak", "Same", &["a"]),
            work("Worse", "Same", &["a", "b"]),
            work("Good", "Same", &["a", "b", "c"]),
        ];
        let ids: Vec<_> = rank(&me, all, &[]).into_iter().map(|f| f.id).collect();
        assert_eq!(ids, ["Good"]);
    }

    #[test]
    fn a_library_paper_with_another_title_is_left_out() {
        let me = work("P", "Mine", &["a", "b"]);
        let mut w = work("W", "Its Longer Title", &["a", "b"]);
        w.doi = Some("https://doi.org/10.48550/arXiv.2301.00001".into());
        let known = ["Its Title", "https://arxiv.org/abs/2301.00001"].map(String::from);
        assert_eq!(rank(&me, vec![w], &known), []);
    }

    #[test]
    fn links_to_arxiv_when_it_can() {
        let mut w = work("https://openalex.org/W1", "T", &["a", "b"]);
        w.doi = Some("https://doi.org/10.48550/arXiv.2301.00001".into());
        let me = work("P", "Mine", &["a", "b"]);
        assert_eq!(
            rank(&me, vec![w], &[])[0].url,
            "https://arxiv.org/abs/2301.00001"
        );
    }

    #[test]
    fn only_real_arxiv_links_are_looked_up() {
        assert_eq!(
            arxiv_id("https://arxiv.org/abs/2306.08869"),
            Some("2306.08869")
        );
        for bad in [
            "https://arxiv.org/abs/../x",
            "https://example.com/2306.1",
            "https://arxiv.org/abs/1?a=b.c",
        ] {
            assert_eq!(arxiv_id(bad), None, "{bad}");
        }
    }
}
