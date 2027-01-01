//! Opens one node: a study note as its real PDF pages or as text, anything else as text.

use crate::{
    icons::{self, icon},
    kind_name, open,
    pages::{Sheets, Tools, Viewer},
};
use dryad_core::graph::{Graph, Kind};
use gloo_net::http::Request;
use leptos::{html::Aside, prelude::*, task::spawn_local};

#[component]
pub fn Reader(graph: RwSignal<Graph>, chosen: RwSignal<String>) -> impl IntoView {
    let html = RwSignal::new(String::new());
    let viewer = Viewer::new();
    let as_text = RwSignal::new(false);
    let pane = NodeRef::<Aside>::new();
    let node = move || graph.with(|g| g.nodes.iter().find(|n| n.id == chosen.get()).cloned());
    let is_note = move || chosen.with(|id| id.starts_with("papers/"));
    let has_pdf = move || viewer.pages.with(|p| !p.is_empty());
    // A note that is still being fetched shows neither view, so the text does not flash first.
    let waiting = RwSignal::new(false);
    let show_pdf = Memo::new(move |_| has_pdf() && !as_text.get());

    Effect::new(move || {
        let id = chosen.get();
        html.set(String::new());
        viewer.clear();
        if let Some(p) = pane.get() {
            let _ = p.focus();
        }
        waiting.set(id.starts_with("papers/"));
        if id.is_empty() || id.contains("://") {
            return;
        }
        let for_pdf = id.clone();
        spawn_local(async move {
            let text = match Request::get(&format!("/api/page/{id}")).send().await {
                Ok(r) if r.ok() => r.text().await.unwrap_or_default(),
                _ => "<p>This page could not be loaded. Check that the Dryad server is still running.</p>".into(),
            };
            // Ignore a slow answer if another node was opened meanwhile.
            if chosen.get_untracked() == id {
                html.set(text);
            }
        });
        if for_pdf.starts_with("papers/") {
            spawn_local(async move {
                let pages = match Request::get(&format!("/api/pdf/{for_pdf}")).send().await {
                    Ok(r) if r.ok() => r.json().await.unwrap_or_default(),
                    _ => vec![],
                };
                if chosen.get_untracked() == for_pdf {
                    viewer.pages.set(pages);
                    waiting.set(false);
                }
            });
        }
    });

    let linked = move || links(&graph.get(), &chosen.get());
    let unread = move || {
        node().filter(|n| n.kind == Kind::Unread).map(|n| {
            view! {
                <article>
                    <h1>{n.title}</h1>
                    <p>"There is no study note for this paper yet."</p>
                    <p><a href=n.url target="_blank" rel="noopener noreferrer">"Read the paper"</a></p>
                </article>
            }
        })
    };
    let about = move || {
        node().map(|n| {
            if n.topic.is_empty() {
                kind_name(n.kind).to_string()
            } else {
                format!("{}, {}", kind_name(n.kind), n.topic)
            }
        })
    };
    let file = move || format!("/pdf/{}", chosen.get());
    view! {
        <aside class="reader" tabindex="-1" node_ref=pane aria-label="Reader">
            <div class="bar" role="group" aria-label="Reader controls">
                <Show when=move || show_pdf.get()>
                    <button class="tool" aria-label="Side panel" title="Side panel" aria-pressed=move || viewer.side.get().to_string() on:click=move |_| viewer.toggle_side()>{icon(icons::SIDEBAR)}</button>
                </Show>
                <span class="name">{move || if is_note() { node().map(|n| n.title) } else { about() }}</span>
                <Show when=move || show_pdf.get()><Tools viewer /></Show>
                <span class="end">
                    <Show when=has_pdf>
                        <span class="switch">
                            <button aria-pressed=move || (!as_text.get()).to_string() on:click=move |_| as_text.set(false)>"Pages"</button>
                            <button aria-pressed=move || as_text.get().to_string() on:click=move |_| as_text.set(true)>"Text"</button>
                        </span>
                        <a class="tool" href=file target="_blank" aria-label="Open the PDF in a new tab to print it" title="Open the PDF in a new tab to print it">{icon(icons::PRINT)}</a>
                        <a class="tool" href=file download aria-label="Download the PDF" title="Download the PDF">{icon(icons::SAVE)}</a>
                    </Show>
                    <button class="tool" aria-label="Close" title="Close" on:click=move |_| open("")>{icon(icons::CLOSE)}</button>
                </span>
            </div>
            <Show when=move || waiting.get()><p class="wait" role="status">"Opening the pages"</p></Show>
            <Show when=move || show_pdf.get()><Sheets viewer chosen linked /></Show>
            <Show when=move || !waiting.get() && !show_pdf.get()>
                <div class="text">
                    {linked}
                    {unread}
                    <Show when=move || !html.get().is_empty()><article inner_html=html></article></Show>
                </div>
            </Show>
        </aside>
    }
}

/// Every node joined to this one, and why.
fn links(g: &Graph, id: &str) -> Option<AnyView> {
    let title = |id: &str| {
        let found = g.nodes.iter().find(|n| n.id == id);
        found.map(|n| n.title.clone()).unwrap_or_default()
    };
    let items: Vec<_> = g
        .edges
        .iter()
        .filter(|e| e.from == id || e.to == id)
        .map(|e| {
            let other = if e.from == id { &e.to } else { &e.from };
            view! { <li><a href=format!("#{other}")>{title(other)}</a><span>{e.why.clone()}</span></li> }
        })
        .collect();
    (!items.is_empty()).then(|| {
        view! { <nav class="links" aria-label="Connections"><h2>"Connected to"</h2><ul>{items}</ul></nav> }.into_any()
    })
}
