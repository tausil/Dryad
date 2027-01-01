//! Opens one node: a study note as its real PDF pages or as text, anything else as text.

use crate::{
    icons::{self, icon},
    kind_name,
    marks::{Desk, Panel, Picker},
    open,
    pages::{Sheets, Tools, Viewer},
};
use dryad_core::{
    graph::{Edge, Graph, Kind, Node},
    related::Found,
};
use gloo_net::http::Request;
use leptos::{html::Aside, prelude::*, task::spawn_local};

/// Where a search for connected papers stands.
#[derive(Clone, PartialEq)]
enum Hunt {
    Ready,
    Busy,
    Done(String),
}

#[component]
pub fn Reader(
    graph: RwSignal<Graph>,
    chosen: RwSignal<String>,
    stuck: RwSignal<Vec<String>>,
) -> impl IntoView {
    let html = RwSignal::new(String::new());
    let viewer = Viewer::new();
    let as_text = RwSignal::new(false);
    let pane = NodeRef::<Aside>::new();
    let node = move || graph.with(|g| g.nodes.iter().find(|n| n.id == chosen.get()).cloned());
    let is_note = move || chosen.with(|id| id.starts_with("papers/"));
    let has_pdf = move || viewer.pages.with(|p| !p.is_empty());
    // A note that is still being fetched shows neither view, so the text does not flash first.
    let waiting = RwSignal::new(false);
    let hunt = RwSignal::new(Hunt::Ready);
    let show_pdf = Memo::new(move |_| has_pdf() && !as_text.get());
    let desk = Desk::new(stuck);
    desk.follow(move || {
        html.track();
        viewer.pages.track();
        show_pdf.track();
        waiting.track();
    });

    // The notes take their width from the pages.
    Effect::new(move || {
        desk.open.track();
        desk.ready.track();
        request_animation_frame(move || viewer.refit());
    });

    Effect::new(move || {
        let id = chosen.get();
        html.set(String::new());
        viewer.clear();
        hunt.set(Hunt::Ready);
        desk.load(&id);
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
                Ok(r) if r.status() == 404 => {
                    // `missing` explains entries the library does not know.
                    let known = graph.with_untracked(|g| g.nodes.iter().any(|n| n.id == id));
                    let changed = "<p>This page is no longer there. Reload to update the library.</p>";
                    if known { changed.into() } else { String::new() }
                }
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

    let linked = move || {
        let kind = node().map(|n| n.kind);
        let can_search = matches!(kind, Some(Kind::Paper | Kind::Unread));
        let search = can_search.then(|| finder(graph, chosen, hunt));
        links(&graph.get(), &chosen.get(), search)
    };
    let unread = move || {
        let outside = |n: &Node| matches!(n.kind, Kind::Unread | Kind::Found);
        node().filter(outside).map(|n| {
            let status = if n.kind == Kind::Unread {
                "There is no study note for this paper yet."
            } else {
                "This is a suggestion from OpenAlex. Nobody has checked it. To keep it, copy its entry and paste it under a topic in README.md."
            };
            let entry = format!("- [{}]({})", n.title, n.url);
            let keep = (n.kind == Kind::Found).then(|| view! { <Copy entry /> });
            view! {
                <article>
                    <h1>{n.title}</h1>
                    <p>{status}</p>
                    <p><a href=n.url target="_blank" rel="noopener noreferrer">"Read the paper"</a></p>
                    {keep}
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
    // An old link, or a suggestion from before the page was reloaded.
    let missing = move || {
        let gone = graph.with(|g| !g.nodes.is_empty()) && node().is_none();
        gone.then(|| view! {
            <article><h1>"Nothing is stored under this link"</h1><p>"The entry was renamed or removed, or it was a suggestion that was not kept. Close this to see the library."</p></article>
        })
    };
    let file = move || format!("/pdf/{}", chosen.get());
    view! {
        <aside class="reader" tabindex="-1" node_ref=pane aria-label="Reader" on:keydown=move |e| desk.key(&e)>
            <div class="bar" role="group" aria-label="Reader controls">
                <Show when=move || show_pdf.get()>
                    <button class="tool" aria-label="Side panel" title="Side panel" aria-pressed=move || viewer.side.get().to_string() on:click=move |_| viewer.toggle_side()>{icon(icons::SIDEBAR)}</button>
                </Show>
                <span class="name">{move || if is_note() { node().map(|n| n.title) } else { about() }}</span>
                <Show when=move || show_pdf.get()><Tools viewer /></Show>
                <span class="end">
                    <Show when=move || desk.ready.get()>
                        <button class="tool notes" aria-label=move || format!("My notes {}", desk.marks.with(Vec::len)) aria-pressed=move || desk.open.get().to_string() title="My notes" on:click=move |_| desk.open.update(|o| *o = !*o)>
                            {icon(icons::PEN)}<span><b>"My notes "</b>{move || desk.marks.with(Vec::len)}</span>
                        </button>
                    </Show>
                    <Show when=has_pdf>
                        <span class="switch">
                            <button aria-pressed=move || (!as_text.get()).to_string() on:click=move |_| as_text.set(false)>"Pages"</button>
                            <button aria-pressed=move || as_text.get().to_string() on:click=move |_| as_text.set(true)>"Text"</button>
                        </span>
                        <a class="tool" href=file target="_blank" aria-label="Open the PDF in a new tab to print it" title="Open the PDF in a new tab to print it">{icon(icons::PRINT)}</a>
                        <a class="tool" href=file download aria-label="Download the PDF" title="Download the PDF">{icon(icons::SAVE)}</a>
                    </Show>
                    <button class="tool" aria-label="Close" title="Close" on:click=move |_| open("map")>{icon(icons::CLOSE)}</button>
                </span>
            </div>
            {move || desk.trouble().map(|why| view! { <p class="status failed" role="alert">{why}</p> })}
            <div class="desk">
            <div class="paper" on:pointerup=move |e| desk.released(&e) on:keyup=move |_| desk.selected() on:wheel=move |_| desk.pick.set(None)>
            <Show when=move || waiting.get()><p class="wait" role="status">"Opening the pages"</p></Show>
            <Show when=move || show_pdf.get()><Sheets viewer chosen linked /></Show>
            <Show when=move || !waiting.get() && !show_pdf.get()>
                <div class="text">
                    {linked}
                    {unread}
                    {missing}
                    <Show when=move || !html.get().is_empty()><article inner_html=html></article></Show>
                </div>
            </Show>
            </div>
            <Show when=move || desk.ready.get() && desk.open.get()><Panel desk /></Show>
            </div>
            <Picker desk />
        </aside>
    }
}

/// Every node joined to this one and why, with a way to search for more.
fn links(g: &Graph, id: &str, search: Option<AnyView>) -> Option<AnyView> {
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
            view! { <li><a class="row" href=format!("#{other}")><span>{title(other)}</span>{icon(icons::NEXT)}</a><p>{e.why.clone()}</p></li> }
        })
        .collect();
    if items.is_empty() && search.is_none() {
        return None;
    }
    let heading = (!items.is_empty()).then(|| view! { <h2>"Connected to"</h2> });
    Some(view! { <nav class="links" aria-label="Connections">{heading}<ul>{items}</ul>{search}</nav> }.into_any())
}

/// The button that asks OpenAlex for connected papers and adds them to the map.
fn finder(graph: RwSignal<Graph>, chosen: RwSignal<String>, hunt: RwSignal<Hunt>) -> AnyView {
    let search = move |_| {
        if hunt.get_untracked() == Hunt::Busy {
            return;
        }
        hunt.set(Hunt::Busy);
        let id = chosen.get_untracked();
        spawn_local(async move {
            let said = match Request::get(&format!("/api/related/{id}")).send().await {
                Ok(r) if r.ok() => {
                    let found: Vec<Found> = r.json().await.unwrap_or_default();
                    let none = found.is_empty();
                    let count = graph.try_update(|g| add(g, &id, found)).unwrap_or(0);
                    match count {
                        0 if none => "No close papers found.".to_string(),
                        0 => "These suggestions are already on the map.".to_string(),
                        1 => "Added 1 suggestion to the map.".to_string(),
                        n => format!("Added {n} suggestions to the map."),
                    }
                }
                Ok(r) => r.text().await.unwrap_or_default(),
                Err(_) => "The Dryad server did not answer. Check that it is still running.".into(),
            };
            if chosen.get_untracked() == id {
                hunt.set(Hunt::Done(said));
            }
        });
    };
    view! {
        <div class="find">
            <button aria-disabled=move || (hunt.get() == Hunt::Busy).to_string() on:click=search>"Find connected papers"</button>
            <p role="status">{move || match hunt.get() {
                Hunt::Ready => "Sends only this paper's public identifiers to OpenAlex.".to_string(),
                Hunt::Busy => "Searching OpenAlex".to_string(),
                Hunt::Done(said) => said,
            }}</p>
        </div>
    }
    .into_any()
}

/// Put suggestions on the map beside their paper. They last until the page is reloaded.
/// Returns how many were new.
fn add(g: &mut Graph, id: &str, found: Vec<Found>) -> usize {
    let before = g.edges.len();
    let topic = g.nodes.iter().find(|n| n.id == id);
    let topic = topic.map(|n| n.topic.clone()).unwrap_or_default();
    for f in found {
        if g.edges.iter().any(|e| e.from == f.id && e.to == id) {
            continue;
        }
        g.edges.push(Edge {
            from: f.id.clone(),
            to: id.into(),
            why: f.why,
        });
        if !g.nodes.iter().any(|n| n.id == f.id) {
            g.nodes.push(Node {
                id: f.id,
                title: f.title,
                kind: Kind::Found,
                topic: topic.clone(),
                url: f.url,
            });
        }
    }
    g.edges.len() - before
}

#[component]
fn Copy(entry: String) -> impl IntoView {
    let said = RwSignal::new("");
    let copy = move |_| {
        let writing = window().navigator().clipboard().write_text(&entry);
        spawn_local(async move {
            let ok = wasm_bindgen_futures::JsFuture::from(writing).await.is_ok();
            said.set(if ok {
                "Copied."
            } else {
                "The browser blocked copying."
            });
        });
    };
    view! { <div class="find"><button on:click=copy>"Copy README entry"</button><p role="status">{said}</p></div> }
}
