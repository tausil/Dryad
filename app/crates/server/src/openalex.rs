//! Asks OpenAlex which papers are close to one in the library. Only the paper's public
//! identifiers are sent, and only when the reader presses the button.

use dryad_core::related::{Work, arxiv_id};
use serde::{Deserialize, de::DeserializeOwned};
use std::time::Duration;

const WORKS: &str = "https://api.openalex.org/works";
const FIELDS: &str = "id,doi,title,publication_year,cited_by_count,referenced_works";

#[derive(Deserialize)]
struct Results {
    results: Vec<Work>,
}

/// The paper itself, and the papers that cite it or share its sources.
pub fn near(url: &str) -> Result<(Work, Vec<Work>), String> {
    let id = arxiv_id(url).ok_or("This paper has no arXiv link to search with.")?;
    let doi = format!("{WORKS}/doi:10.48550/arxiv.{id}");
    let paper: Work = get(&doi, &[("select", FIELDS)])?;
    let short = |id: &String| id.rsplit('/').next().unwrap_or_default().to_string();
    let recent = "from_publication_date:2022-01-01";
    // OpenAlex accepts at most 100 values in one filter.
    let sources: Vec<String> = paper.referenced_works.iter().take(100).map(short).collect();
    let mut asks = vec![(format!("cites:{}", short(&paper.id)), "cited_by_count:desc")];
    if !sources.is_empty() {
        let any = format!("cites:{},{recent}", sources.join("|"));
        asks.push((any.clone(), "cited_by_count:desc"));
        asks.push((any, "publication_date:desc"));
    }
    let mut all = vec![];
    for (filter, sort) in asks {
        let query = [
            ("filter", filter.as_str()),
            ("sort", sort),
            ("select", FIELDS),
            ("per_page", "200"),
        ];
        all.extend(get::<Results>(WORKS, &query)?.results);
    }
    Ok((paper, all))
}

fn get<T: DeserializeOwned>(url: &str, query: &[(&str, &str)]) -> Result<T, String> {
    let request = ureq::get(url)
        .config()
        .timeout_global(Some(Duration::from_secs(25)))
        .build();
    let sent = request.query_pairs(query.iter().copied()).call();
    let mut answer = sent.map_err(|e| match e {
        ureq::Error::StatusCode(404) => "OpenAlex does not list this paper yet.",
        ureq::Error::StatusCode(429) => {
            "OpenAlex's free daily limit is used up. Try again tomorrow."
        }
        _ => "OpenAlex could not be reached. Check the internet connection, then try again.",
    })?;
    let body = answer.body_mut().with_config().limit(40_000_000);
    body.read_json()
        .map_err(|_| "OpenAlex sent an answer Dryad could not read.".into())
}
