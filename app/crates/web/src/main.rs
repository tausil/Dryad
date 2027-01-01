mod icons;
mod map;
mod marks;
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

/// The address holds nothing for the front page, `map` for the library, or the open entry.
fn is_entry(id: &str) -> bool {
    !id.is_empty() && id != "map"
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
    let stuck = RwSignal::new(Vec::<String>::new());
    marks::guard();
    let (search, topic, hint) = (
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
    );
    let home = Memo::new(move |_| chosen.with(String::is_empty));
    let reading = Memo::new(move |_| chosen.with(|c| is_entry(c)));
    let (refit, calm, origin) = (
        RwSignal::new(()),
        RwSignal::new(storage().and_then(|s| s.get_item("calm").ok()?).is_some()),
        RwSignal::new(None::<(f64, f64)>),
    );
    Effect::new(move || {
        if let Some(body) = document().body() {
            let _ = body.class_list().toggle_with_force("calm", calm.get());
            let _ = body.class_list().toggle_with_force("home", home.get());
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
        let (was_open, id) = (reading.get_untracked(), hash());
        if !was_open && is_entry(&id) {
            let active = document().active_element();
            came_from.set_value(active.and_then(|e| e.dyn_into().ok()));
        }
        let closing = was_open && !is_entry(&id);
        // A note opened from the map grows out of its symbol.
        let map = document().query_selector(".map").ok().flatten();
        let map: Option<HtmlElement> = map.and_then(|e| e.dyn_into().ok());
        let at = scene.with_value(|s| s.place(&id));
        origin.set(
            at.zip(map)
                .map(|((x, y), m)| (x + m.offset_left() as f64, y + m.offset_top() as f64)),
        );
        chosen.set(id);
        if closing && let Some(e) = came_from.get_value() {
            let _ = e.focus();
        }
    });
    window_event_listener(ev::keydown, move |e| {
        // In a text box, Escape only leaves the box.
        let typing = e
            .target()
            .is_some_and(|t| t.has_type::<leptos::web_sys::HtmlTextAreaElement>());
        if e.key() == "Escape" && !typing && reading.get_untracked() {
            open("map");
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
    // Choosing a topic always leads to the library, from the front page or from a note.
    let go = move |value: &str| {
        topic.set(value.to_string());
        open("map");
    };
    let count = move |t: &str| graph.with(|g| matches(g, "", t).into_iter().filter(|m| *m).count());
    // On the front page a sign only leads somewhere. In the library it also shows what is chosen.
    let sign = move |value: String, text: String| {
        let (on, t) = (value.clone(), value.clone());
        view! {
            <button aria-pressed=move || (!home.get()).then(|| (topic.get() == on).to_string()) on:click=move |_| go(&value)>
                <span>{text}</span><b>{move || count(&t)}</b>
            </button>
        }
    };
    let signs = move || {
        view! {
            {sign(String::new(), "All topics".into())}
            {move || topics().into_iter().map(|t| sign(t.clone(), t)).collect_view()}
        }
    };
    let sky = move || {
        if calm.get() {
            "Move the sky"
        } else {
            "Pause the sky"
        }
    };
    let front = move || {
        view! {
            <main class="front">
                <h1>"DRYAD"</h1>
                <p class="meaning"><b>"D"</b>"igital "<b>"R"</b>"epository for "<br /><b>"Y"</b>"oked "<b>"A"</b>"nnotations and "<b>"D"</b>"ocuments"</p>
                <div class="signpost" role="group" aria-labelledby="way">
                    <h2 id="way">"Choose a direction"</h2>
                    <div class="signs">{signs()}</div>
                </div>
                <p class="motto">"Discover · Read · Yoke · Annotate · Develop"</p>
                <div class="corner">
                    <button class="tool sky" aria-label=sky title=sky on:click=move |_| calm.update(|c| *c = !*c)>
                        {move || if calm.get() { icons::icon(icons::PLAY) } else { icons::icon(icons::PAUSE) }}
                    </button>
                    <button class="enter" on:click=move |_| go("")>"Open the library"{icons::chevrons()}</button>
                </div>
            </main>
        }
    };
    let library = move || {
        view! {
            <header class="rail">
                <a class="brand" href="#" aria-label="DRYAD, front page">{icons::logo()}<span>"DRYAD"</span></a>
                <nav class="topics" aria-label="Topics">{signs()}</nav>
                <svg class="rings" viewBox="0 0 240 190" aria-hidden="true">
                    <path d="M96 84l34-22M176 92l8 30M150 148l-34 8" />
                    <circle cx="60" cy="104" r="42" /><circle cx="60" cy="104" r="30" />
                    <circle cx="166" cy="50" r="42" /><circle cx="166" cy="50" r="28" />
                    <circle cx="176" cy="146" r="26" /><circle cx="176" cy="146" r="16" />
                    <circle cx="103" cy="160" r="13" /><circle cx="103" cy="160" r="6" />
                </svg>
            </header>
            <main class="sheets" class:open=reading class:wide=move || chosen.get().starts_with("papers/") class:grow=move || origin.get().is_some() style:--x=move || format!("{:.0}px", origin.get().unwrap_or_default().0) style:--y=move || format!("{:.0}px", origin.get().unwrap_or_default().1)>
                <Index graph search topic hint />
                <section class="map" aria-label="Map">
                    <Map scene graph chosen search topic hint refit />
                    <button class="tool" aria-label="Fit map" title="Fit map" on:click=move |_| refit.notify()>{icons::icon(icons::FIT)}</button>
                </section>
                <Show when=move || reading.get()><Reader graph chosen stuck /></Show>
            </main>
        }
    };
    let unsaved = move || {
        let title = |id: &String| {
            let name = graph.with(|g| {
                g.nodes
                    .iter()
                    .find(|n| n.id == *id)
                    .map(|n| n.title.clone())
            });
            name.unwrap_or_else(|| id.clone())
        };
        stuck.get().into_iter().next().map(|id| {
            let text = format!("What you wrote on \u{201c}{}\u{201d} is not saved. Keep Dryad open.", title(&id));
            view! { <p class="message unsaved" role="alert">{text}" "<button class="plain" on:click=move |_| open(&id)>"Open it to save"</button></p> }
        })
    };
    view! {
        {unsaved}
        <Show when=move || !error.get().is_empty()><p class="message" role="alert">{error}</p></Show>
        <Show when=move || home.get() fallback=library>{front()}</Show>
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

/// Everything in the library that fits the topic and the search, as road signs to each entry.
#[component]
fn Index(
    graph: RwSignal<Graph>,
    search: RwSignal<String>,
    topic: RwSignal<String>,
    hint: RwSignal<String>,
) -> impl IntoView {
    let row = move |g: &Graph, n: &Node| {
        let about = if n.topic.is_empty() {
            match g.edges.iter().filter(|e| e.from == n.id).count() {
                1 => "From 1 paper".into(),
                papers => format!("From {papers} papers"),
            }
        } else {
            n.topic.clone()
        };
        let (id, title) = (n.id.clone(), n.title.clone());
        let (point, focus) = (id.clone(), id.clone());
        view! {
            <li><a class="row" href=format!("#{id}")
                on:mouseenter=move |_| hint.set(point.clone()) on:mouseleave=move |_| hint.set(String::new())
                on:focus=move |_| hint.set(focus.clone()) on:blur=move |_| hint.set(String::new())>
                {map::mark(n.kind)}<span>{title}<small>{about}</small></span>{icons::icon(icons::NEXT)}
            </a></li>
        }
    };
    let groups = move || {
        let g = graph.get();
        let show = matches(&g, &search.get(), &topic.get());
        map::KINDS
            .map(|(kind, name)| {
                let fits = |(n, s): &(&Node, &bool)| **s && n.kind == kind;
                let found: Vec<&Node> = (g.nodes.iter().zip(&show))
                    .filter(fits)
                    .map(|(n, _)| n)
                    .collect();
                (!found.is_empty()).then(|| {
                    let rows = found.iter().map(|n| row(&g, n)).collect_view();
                    view! { <h2>{name}<b>{found.len()}</b></h2><ul>{rows}</ul> }
                })
            })
            .collect_view()
    };
    let none = move || {
        let found = graph.with(|g| matches(g, &search.get(), &topic.get()).contains(&true));
        (!found).then(|| view! { <p>"Nothing matches. Clear the search or choose All topics."</p> })
    };
    let heading = move || {
        let t = topic.get();
        if t.is_empty() { "Library".into() } else { t }
    };
    view! {
        <section class="index" aria-labelledby="shelf">
            <h1 id="shelf">{heading}</h1>
            <input type="search" placeholder="Search titles" aria-label="Search titles" bind:value=search />
            {groups}
            <div role="status">{none}</div>
        </section>
    }
}
