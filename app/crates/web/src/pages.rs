//! The page view: pictures of the PDF pages with selectable text on top, zoom and page controls.

use crate::icons::{self, icon};
use dryad_core::pdf::{Line, Page};
use leptos::{ev, html::Div, prelude::*, wasm_bindgen::JsCast, web_sys::CanvasRenderingContext2d};

/// Space above and between pages, in points, so it grows with the page.
const GAP: f64 = 12.0;
/// Screen pixels per point at 100%.
const FULL: f64 = 96.0 / 72.0;

/// How far a word may sit from its print, in points, before it is moved.
const DRIFT: f64 = 0.75;

#[derive(Clone, Copy, PartialEq)]
enum Fit {
    /// As wide as the window allows, up to a comfortable size.
    Auto,
    Width,
    Off,
}

#[derive(Clone, Copy)]
pub struct Viewer {
    pub pages: RwSignal<Vec<Page>>,
    pub side: RwSignal<bool>,
    zoom: RwSignal<f64>,
    fit: RwSignal<Fit>,
    /// The page being read, counted from 1.
    page: RwSignal<usize>,
    area: NodeRef<Div>,
}

impl Viewer {
    pub fn new() -> Self {
        let wide = window().inner_width().ok().and_then(|w| w.as_f64());
        Self {
            pages: RwSignal::new(vec![]),
            side: RwSignal::new(wide.is_some_and(|w| w > 900.0)),
            zoom: RwSignal::new(FULL),
            fit: RwSignal::new(Fit::Auto),
            page: RwSignal::new(1),
            area: NodeRef::new(),
        }
    }

    pub fn clear(&self) {
        self.pages.set(vec![]);
        self.page.set(1);
    }

    pub fn toggle_side(&self) {
        self.side.update(|s| *s = !*s);
        let viewer = *self;
        request_animation_frame(move || viewer.refit());
    }

    /// Follow the window's width unless the reader has picked a zoom.
    pub fn refit(&self) {
        // This runs a frame later, when the note may already be closed.
        let widest = |p: &Vec<Page>| p.iter().map(|p| p.width).fold(0.0, f64::max);
        let Some(widest) = self.pages.try_with_untracked(widest).filter(|w| *w > 0.0) else {
            return;
        };
        let Some(area) = self.area.get_untracked() else {
            return;
        };
        let full = (area.client_width() as f64 - 32.0) / widest;
        match self.fit.get_untracked() {
            Fit::Auto => self.zoom_to(full.min(FULL * 1.25)),
            Fit::Width => self.zoom_to(full),
            Fit::Off => {}
        }
    }

    /// Change the size and keep the same words in view.
    fn zoom_to(&self, zoom: f64) {
        let (old, zoom) = (self.zoom.get_untracked(), zoom.clamp(0.3, 5.0));
        let Some(area) = self.area.get_untracked() else {
            return;
        };
        let top = area.scroll_top() as f64 * zoom / old;
        self.zoom.set(zoom);
        request_animation_frame(move || area.set_scroll_top(top.round() as i32));
    }

    fn step(&self, by: f64) {
        self.fit.set(Fit::Off);
        self.zoom_to(self.zoom.get_untracked() * by);
    }

    /// Distance from the top of the document to a page, in points.
    fn start(&self, page: usize) -> f64 {
        self.pages
            .with_untracked(|p| p.iter().take(page - 1).map(|p| p.height + GAP).sum())
    }

    fn go(&self, page: usize) {
        let page = page.clamp(1, self.pages.with_untracked(Vec::len).max(1));
        if let Some(area) = self.area.get_untracked() {
            area.set_scroll_top((self.start(page) * self.zoom.get_untracked()).round() as i32);
        }
        self.page.set(page);
    }

    fn scrolled(&self) {
        if let Some(area) = self.area.get_untracked() {
            let middle = (area.scroll_top() as f64 + area.client_height() as f64 / 2.0)
                / self.zoom.get_untracked();
            let count = self.pages.with_untracked(Vec::len).max(1);
            let page = (1..=count)
                .rev()
                .find(|p| self.start(*p) <= middle)
                .unwrap_or(1);
            if self.page.get_untracked() != page {
                self.page.set(page);
            }
        }
    }
}

#[component]
pub fn Tools(viewer: Viewer) -> impl IntoView {
    let count = move || viewer.pages.with(Vec::len);
    let typed = move |e| {
        if let Ok(page) = event_target_value(&e).parse() {
            viewer.go(page);
        }
    };
    let width = move |_| {
        viewer.fit.set(Fit::Width);
        viewer.refit();
    };
    view! {
        <span class="tools">
            <label>
                <input type="number" min="1" max=count aria-label="Page" prop:value=move || viewer.page.get().to_string() on:change=typed />
                <span>{move || format!("of {}", count())}</span>
            </label>
            <span class="zoom">
                <button class="tool" aria-label="Zoom out" title="Zoom out" on:click=move |_| viewer.step(1.0 / 1.2)>{icon(icons::MINUS)}</button>
                <output aria-label="Zoom">{move || format!("{:.0}%", viewer.zoom.get() / FULL * 100.0)}</output>
                <button class="tool" aria-label="Zoom in" title="Zoom in" on:click=move |_| viewer.step(1.2)>{icon(icons::PLUS)}</button>
                <button class="tool" aria-label="Fit to width" title="Fit to width" on:click=width>{icon(icons::WIDTH)}</button>
            </span>
        </span>
    }
}

#[component]
pub fn Sheets<F>(viewer: Viewer, chosen: RwSignal<String>, linked: F) -> impl IntoView
where
    F: Fn() -> Option<AnyView> + Copy + Send + Sync + 'static,
{
    let links_open = RwSignal::new(false);
    Effect::new(move || {
        viewer.pages.track();
        if let Some(area) = viewer.area.get() {
            viewer.refit();
            viewer.go(viewer.page.get_untracked());
            // So the arrow keys and Page Down scroll straight away.
            let _ = area.focus();
        }
    });
    let resized = window_event_listener(ev::resize, move |_| viewer.refit());
    on_cleanup(move || resized.remove());
    let wheel = move |e: ev::WheelEvent| {
        if e.ctrl_key() {
            e.prevent_default();
            viewer.step((-e.delta_y() * 0.002).exp());
        }
    };
    // Pages fade in when their picture is ready instead of popping.
    let drawn = |e: ev::Event| {
        let _ = event_target::<leptos::web_sys::Element>(&e)
            .class_list()
            .add_1("in");
    };
    let picture = move |n: usize| format!("/page/{n}/{}", chosen.get_untracked());
    let thumbs = move || {
        let all = 1..=viewer.pages.with(Vec::len);
        all.map(|n| {
            let current = move || (viewer.page.get() == n).then_some("true");
            view! {
                <button class="thumb" aria-label=format!("Page {n}") aria-current=current on:click=move |_| viewer.go(n)>
                    <img src=picture(n) alt="" width="612" height="792" loading="lazy" />
                    <span>{n}</span>
                </button>
            }
        })
        .collect_view()
    };
    let sheets = move || {
        let pages = viewer.pages.get();
        let count = pages.len();
        let pen = pen();
        pages.into_iter().enumerate().map(|(i, page)| {
            let lines = page.lines.into_iter().map(|l| {
                let left = l.words.first().map_or(0.0, |w| w.0);
                let (stretch, runs) = runs(&l, |text| {
                    let size = pen.as_ref().and_then(|c| c.measure_text(text).ok());
                    size.map_or(0.0, |m| m.width()) / 100.0
                });
                let runs = runs.into_iter().map(|(nudge, text)| {
                    view! { <i style:margin-left=format!("{nudge:.3}em")>{text}</i> }
                }).collect_view();
                view! {
                    <span style:--x=left.to_string() style:--y=(l.y - l.height).to_string() style:--h=l.height.to_string() style:--k=format!("{stretch:.4}")>{runs}</span>
                }
            }).collect_view();
            view! {
                <div class="sheet" role="group" aria-label=format!("Page {} of {count}", i + 1) style:--w=page.width.to_string() style:--t=page.height.to_string()>
                    <img src=picture(i + 1) alt="" draggable="false" loading="lazy" on:load=drawn />
                    {lines}
                </div>
            }
        }).collect_view()
    };
    view! {
        <div class="viewer">
            <Show when=move || viewer.side.get()>
                <div class="side">
                    <span class="switch">
                        <button aria-pressed=move || (!links_open.get()).to_string() on:click=move |_| links_open.set(false)>"Pages"</button>
                        <button aria-pressed=move || links_open.get().to_string() on:click=move |_| links_open.set(true)>"Links"</button>
                    </span>
                    <Show when=move || links_open.get() fallback=move || view! { <div class="thumbs">{thumbs}</div> }>{linked}</Show>
                </div>
            </Show>
            <div class="pages" node_ref=viewer.area tabindex="0" role="region" aria-label="Pages" style:--z=move || viewer.zoom.get().to_string() on:scroll=move |_| viewer.scrolled() on:wheel=wheel>
                {sheets}
            </div>
        </div>
    }
}

/// How much to stretch a line over its picture, and its text in pieces. A piece begins where
/// the words have drifted from the print, such as after bold ones, and says how far to move.
/// A spacing for every word would be simpler, but makes the browser take seconds per note.
fn runs(line: &Line, measure: impl Fn(&str) -> f64) -> (f64, Vec<(f64, String)>) {
    let last = line.words.len() - 1;
    let texts: Vec<String> = (line.words.iter().enumerate())
        .map(|(i, (_, w))| {
            if i == last {
                w.clone()
            } else {
                format!("{w} ")
            }
        })
        .collect();
    let sizes: Vec<f64> = texts.iter().map(|t| measure(t) * line.height).collect();
    let (left, natural) = (line.words[0].0, sizes.iter().sum::<f64>());
    let stretch = if natural > 0.0 {
        (line.end - left) / natural
    } else {
        1.0
    };
    let mut at = left;
    let mut out: Vec<(f64, String)> = vec![];
    for (((x, _), text), size) in line.words.iter().zip(texts).zip(sizes) {
        let drift = x - at;
        match out.last_mut() {
            Some((_, run)) if drift.abs() < DRIFT => *run += &text,
            _ => {
                out.push((drift / stretch / line.height, text));
                at = *x;
            }
        }
        at += size * stretch;
    }
    (stretch, out)
}

/// Measures words in the text layer's font at 100 pixels, to fit them to the print.
fn pen() -> Option<CanvasRenderingContext2d> {
    let canvas = document().create_element("canvas").ok()?;
    let canvas: leptos::web_sys::HtmlCanvasElement = canvas.dyn_into().ok()?;
    let pen: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    pen.set_font("100px Arial, sans-serif");
    Some(pen)
}
