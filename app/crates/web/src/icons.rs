//! The logo and the toolbar icons, drawn on a 20-unit grid with one line width.

use leptos::prelude::*;

pub const SIDEBAR: &str = "M3 4h14v12H3zM8 4v12";
pub const MINUS: &str = "M4 10h12";
pub const PLUS: &str = "M4 10h12M10 4v12";
pub const WIDTH: &str = "M3 4v12M17 4v12M6 10h8M8.5 7.5L6 10l2.5 2.5M11.5 7.5L14 10l-2.5 2.5";
pub const PRINT: &str = "M6 7V3h8v4M6 14H3V7h14v7h-3M6 11.5h8V17H6z";
pub const SAVE: &str = "M10 3v9M6 8.5l4 4 4-4M4 16.5h12";
pub const FIT: &str = "M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4";
pub const PAUSE: &str = "M7 4v12M13 4v12";
pub const PLAY: &str = "M6 4l10 6-10 6z";
pub const PEN: &str = "M4 16l1-4L14 3l3 3-9 9zM12 5l3 3";
pub const BIN: &str = "M4 6h12M8 6V3.5h4V6M6 6l.7 11h6.6L14 6";
pub const NEXT: &str = "M7 4l6 6-6 6";
pub const CLOSE: &str = "M5 5l10 10M15 5L5 15";

pub fn icon(path: &'static str) -> impl IntoView {
    view! { <svg class="icon" viewBox="0 0 20 20" aria-hidden="true"><path d=path /></svg> }
}

/// Two linked rings on a stem: a tree whose crown is a yoke.
pub fn logo() -> impl IntoView {
    view! {
        <svg class="logo" viewBox="2 2 28 28" aria-hidden="true">
            <path class="stem" d="M16 18.6V29M16 25.4C18.8 25.4 20.6 23.9 21.2 21.6" />
            <path class="ring" d="M17.46 9.34A7 7 0 1 1 13.65 5.1" />
            <path class="ring two" d="M14.54 13.66A7 7 0 1 1 18.35 17.9" />
        </svg>
    }
}

/// Three road-sign arrows in a row.
pub fn chevrons() -> impl IntoView {
    let one = "h9l9 11-9 11h-9l9-11z";
    let all = ["M0 1", "M18 1", "M36 1"].map(|from| view! { <path d=format!("{from}{one}") /> });
    view! { <svg class="chevrons" viewBox="0 0 54 24" aria-hidden="true">{all.collect_view()}</svg> }
}
