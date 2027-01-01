//! The graph view: draws on a canvas and handles the mouse.

use crate::{matches, open};
use dryad_core::{
    graph::{Graph, Kind},
    layout::Layout,
};
use leptos::{
    ev, html::Canvas, prelude::*, wasm_bindgen::JsCast, web_sys::CanvasRenderingContext2d,
};
use std::f64::consts::{PI, TAU};

const RADIUS: f64 = 9.0;

pub struct Scene {
    graph: Graph,
    edges: Vec<(usize, usize)>,
    layout: Layout,
    scale: f64,
    shift: (f64, f64),
    /// Follow the nodes automatically until the person moves the view.
    auto: bool,
    /// Node under the pointer when pressed, last pointer position, and whether it has moved.
    press: Option<(Option<usize>, (f64, f64), bool)>,
    hover: Option<usize>,
    running: bool,
}

impl Scene {
    pub fn new(graph: Graph) -> Self {
        let find = |id: &str| graph.nodes.iter().position(|n| n.id == id);
        let edges: Vec<_> = graph
            .edges
            .iter()
            .filter_map(|e| Some((find(&e.from)?, find(&e.to)?)))
            .collect();
        let layout = Layout::new(graph.nodes.len(), edges.clone());
        Self {
            graph,
            edges,
            layout,
            scale: 1.0,
            shift: (0.0, 0.0),
            auto: true,
            press: None,
            hover: None,
            running: false,
        }
    }

    fn to_screen(&self, p: (f64, f64)) -> (f64, f64) {
        (
            p.0 * self.scale + self.shift.0,
            p.1 * self.scale + self.shift.1,
        )
    }

    fn to_world(&self, p: (f64, f64)) -> (f64, f64) {
        (
            (p.0 - self.shift.0) / self.scale,
            (p.1 - self.shift.1) / self.scale,
        )
    }

    /// Zoom and centre so every node and its label fits.
    fn fit(&mut self, width: f64, height: f64) {
        let bounds = |f: fn(&(f64, f64)) -> f64| {
            self.layout
                .pos
                .iter()
                .map(f)
                .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)))
        };
        let ((x0, x1), (y0, y1)) = (bounds(|p| p.0), bounds(|p| p.1));
        if x0 <= x1 {
            self.scale = ((width - 200.0) / (x1 - x0).max(1.0))
                .min((height - 150.0) / (y1 - y0).max(1.0))
                .clamp(0.2, 1.6);
            self.shift = (
                width / 2.0 - (x0 + x1) / 2.0 * self.scale,
                height / 2.0 - 12.0 - (y0 + y1) / 2.0 * self.scale,
            );
        }
    }

    fn node_at(&self, at: (f64, f64)) -> Option<usize> {
        let far = |i: &usize| {
            let p = self.to_screen(self.layout.pos[*i]);
            (p.0 - at.0).hypot(p.1 - at.1)
        };
        (0..self.layout.pos.len())
            .filter(|i| far(i) < RADIUS + 9.0)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    fn edge_at(&self, at: (f64, f64)) -> Option<usize> {
        self.edges.iter().position(|&(a, b)| {
            let (a, b) = (
                self.to_screen(self.layout.pos[a]),
                self.to_screen(self.layout.pos[b]),
            );
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((at.0 - a.0) * dx + (at.1 - a.1) * dy) / (dx * dx + dy * dy).max(1.0))
                .clamp(0.0, 1.0);
            (a.0 + t * dx - at.0).hypot(a.1 + t * dy - at.1) < 7.0
        })
    }

    fn draw(&self, c: &CanvasRenderingContext2d, chosen: &str, show: &[bool]) {
        let dark = window()
            .match_media("(prefers-color-scheme: dark)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches());
        let (ink, line, back) = if dark {
            ("#ececec", "#5b6470", "#14171b")
        } else {
            ("#191919", "#a9b2bd", "#f4f6f9")
        };
        let focus = self
            .hover
            .or_else(|| self.graph.nodes.iter().position(|n| n.id == chosen));
        let near = |i: usize| {
            focus.is_none_or(|f| f == i || self.edges.iter().any(|&e| e == (f, i) || e == (i, f)))
        };

        for &(a, b) in &self.edges {
            let lit = focus.is_some_and(|f| f == a || f == b);
            c.set_global_alpha(if !show[a] || !show[b] {
                0.08
            } else if lit || focus.is_none() {
                1.0
            } else {
                0.2
            });
            c.set_stroke_style_str(if lit { ink } else { line });
            c.set_line_width(if lit { 2.0 } else { 1.4 });
            let (a, b) = (
                self.to_screen(self.layout.pos[a]),
                self.to_screen(self.layout.pos[b]),
            );
            c.begin_path();
            c.move_to(a.0, a.1);
            c.line_to(b.0, b.1);
            c.stroke();
        }
        c.set_text_align("center");
        c.set_line_join("round");
        for (i, n) in self.graph.nodes.iter().enumerate() {
            c.set_global_alpha(if !show[i] {
                0.1
            } else if near(i) {
                1.0
            } else {
                0.25
            });
            let (x, y) = self.to_screen(self.layout.pos[i]);
            let r = if focus == Some(i) {
                RADIUS + 3.0
            } else {
                RADIUS
            };
            shape(c, n.kind, x, y, r);
            c.set_line_width(2.5);
            let colour = match (n.kind, dark) {
                (Kind::Paper | Kind::Unread, false) => "#257de0",
                (Kind::Paper | Kind::Unread, true) => "#338ced",
                (Kind::Concept, false) => "#00b894",
                (Kind::Concept, true) => "#00a888",
                (Kind::Idea, false) => "#f47230",
                (Kind::Idea, true) => "#e76624",
            };
            c.set_stroke_style_str(colour);
            c.set_fill_style_str(if n.kind == Kind::Unread { back } else { colour });
            c.fill();
            c.stroke();

            c.set_font(if focus == Some(i) {
                "600 13px 'Segoe UI', sans-serif"
            } else {
                "13px 'Segoe UI', sans-serif"
            });
            c.set_stroke_style_str(back);
            c.set_line_width(4.0);
            c.set_fill_style_str(ink);
            for (row, text) in label(&n.title).iter().enumerate() {
                let y = y + r + 17.0 + row as f64 * 16.0;
                let _ = c.stroke_text(text, x, y);
                let _ = c.fill_text(text, x, y);
            }
        }
        c.set_global_alpha(1.0);
    }
}

fn shape(c: &CanvasRenderingContext2d, kind: Kind, x: f64, y: f64, r: f64) {
    c.begin_path();
    let points: Vec<(f64, f64)> = match kind {
        Kind::Paper | Kind::Unread => {
            let _ = c.arc(x, y, r, 0.0, TAU);
            return;
        }
        Kind::Concept => (0..4).map(|i| (r * 1.25, i as f64 * PI / 2.0)).collect(),
        Kind::Idea => (0..10)
            .map(|i| {
                (
                    if i % 2 == 0 { r * 1.3 } else { r * 0.62 },
                    i as f64 * PI / 5.0 - PI / 2.0,
                )
            })
            .collect(),
    };
    for (r, a) in points {
        c.line_to(x + r * a.cos(), y + r * a.sin());
    }
    c.close_path();
}

/// The part of a title before its colon, on at most two short lines.
fn label(title: &str) -> Vec<String> {
    let mut rows = vec![String::new()];
    for word in title.split(": ").next().unwrap_or(title).split(' ') {
        let full = rows.len() == 2;
        let row = rows.last_mut().expect("starts with one row");
        if row.is_empty() {
            *row = word.into();
        } else if row.chars().count() + word.chars().count() < 24 {
            *row += " ";
            *row += word;
        } else if full {
            *row += "…";
            break;
        } else {
            rows.push(word.into());
        }
    }
    rows
}

#[component]
pub fn Map(
    /// Kept by the app, so positions survive switching to the list and back.
    scene: StoredValue<Scene, LocalStorage>,
    graph: RwSignal<Graph>,
    chosen: RwSignal<String>,
    search: RwSignal<String>,
    topic: RwSignal<String>,
) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    let tip = RwSignal::new(None::<(f64, f64, String)>);

    Effect::new(move || {
        let g = graph.get();
        if scene.with_value(|s| s.graph != g) {
            scene.set_value(Scene::new(g));
        }
        animate(scene, canvas, chosen, search, topic);
    });
    Effect::new(move || {
        chosen.track();
        search.track();
        topic.track();
        canvas.track();
        animate(scene, canvas, chosen, search, topic);
    });
    let resized = window_event_listener(ev::resize, move |_| {
        animate(scene, canvas, chosen, search, topic)
    });
    on_cleanup(move || resized.remove());

    let moved = move |e: ev::PointerEvent| {
        let at = (e.offset_x() as f64, e.offset_y() as f64);
        scene.update_value(|s| {
            if let Some((node, last, dragged)) = s.press {
                let (dx, dy) = (at.0 - last.0, at.1 - last.1);
                if !dragged && dx.hypot(dy) < 4.0 {
                    return;
                }
                s.auto = false;
                s.press = Some((node, at, true));
                match node {
                    Some(i) => {
                        s.layout.pos[i] = s.to_world(at);
                        s.layout.reheat();
                    }
                    None => s.shift = (s.shift.0 + dx, s.shift.1 + dy),
                }
                tip.set(None);
            } else {
                s.hover = s.node_at(at);
                let why = s.hover.is_none().then(|| s.edge_at(at)).flatten().map(|i| {
                    let (a, b) = s.edges[i];
                    let edge = s
                        .graph
                        .edges
                        .iter()
                        .find(|e| e.from == s.graph.nodes[a].id && e.to == s.graph.nodes[b].id);
                    (at.0, at.1, edge.map(|e| e.why.clone()).unwrap_or_default())
                });
                if tip.get_untracked() != why {
                    tip.set(why);
                }
            }
        });
        animate(scene, canvas, chosen, search, topic);
    };
    let pressed = move |e: ev::PointerEvent| {
        if let Some(c) = canvas.get_untracked() {
            let _ = c.set_pointer_capture(e.pointer_id());
        }
        let at = (e.offset_x() as f64, e.offset_y() as f64);
        scene.update_value(|s| s.press = Some((s.node_at(at), at, false)));
    };
    let released = move |_| {
        let click = scene.try_update_value(|s| match s.press.take() {
            Some((Some(i), _, false)) => s.graph.nodes.get(i).map(|n| n.id.clone()),
            _ => None,
        });
        if let Some(id) = click.flatten() {
            open(&id);
        }
    };
    let zoomed = move |e: ev::WheelEvent| {
        e.prevent_default();
        let at = (e.offset_x() as f64, e.offset_y() as f64);
        scene.update_value(|s| {
            let fixed = s.to_world(at);
            s.auto = false;
            s.scale = (s.scale * (-e.delta_y() * 0.0015).exp()).clamp(0.2, 4.0);
            s.shift = (at.0 - fixed.0 * s.scale, at.1 - fixed.1 * s.scale);
        });
        animate(scene, canvas, chosen, search, topic);
    };
    let cancelled = move |_: ev::PointerEvent| scene.update_value(|s| s.press = None);
    let left = move |_| {
        scene.update_value(|s| s.hover = None);
        tip.set(None);
        animate(scene, canvas, chosen, search, topic);
    };
    let fit = move |_| {
        scene.update_value(|s| s.auto = true);
        animate(scene, canvas, chosen, search, topic);
    };
    view! {
        <canvas node_ref=canvas role="img" aria-label="Graph of papers, concepts and ideas. Use Show list for a keyboard-friendly version."
            on:pointerdown=pressed on:pointermove=moved on:pointerup=released on:pointercancel=cancelled on:pointerleave=left on:wheel=zoomed on:dblclick=fit />
        <ul class="legend">
            <li><svg viewBox="0 0 12 12"><circle cx="6" cy="6" r="5" fill="#257de0" /></svg>"Paper with a note"</li>
            <li><svg viewBox="0 0 12 12"><circle cx="6" cy="6" r="4.5" fill="none" stroke="#257de0" stroke-width="2" /></svg>"Not read yet"</li>
            <li><svg viewBox="0 0 12 12"><path d="M6 0l6 6-6 6-6-6z" fill="#00b894" /></svg>"Concept"</li>
            <li><svg viewBox="0 0 12 12"><path d="M6 0l1.7 4.1 4.3.4-3.3 2.8 1 4.3L6 9.3l-3.7 2.3 1-4.3L0 4.5l4.3-.4z" fill="#f47230" /></svg>"Idea"</li>
            <li>"Hover a line to see why. Double-click to fit."</li>
        </ul>
        {move || tip.get().map(|(x, y, why)| view! { <div class="tip" style=format!("left:min({x}px, calc(100% - 310px));top:{}px", y + 14.0)>{why}</div> })}
    }
}

/// Draw now, and keep drawing each frame until the nodes settle.
fn animate(
    scene: StoredValue<Scene, LocalStorage>,
    canvas: NodeRef<Canvas>,
    chosen: RwSignal<String>,
    search: RwSignal<String>,
    topic: RwSignal<String>,
) {
    if scene.try_update_value(|s| std::mem::replace(&mut s.running, true)) == Some(false) {
        request_animation_frame(move || frame(scene, canvas, chosen, search, topic));
    }
}

fn frame(
    scene: StoredValue<Scene, LocalStorage>,
    canvas: NodeRef<Canvas>,
    chosen: RwSignal<String>,
    search: RwSignal<String>,
    topic: RwSignal<String>,
) {
    scene.try_update_value(|s| s.running = false);
    let Some(c) = canvas.try_get_untracked().flatten() else {
        return;
    };
    let (w, h) = (c.client_width() as f64, c.client_height() as f64);
    let dpr = window().device_pixel_ratio();
    if c.width() != (w * dpr) as u32 || c.height() != (h * dpr) as u32 {
        c.set_width((w * dpr) as u32);
        c.set_height((h * dpr) as u32);
    }
    let Some(ctx) = c
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|x| x.dyn_into::<CanvasRenderingContext2d>().ok())
    else {
        return;
    };
    // People who ask their system for less motion see the finished layout straight away.
    let still = window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    let moving = scene.try_update_value(|s| {
        let held = s
            .press
            .and_then(|(node, _, dragged)| node.filter(|_| dragged));
        let mut moving = s.layout.step(held);
        while moving && still {
            moving = s.layout.step(held);
        }
        if s.auto {
            s.fit(w, h);
        }
        let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        ctx.clear_rect(0.0, 0.0, w, h);
        let show = matches(&s.graph, &search.get_untracked(), &topic.get_untracked());
        s.draw(&ctx, &chosen.get_untracked(), &show);
        moving
    });
    if moving == Some(true) {
        animate(scene, canvas, chosen, search, topic);
    }
}
