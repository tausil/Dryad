//! The graph view: draws on a canvas and handles the mouse.

use crate::{matches, open};
use dryad_core::{
    graph::{Graph, Kind},
    layout::Layout,
};
use leptos::{
    ev,
    html::Canvas,
    prelude::*,
    wasm_bindgen::JsCast,
    web_sys::{CanvasRenderingContext2d, Path2d},
};

/// Half the width of a symbol on the map.
const RADIUS: f64 = 14.0;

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
    /// Node whose row is under the pointer in the index.
    hint: Option<usize>,
    running: bool,
    /// How strongly each node, then each line, is drawn now. Changes glide to their new value.
    shades: Vec<f64>,
    /// False until the first frame, which places the view without gliding.
    placed: bool,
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
        let shades = vec![1.0; graph.nodes.len() + edges.len()];
        Self {
            shades,
            placed: false,
            graph,
            edges,
            layout,
            scale: 1.0,
            shift: (0.0, 0.0),
            auto: true,
            press: None,
            hover: None,
            hint: None,
            running: false,
        }
    }

    /// Start from where the nodes already are, so adding some does not reshuffle the map.
    fn keeping(mut self, old: &Scene) -> Self {
        let was = |id: &str| {
            let i = old.graph.nodes.iter().position(|n| n.id == id)?;
            Some(old.layout.pos[i])
        };
        let before: Vec<_> = self.graph.nodes.iter().map(|n| was(&n.id)).collect();
        for (i, place) in before.iter().enumerate() {
            let beside = |&(a, b): &(usize, usize)| {
                let other = if a == i { b } else { a };
                before[other].filter(|_| a == i || b == i)
            };
            if let Some(p) = place {
                self.layout.pos[i] = *p;
            } else if let Some(p) = self.edges.iter().find_map(beside) {
                // Fan new nodes out around the one they belong to.
                let turn = i as f64 * 2.4;
                self.layout.pos[i] = (p.0 + 90.0 * turn.cos(), p.1 + 90.0 * turn.sin());
            }
        }
        if before.iter().any(Option::is_some) {
            (self.scale, self.shift) = (old.scale, old.shift);
            (self.auto, self.placed) = (old.auto, old.placed);
        }
        self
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
    /// Returns true while the view is still gliding there.
    fn fit(&mut self, width: f64, height: f64, still: bool) -> bool {
        let bounds = |f: fn(&(f64, f64)) -> f64| {
            self.layout
                .pos
                .iter()
                .map(f)
                .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)))
        };
        let ((x0, x1), (y0, y1)) = (bounds(|p| p.0), bounds(|p| p.1));
        if x0 > x1 {
            return false;
        }
        let scale = ((width - 230.0) / (x1 - x0).max(1.0))
            .min((height - 130.0) / (y1 - y0).max(1.0))
            .clamp(0.2, 1.6);
        let to = (
            width / 2.0 - (x0 + x1) / 2.0 * scale,
            height / 2.0 - 20.0 - (y0 + y1) / 2.0 * scale,
        );
        let now = !std::mem::replace(&mut self.placed, true) || still;
        let moving = glide(&mut self.scale, scale, now, 0.002);
        let moving = glide(&mut self.shift.0, to.0, now, 0.3) | moving;
        glide(&mut self.shift.1, to.1, now, 0.3) | moving
    }

    /// Where a node is on the map, in pixels.
    pub fn place(&self, id: &str) -> Option<(f64, f64)> {
        let i = self.graph.nodes.iter().position(|n| n.id == id)?;
        Some(self.to_screen(self.layout.pos[i]))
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

    /// Returns true while something is still fading.
    fn draw(
        &mut self,
        c: &CanvasRenderingContext2d,
        chosen: &str,
        show: &[bool],
        (width, height): (f64, f64),
        still: bool,
    ) -> bool {
        let dark = window()
            .match_media("(prefers-color-scheme: dark)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches());
        let (ink, line, plate, casing) = if dark {
            ("#eaf3ff", "#7fb6ee", "#17304f", "#0c1c34")
        } else {
            ("#0a2a5c", "#0a4cae", "#ffffff", "#f1f6fb")
        };
        let focus = self
            .hover
            .or(self.hint)
            .or_else(|| self.graph.nodes.iter().position(|n| n.id == chosen));
        let near = |i: usize| {
            focus.is_none_or(|f| f == i || self.edges.iter().any(|&e| e == (f, i) || e == (i, f)))
        };

        let nodes = self.graph.nodes.len();
        let goals: Vec<f64> = (0..nodes)
            .map(|i| match (show[i], near(i)) {
                (false, _) => 0.12,
                (true, true) => 1.0,
                (true, false) => 0.5,
            })
            .chain(self.edges.iter().map(|&(a, b)| {
                let lit = focus.is_none_or(|f| f == a || f == b);
                match (show[a] && show[b], lit) {
                    (false, _) => 0.08,
                    (true, true) => 1.0,
                    (true, false) => 0.2,
                }
            }))
            .collect();
        let mut fading = false;
        for (shade, goal) in self.shades.iter_mut().zip(goals) {
            fading |= glide(shade, goal, still, 0.01);
        }

        for (e, &(a, b)) in self.edges.iter().enumerate() {
            let lit = focus.is_some_and(|f| f == a || f == b);
            c.set_global_alpha(self.shades[nodes + e]);
            let (a, b) = (
                self.to_screen(self.layout.pos[a]),
                self.to_screen(self.layout.pos[b]),
            );
            c.begin_path();
            c.move_to(a.0, a.1);
            c.line_to(b.0, b.1);
            for (colour, width) in [(casing, 6.0), (line, if lit { 3.5 } else { 2.0 })] {
                c.set_stroke_style_str(colour);
                c.set_line_width(width);
                c.stroke();
            }
        }
        c.set_text_align("center");
        c.set_line_join("round");
        c.set_font("600 15px Saira, sans-serif");
        // The chosen node's label comes first, then its neighbours'. One that would cover
        // another label or a symbol on every side is left out.
        let mut order: Vec<usize> = (0..nodes).collect();
        order.sort_by_key(|&i| (focus != Some(i), !show[i], !near(i)));
        let side = RADIUS * 2.0;
        let signs = (self.layout.pos.iter()).map(|p| self.to_screen(*p));
        let mut plates: Vec<(f64, f64, f64, f64)> = signs
            .map(|(x, y)| (x - RADIUS, y - RADIUS, side, side))
            .collect();
        for i in order {
            let (x, y) = self.to_screen(self.layout.pos[i]);
            let rows = label(&self.graph.nodes[i].title);
            let wide = |t: &String| c.measure_text(t).map_or(0.0, |m| m.width());
            let w = rows.iter().map(wide).fold(0.0, f64::max) + 20.0;
            let h = rows.len() as f64 * 18.0 + 10.0;
            // Two pixels of overlap still read as separate.
            let clear = |&(left, top): &(f64, f64)| {
                let covers = |p: &(f64, f64, f64, f64)| {
                    left < p.0 + p.2 - 2.0
                        && p.0 < left + w - 2.0
                        && top < p.1 + p.3 - 2.0
                        && p.1 < top + h - 2.0
                };
                let inside =
                    left >= 4.0 && left + w <= width - 4.0 && top >= 4.0 && top + h <= height - 4.0;
                inside && !plates.iter().any(covers)
            };
            // Under the symbol if there is room, then above it, then to either side.
            let gap = RADIUS + 7.0;
            // Near an edge the label slides inwards, but never away from its symbol.
            let slide = (x - w / 2.0).min(width - 4.0 - w).max(4.0);
            let middle = slide.clamp(x - w, x);
            let under = (middle, y + gap);
            let places = [
                under,
                (middle, y - gap - h),
                (x + gap, y - h / 2.0),
                (x - gap - w, y - h / 2.0),
            ];
            let free = places.into_iter().find(clear);
            // The chosen label is always drawn, moved up if the bottom edge would cut it.
            let kept = (middle, under.1.min(height - 4.0 - h));
            let Some((left, top)) = free.or((focus == Some(i)).then_some(kept)) else {
                continue;
            };
            plates.push((left, top, w, h));
            c.set_global_alpha(self.shades[i]);
            c.begin_path();
            let _ = c.round_rect_with_f64(left, top, w, h, 6.0);
            let on = focus == Some(i);
            c.set_fill_style_str(if on { "#0a3f93" } else { plate });
            c.fill();
            c.set_stroke_style_str(line);
            c.set_line_width(1.0);
            c.stroke();
            c.set_fill_style_str(if on { "#ffffff" } else { ink });
            for (row, text) in rows.iter().enumerate() {
                let _ = c.fill_text(text, left + w / 2.0, top + 19.0 + row as f64 * 18.0);
            }
        }
        for (i, n) in self.graph.nodes.iter().enumerate() {
            let (x, y) = self.to_screen(self.layout.pos[i]);
            let size = RADIUS / 12.0 * if focus == Some(i) { 1.25 } else { 1.0 };
            c.set_global_alpha(self.shades[i]);
            c.save();
            let _ = c.translate(x, y);
            let _ = c.scale(size, size);
            let _ = c.translate(-12.0, -12.0);
            c.set_line_width(1.8);
            for (path, fill, stroke) in symbol(n.kind) {
                if let Ok(path) = Path2d::new_with_path_string(path) {
                    c.set_fill_style_str(fill);
                    c.fill_with_path_2d(&path);
                    c.set_stroke_style_str(stroke);
                    c.stroke_with_path(&path);
                }
            }
            c.restore();
        }
        c.set_global_alpha(1.0);
        fading
    }
}

/// Move a value part of the way to its goal. Returns true until it arrives.
fn glide(value: &mut f64, goal: f64, now: bool, close: f64) -> bool {
    if now || (goal - *value).abs() < close {
        *value = goal;
        return false;
    }
    *value += (goal - *value) * 0.2;
    true
}

/// The sign for a kind of node, as paths on a 24-unit square with a fill and a line colour.
/// The map and the index both draw from here.
fn symbol(kind: Kind) -> Vec<(&'static str, &'static str, &'static str)> {
    const SIGN: &str = "M7 1h10a6 6 0 0 1 6 6v10a6 6 0 0 1-6 6H7a6 6 0 0 1-6-6V7a6 6 0 0 1 6-6z";
    const PAGE: &str = "M7.5 5.5h5.5L16.5 9v9.5h-9z";
    const BLUE: &str = "#0a4cae";
    const NAVY: &str = "#0a2a5c";
    const NONE: &str = "transparent";
    match kind {
        Kind::Paper => vec![
            (SIGN, BLUE, "#ffffff"),
            (PAGE, "#ffffff", NONE),
            ("M9.8 12h4.4M9.8 15h4.4", NONE, BLUE),
        ],
        Kind::Unread => vec![(SIGN, "#ffffff", BLUE), (PAGE, NONE, BLUE)],
        // Two linked rings, as in the logo.
        Kind::Concept => vec![
            (SIGN, "#8be3f5", NAVY),
            (
                "M5 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0M11 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0",
                NONE,
                NAVY,
            ),
        ],
        Kind::Found => vec![(SIGN, "#d9effb", BLUE), ("M12 7v10M7 12h10", NONE, BLUE)],
        // A block: something to build.
        Kind::Idea => vec![
            ("M12 1l9.5 5.5v11L12 23l-9.5-5.5v-11z", "#b9e92c", NAVY),
            ("M2.5 6.5L12 12l9.5-5.5M12 12v11", NONE, NAVY),
        ],
    }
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

/// The same sign a kind has on the map, for the index.
pub fn mark(kind: Kind) -> impl IntoView {
    let paths = symbol(kind).into_iter();
    let paths = paths.map(|(d, fill, stroke)| view! { <path d=d fill=fill stroke=stroke /> });
    view! { <svg class="mark" viewBox="0 0 24 24" aria-hidden="true">{paths.collect_view()}</svg> }
}

/// Every kind, in reading order, with its heading in the index.
pub const KINDS: [(Kind, &str); 5] = [
    (Kind::Paper, "Study notes"),
    (Kind::Unread, "To read"),
    (Kind::Concept, "Concepts"),
    (Kind::Idea, "Ideas"),
    (Kind::Found, "Suggested"),
];

#[component]
pub fn Map(
    /// Kept by the app, so positions survive a visit to the front page.
    scene: StoredValue<Scene, LocalStorage>,
    graph: RwSignal<Graph>,
    chosen: RwSignal<String>,
    search: RwSignal<String>,
    topic: RwSignal<String>,
    /// The entry being pointed at in the index.
    hint: RwSignal<String>,
    /// Set off by the Fit map button.
    refit: RwSignal<()>,
) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    let tip = RwSignal::new(None::<(f64, f64, String)>);

    Effect::new(move || {
        let g = graph.get();
        if scene.with_value(|s| s.graph != g) {
            scene.update_value(|old| *old = Scene::new(g).keeping(old));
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
    Effect::new(move || {
        let id = hint.get();
        scene.update_value(|s| s.hint = s.graph.nodes.iter().position(|n| n.id == id));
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
    Effect::new(move || {
        refit.track();
        scene.update_value(|s| s.auto = true);
        animate(scene, canvas, chosen, search, topic);
    });
    view! {
        <canvas node_ref=canvas role="img" aria-label="Map of papers, concepts and ideas. The index beside it lists the same entries."
            on:pointerdown=pressed on:pointermove=moved on:pointerup=released on:pointercancel=cancelled on:pointerleave=left on:wheel=zoomed on:dblclick=move |_| refit.notify() />
        {move || tip.get().map(|(x, y, why)| view! { <div class="tip" style:left=format!("min({x}px, calc(100% - 320px))") style:top=format!("{}px", y + 14.0)>{why}</div> })}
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
            moving |= s.fit(w, h, still);
        }
        let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        ctx.clear_rect(0.0, 0.0, w, h);
        let show = matches(&s.graph, &search.get_untracked(), &topic.get_untracked());
        s.draw(&ctx, &chosen.get_untracked(), &show, (w, h), still) || moving
    });
    if moving == Some(true) {
        animate(scene, canvas, chosen, search, topic);
    }
}
