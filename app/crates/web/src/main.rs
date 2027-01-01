mod map;

use dryad_core::graph::{Graph, Kind, Node};
use gloo_net::http::Request;
use leptos::{ev, prelude::*, task::spawn_local, wasm_bindgen::JsCast, web_sys::HtmlElement};
use map::{Map, Scene};

fn main() {
    mount_to_body(App);
}

/// Which nodes match the search box and topic menu. Ideas and concepts follow the papers they use.
pub fn matches(g: &Graph, search: &str, topic: &str) -> Vec<bool> {
    let in_topic = |n: &Node| {
        let uses = |e: &dryad_core::graph::Edge| {
            e.from == n.id && g.nodes.iter().any(|m| m.id == e.to && m.topic == topic)
        };
        topic.is_empty() || n.topic == topic || g.edges.iter().any(uses)
    };
    let search = search.trim().to_lowercase();
    g.nodes
        .iter()
        .map(|n| in_topic(n) && n.title.to_lowercase().contains(&search))
        .collect()
}

fn hash() -> String {
    window()
        .location()
        .hash()
        .unwrap_or_default()
        .trim_start_matches('#')
        .to_string()
}

pub fn open(id: &str) {
    let _ = window().location().set_hash(id);
}

#[component]
fn App() -> impl IntoView {
    let graph = RwSignal::new(Graph::default());
    let scene = StoredValue::new_local(Scene::new(Graph::default()));
    let error = RwSignal::new(String::new());
    let chosen = RwSignal::new(hash());
    let (search, topic, as_list) = (
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new(false),
    );
    // Where the keyboard was before a note opened, so closing it can go back there.
    let came_from = StoredValue::new_local(None::<HtmlElement>);
    window_event_listener(ev::hashchange, move |_| {
        let (was_open, id) = (!chosen.get_untracked().is_empty(), hash());
        if !was_open && !id.is_empty() {
            let active = document().active_element();
            came_from.set_value(active.and_then(|e| e.dyn_into().ok()));
        }
        let closing = was_open && id.is_empty();
        chosen.set(id);
        if closing && let Some(e) = came_from.get_value() {
            let _ = e.focus();
        }
    });
    window_event_listener(ev::keydown, move |e| {
        if e.key() == "Escape" {
            open("");
        }
    });
    spawn_local(async move {
        let result = async {
            Request::get("/api/graph")
                .send()
                .await?
                .json::<Graph>()
                .await
        }
        .await;
        match result {
            Ok(g) => graph.set(g),
            Err(_) => error.set("The notes could not be loaded. Check that the Dryad server is still running, then reload.".into()),
        }
    });
    let topics = move || {
        let mut all: Vec<String> = graph
            .get()
            .nodes
            .into_iter()
            .map(|n| n.topic)
            .filter(|t| !t.is_empty())
            .collect();
        all.sort();
        all.dedup();
        all
    };
    view! {
        <header>
            <h1>"DRYAD"</h1>
            <p>"Digital Repository for Yoked Annotations and Documents"</p>
            <input type="search" placeholder="Search titles" aria-label="Search titles" bind:value=search />
            <select aria-label="Topic" on:change=move |e| topic.set(event_target_value(&e))>
                <option value="">"All topics"</option>
                {move || topics().into_iter().map(|t| view! { <option value=t.clone()>{t.clone()}</option> }).collect_view()}
            </select>
            <button on:click=move |_| as_list.update(|l| *l = !*l)>{move || if as_list.get() { "Show graph" } else { "Show list" }}</button>
        </header>
        <main class:open=move || !chosen.get().is_empty()>
            <section class="map" aria-label="Library">
                <Show when=move || !error.get().is_empty()><p class="message" role="alert">{error}</p></Show>
                <Show when=move || as_list.get() fallback=move || view! { <Map scene graph chosen search topic /> }>
                    <List graph search topic />
                </Show>
            </section>
            <Show when=move || !chosen.get().is_empty()><Reader graph chosen /></Show>
        </main>
    }
}

fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Paper => "Paper",
        Kind::Unread => "Paper, not read yet",
        Kind::Concept => "Concept",
        Kind::Idea => "Idea",
    }
}

#[component]
fn List(
    graph: RwSignal<Graph>,
    search: RwSignal<String>,
    topic: RwSignal<String>,
) -> impl IntoView {
    let group = move |kind: Kind| {
        let g = graph.get();
        let show = matches(&g, &search.get(), &topic.get());
        let found: Vec<Node> = g
            .nodes
            .into_iter()
            .zip(show)
            .filter(|(n, s)| *s && n.kind == kind)
            .map(|(n, _)| n)
            .collect();
        (!found.is_empty()).then(|| {
            view! {
                <h2>{kind_name(kind)}</h2>
                <ul>{found.into_iter().map(|n| view! { <li><a href=format!("#{}", n.id)>{n.title}</a></li> }).collect_view()}</ul>
            }
        })
    };
    view! { <div class="list">{move || [Kind::Paper, Kind::Unread, Kind::Concept, Kind::Idea].map(group).collect_view()}</div> }
}

#[component]
fn Reader(graph: RwSignal<Graph>, chosen: RwSignal<String>) -> impl IntoView {
    let html = RwSignal::new(String::new());
    let pane = NodeRef::<leptos::html::Aside>::new();
    let node = move || graph.with(|g| g.nodes.iter().find(|n| n.id == chosen.get()).cloned());
    Effect::new(move || {
        let id = chosen.get();
        html.set(String::new());
        if let Some(p) = pane.get() {
            p.set_scroll_top(0);
            let _ = p.focus();
        }
        if id.is_empty() || id.contains("://") {
            return;
        }
        spawn_local(async move {
            let text = match Request::get(&format!("/api/page/{id}")).send().await {
                Ok(r) if r.ok() => r.text().await.unwrap_or_default(),
                _ => "<p>This page could not be loaded.</p>".into(),
            };
            // Ignore a slow answer if another node was opened meanwhile.
            if chosen.get_untracked() == id {
                html.set(text);
            }
        });
    });
    let linked = move || {
        let (g, id) = (graph.get(), chosen.get());
        let title = |id: &str| {
            g.nodes
                .iter()
                .find(|n| n.id == id)
                .map(|n| n.title.clone())
                .unwrap_or_default()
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
        (!items.is_empty()).then(|| view! { <nav class="links" aria-label="Connections"><h2>"Connected to"</h2><ul>{items}</ul></nav> })
    };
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
    view! {
        <aside class="reader" tabindex="-1" node_ref=pane aria-label="Reader">
            <div class="bar">
                <span>{move || node().map(|n| if n.topic.is_empty() { kind_name(n.kind).to_string() } else { format!("{} · {}", kind_name(n.kind), n.topic) })}</span>
                <button on:click=move |_| open("")>"Close"</button>
            </div>
            {linked}
            {unread}
            <Show when=move || !html.get().is_empty()><article inner_html=html></article></Show>
        </aside>
    }
}
