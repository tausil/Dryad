mod icons;
mod map;
mod pages;
mod reader;

use dryad_core::graph::{Graph, Kind, Node};
use gloo_net::http::Request;
use leptos::{ev, prelude::*, task::spawn_local, wasm_bindgen::JsCast, web_sys::HtmlElement};
use map::{Map, Scene};
use reader::Reader;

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

/// Remembers on this laptop whether the sky should stay still.
fn storage() -> Option<leptos::web_sys::Storage> {
    window().local_storage().ok().flatten()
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
    let (refit, calm, origin) = (
        RwSignal::new(()),
        RwSignal::new(storage().and_then(|s| s.get_item("calm").ok()?).is_some()),
        RwSignal::new(None::<(f64, f64)>),
    );
    Effect::new(move || {
        if let Some(body) = document().body() {
            let _ = body.class_list().toggle_with_force("calm", calm.get());
        }
        if let Some(s) = storage() {
            let _ = if calm.get() {
                s.set_item("calm", "1")
            } else {
                s.remove_item("calm")
            };
        }
    });
    // Where the keyboard was before a note opened, so closing it can go back there.
    let came_from = StoredValue::new_local(None::<HtmlElement>);
    window_event_listener(ev::hashchange, move |_| {
        let (was_open, id) = (!chosen.get_untracked().is_empty(), hash());
        if !was_open && !id.is_empty() {
            let active = document().active_element();
            came_from.set_value(active.and_then(|e| e.dyn_into().ok()));
        }
        let closing = was_open && id.is_empty();
        // A note opened from the map grows out of its symbol.
        let from = (!as_list.get_untracked()).then(|| scene.with_value(|s| s.place(&id)));
        origin.set(from.flatten());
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
        // The map measures its labels, so its font has to be there first.
        if let Ok(fonts) = document().fonts().ready() {
            let _ = wasm_bindgen_futures::JsFuture::from(fonts).await;
        }
        match result {
            Ok(g) => graph.set(g),
            Err(_) => error.set("The notes could not be loaded. Check that the Dryad server is still running, then reload.".into()),
        }
        if let Some(body) = document().body() {
            let _ = body.class_list().add_1("ready");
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
    Effect::new(move || {
        let name = graph.with(|g| {
            let found = g.nodes.iter().find(|n| n.id == chosen.get());
            found.map(|n| format!("{} | DRYAD", n.title))
        });
        document().set_title(&name.unwrap_or_else(|| "DRYAD".into()));
    });
    let sign = move |value: String, text: String| {
        let on = value.clone();
        view! {
            <button aria-pressed=move || (topic.get() == on).to_string() on:click=move |_| topic.set(value.clone())>
                <span><span>{text}</span></span>
            </button>
        }
    };
    view! {
        <header>
            <div class="brand">
                <h1>{icons::logo()}"DRYAD"</h1>
                <p>"Digital Repository for Yoked Annotations and Documents"</p>
            </div>
            <input type="search" placeholder="Search titles" aria-label="Search titles" bind:value=search />
        </header>
        <main class:open=move || !chosen.get().is_empty() class:wide=move || chosen.get().starts_with("papers/") class:grow=move || origin.get().is_some() style:--x=move || format!("{:.0}px", origin.get().unwrap_or_default().0) style:--y=move || format!("{:.0}px", origin.get().unwrap_or_default().1)>
            <div class="signpost" role="group" aria-labelledby="way">
                <h2 id="way">"Choose a direction"</h2>
                <div class="signs">
                    {sign(String::new(), "All topics".into())}
                    {move || topics().into_iter().map(|t| sign(t.clone(), t)).collect_view()}
                </div>
            </div>
            <section class="map" aria-label="Library">
                <Show when=move || !error.get().is_empty()><p class="message" role="alert">{error}</p></Show>
                <Show when=move || as_list.get() fallback=move || view! { <Map scene graph chosen search topic refit /> }>
                    <List graph search topic />
                </Show>
            </section>
            <div class="corner">
                <button class="tool sky" aria-pressed=move || calm.get().to_string() aria-label="Pause the moving sky" title="Pause the moving sky" on:click=move |_| calm.update(|c| *c = !*c)>
                    {move || if calm.get() { icons::icon(icons::PLAY) } else { icons::icon(icons::PAUSE) }}
                </button>
                <Show when=move || !as_list.get()>
                    <button class="tool" aria-label="Fit map" title="Fit map" on:click=move |_| refit.notify()>{icons::icon(icons::FIT)}</button>
                </Show>
                <button class="main" on:click=move |_| as_list.update(|l| *l = !*l)>
                    {move || if as_list.get() { "Show map" } else { "Show list" }}
                    <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M3 3h6l7 7-7 7H3l7-7z" /></svg>
                </button>
            </div>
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
        Kind::Found => "Suggested paper",
    }
}

#[component]
fn List(
    graph: RwSignal<Graph>,
    search: RwSignal<String>,
    topic: RwSignal<String>,
) -> impl IntoView {
    let group = move |(kind, name): (Kind, &'static str)| {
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
                <h2>{map::mark(kind)}{name}</h2>
                <ul>{found.into_iter().map(|n| view! { <li><a href=format!("#{}", n.id)>{n.title}</a></li> }).collect_view()}</ul>
            }
        })
    };
    let none = move || {
        let found = graph.with(|g| matches(g, &search.get(), &topic.get()).contains(&true));
        (!found).then(|| view! { <p>"Nothing matches. Clear the search or choose All topics."</p> })
    };
    view! {
        <div class="list">
            {move || map::KINDS.map(group).collect_view()}
            <div role="status">{none}</div>
        </div>
    }
}
