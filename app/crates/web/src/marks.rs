//! Highlights and notes on the open page: finding, painting, writing and saving them.

use crate::icons::{self, icon};
use dryad_core::marks::{Change, Label, Mark, Text};
use gloo_net::http::Request;
use js_sys::{Array, Function, Reflect};
use leptos::{ev, prelude::*, task::spawn_local, wasm_bindgen::JsCast, wasm_bindgen::JsValue};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};
use web_sys::{Element, Node, Range, ScrollIntoViewOptions, ScrollLogicalPosition};

/// How long to wait after a key before saving.
const PAUSE: Duration = Duration::from_millis(500);

/// One page's marks and the owner's words: as shown now, and as last saved. Saving works out
/// the difference, so it can carry on by itself after the page is closed.
#[derive(Default)]
struct Book {
    page: String,
    now: RefCell<Vec<Mark>>,
    disk: RefCell<Vec<Mark>>,
    /// `None` when the page has no such section.
    words: RefCell<Option<String>>,
    words_disk: RefCell<String>,
    busy: Cell<bool>,
    /// Changed in another tab too, with the version saved there. Left alone until the person
    /// picks one.
    held: RefCell<Vec<(String, Other)>>,
    /// The panel showing this page last. A save reports there, even one begun before the page
    /// was closed and opened again.
    desk: Cell<Option<Desk>>,
}

thread_local! {
    /// Closed pages with something not saved yet. Opening the page again continues from here.
    static LEFT: RefCell<Vec<Rc<Book>>> = RefCell::default();
}

/// Ask before the browser closes while a closed note still has unsaved words.
pub fn guard() {
    window_event_listener(ev::beforeunload, |e| {
        if LEFT.with_borrow(|all| all.iter().any(|b| b.unsaved())) {
            e.prevent_default();
        }
    });
}

/// Stands for the owner's words in `held`.
const WORDS: &str = "words";

impl Book {
    fn next(&self) -> Option<Change> {
        let (now, disk, held) = (self.now.borrow(), self.disk.borrow(), self.held.borrow());
        let free = |m: &&Mark| !held.iter().any(|(id, _)| *id == m.id);
        let same = |all: &[Mark], id: &str| all.iter().find(|m| m.id == id).cloned();
        let edited = now.iter().filter(free).find_map(|m| {
            let was = same(&disk, &m.id);
            let now = Some(m.clone());
            (was != now).then_some(Change { was, now })
        });
        edited.or_else(|| {
            let gone = |m: &&Mark| same(&now, &m.id).is_none();
            let was = disk.iter().filter(free).find(gone)?.clone();
            Some(Change {
                was: Some(was),
                now: None,
            })
        })
    }

    fn new_words(&self) -> Option<(String, String)> {
        let now = self.words.borrow().clone()?.trim().to_string();
        let was = self.words_disk.borrow().clone();
        (now != was && !self.held.borrow().iter().any(|(id, _)| id == WORDS)).then_some((was, now))
    }

    fn unsaved(&self) -> bool {
        !self.held.borrow().is_empty() || self.next().is_some() || self.new_words().is_some()
    }
}

#[derive(Clone, PartialEq)]
enum Save {
    Ready,
    Saving,
    Saved,
    /// Waiting for the person to pick a version.
    Choose,
    Failed(String),
}

/// What another tab saved meanwhile.
#[derive(Clone, PartialEq)]
enum Other {
    Mark(Option<Mark>),
    Words(String),
}

#[derive(Clone, Copy)]
pub struct Desk {
    book: StoredValue<Rc<Book>, LocalStorage>,
    pub marks: RwSignal<Vec<Mark>>,
    words: RwSignal<Option<String>>,
    /// The page can be marked, and what was saved has been read.
    pub ready: RwSignal<bool>,
    pub open: RwSignal<bool>,
    /// Where each mark was found, as character positions in the page.
    spots: RwSignal<Vec<(String, usize)>>,
    ranges: StoredValue<Vec<(String, Range)>, LocalStorage>,
    /// The mark being looked at.
    at: RwSignal<String>,
    /// A selection waiting for a label, and where to show the choices.
    pub pick: RwSignal<Option<(f64, f64, Mark)>>,
    gone: RwSignal<Option<Mark>>,
    save: RwSignal<Save>,
    clash: RwSignal<Vec<(String, Other)>>,
    can_paint: RwSignal<bool>,
    /// Closed pages whose last save did not work. Shown by the app itself.
    stuck: RwSignal<Vec<String>>,
}

impl Desk {
    pub fn new(stuck: RwSignal<Vec<String>>) -> Self {
        let desk = Self {
            book: StoredValue::new_local(Rc::default()),
            marks: RwSignal::new(vec![]),
            words: RwSignal::new(None),
            ready: RwSignal::new(false),
            open: RwSignal::new(false),
            spots: RwSignal::new(vec![]),
            ranges: StoredValue::new_local(vec![]),
            at: RwSignal::new(String::new()),
            pick: RwSignal::new(None),
            gone: RwSignal::new(None),
            save: RwSignal::new(Save::Ready),
            clash: RwSignal::new(vec![]),
            can_paint: RwSignal::new(true),
            stuck,
        };
        let leaving = window_event_listener(ev::beforeunload, move |e| {
            let book = desk.book.get_value();
            if book.unsaved() {
                e.prevent_default();
                desk.sync(book); // without waiting for the pause
            }
        });
        on_cleanup(move || {
            leaving.remove();
            if let Some(book) = desk.book.try_get_value() {
                desk.leave(book);
            }
        });
        desk
    }

    /// Find and paint the marks again when the page's text or the marked words change.
    pub fn follow(self, page: impl Fn() + 'static) {
        // Typing a note does not move any highlight.
        let quotes = Memo::new(move |_| {
            let plain = |m: &Mark| Mark {
                note: String::new(),
                ..m.clone()
            };
            self.marks
                .with(|all| all.iter().map(plain).collect::<Vec<_>>())
        });
        Effect::new(move || {
            page();
            // Read, not only tracked: a memo nobody reads never notices new marks.
            quotes.with(|_| ());
            self.at.track();
            request_animation_frame(move || self.place());
        });
    }

    /// Save what is left of a page that is being closed, and keep it until that worked.
    fn leave(self, book: Rc<Book>) {
        if book.unsaved() {
            LEFT.with_borrow_mut(|all| all.push(book.clone()));
            self.sync(book.clone());
            if !book.busy.get() {
                self.stuck.update(|all| all.push(book.page.clone()));
            }
        }
    }

    pub fn load(self, page: &str) {
        self.leave(self.book.get_value());
        let left = LEFT.with_borrow_mut(|all| {
            let place = all.iter().position(|b| b.page == page)?;
            Some(all.remove(place))
        });
        self.stuck.update(|all| all.retain(|p| p != page));
        let again = left.is_some();
        let book = left.unwrap_or_else(|| {
            Rc::new(Book {
                page: page.into(),
                ..Default::default()
            })
        });
        book.desk.set(Some(self));
        self.book.set_value(book.clone());
        self.marks.set(vec![]);
        self.words.set(None);
        self.ready.set(false);
        self.at.set(String::new());
        self.pick.set(None);
        self.gone.set(None);
        self.save.set(Save::Ready);
        self.clash.set(vec![]);
        if page.is_empty() || page.contains("://") {
            return;
        }
        if again {
            self.save.set(Save::Saving);
            self.marks.set(book.now.borrow().clone());
            self.words.set(book.words.borrow().clone());
            self.ready.set(true);
            self.open.set(true);
            self.sync(book);
            return;
        }
        spawn_local(async move {
            let marks = Request::get(&format!("/api/marks/{}", book.page))
                .send()
                .await;
            let all: Vec<Mark> = match marks {
                Ok(r) if r.ok() => r.json().await.unwrap_or_default(),
                Ok(r) if r.status() == 500 => {
                    let why = r.text().await.unwrap_or_default();
                    if self.shows(&book) {
                        self.save.set(Save::Failed(why));
                    }
                    return;
                }
                _ => return,
            };
            let mut words = None;
            if book.page.starts_with("papers/")
                && let Ok(r) = Request::get(&format!("/api/words/{}", book.page))
                    .send()
                    .await
                && r.ok()
            {
                words = r.json::<String>().await.ok();
            }
            if self.shows(&book) {
                *book.disk.borrow_mut() = all.clone();
                *book.now.borrow_mut() = all.clone();
                *book.words_disk.borrow_mut() = words.clone().unwrap_or_default();
                *book.words.borrow_mut() = words.clone();
                self.marks.set(all);
                self.words.set(words);
                self.ready.set(true);
            }
        });
    }

    /// Why this page's marks could not be opened.
    pub fn trouble(self) -> Option<String> {
        match self.save.get() {
            Save::Failed(why) if !self.ready.get() => Some(why),
            _ => None,
        }
    }

    fn shows(self, book: &Rc<Book>) -> bool {
        self.book.try_with_value(|b| Rc::ptr_eq(b, book)) == Some(true)
    }

    /// Change the marks on screen now, and save shortly after.
    fn edit(self, change: impl FnOnce(&mut Vec<Mark>)) {
        let book = self.book.get_value();
        change(&mut book.now.borrow_mut());
        self.marks.set(book.now.borrow().clone());
        self.later(book);
    }

    fn later(self, book: Rc<Book>) {
        // "Saved" must never stand beside words that are not.
        if !matches!(self.save.get_untracked(), Save::Failed(_)) {
            self.save.set(Save::Saving);
        }
        set_timeout(move || self.sync(book), PAUSE);
    }

    /// Save every difference, one at a time. A failure keeps the text and is shown.
    fn sync(self, book: Rc<Book>) {
        if book.busy.get() {
            return; // the save under way takes this change too
        }
        if book.next().is_none() && book.new_words().is_none() {
            // Typed and taken back, or waiting for a choice: there is nothing to send.
            if self.shows(&book) && self.save.get_untracked() != Save::Ready || book.unsaved() {
                self.finish(&book, Ok(()));
            }
            return;
        }
        book.busy.set(true);
        if self.shows(&book) {
            self.save.set(Save::Saving);
        }
        spawn_local(async move {
            let result = Self::send_all(&book).await;
            book.busy.set(false);
            book.desk.get().unwrap_or(self).finish(&book, result);
        });
    }

    /// Say how saving went: in the panel, or above the library once the page is closed.
    fn finish(self, book: &Rc<Book>, result: Result<(), String>) {
        if self.shows(book) {
            let held = book.held.borrow().clone();
            self.save.set(match result {
                Err(why) => Save::Failed(why),
                Ok(()) if held.is_empty() => Save::Saved,
                Ok(()) => Save::Choose,
            });
            if !held.is_empty() {
                self.open.set(true);
            }
            self.clash.set(held);
            return;
        }
        let waiting = LEFT.with_borrow(|all| all.iter().any(|b| Rc::ptr_eq(b, book)));
        if waiting && book.unsaved() {
            self.stuck.update(|all| {
                if !all.contains(&book.page) {
                    all.push(book.page.clone());
                }
            });
        } else if waiting {
            LEFT.with_borrow_mut(|all| all.retain(|b| !Rc::ptr_eq(b, book)));
            self.stuck.update(|all| all.retain(|p| *p != book.page));
        }
    }

    async fn send_all(book: &Rc<Book>) -> Result<(), String> {
        let hold = |id: String, other| book.held.borrow_mut().push((id, other));
        loop {
            if let Some(change) = book.next() {
                let url = format!("/api/marks/{}", book.page);
                let id = change
                    .was
                    .as_ref()
                    .or(change.now.as_ref())
                    .map(|m| m.id.clone());
                match put::<_, Option<Mark>>(&url, &change).await? {
                    None => drop(change.apply(&mut book.disk.borrow_mut())),
                    Some(other) => hold(id.unwrap_or_default(), Other::Mark(other)),
                }
            } else if let Some(change) = book.new_words() {
                let url = format!("/api/words/{}", book.page);
                match put::<_, String>(&url, &change).await? {
                    None => *book.words_disk.borrow_mut() = change.1,
                    Some(other) => hold(WORDS.into(), Other::Words(other)),
                }
            } else {
                return Ok(());
            }
        }
    }

    /// Continue from the version saved elsewhere, with either text on top of it.
    fn settle(self, id: &str, keep_mine: bool) {
        let book = self.book.get_value();
        let found = book.held.borrow().iter().find(|(i, _)| i == id).cloned();
        let Some((_, other)) = found else {
            return;
        };
        let put = |all: &RefCell<Vec<Mark>>, mark: &Option<Mark>| {
            let mut all = all.borrow_mut();
            let place = all.iter().position(|m| m.id == id);
            match (place, mark) {
                (Some(i), Some(m)) => all[i] = m.clone(),
                (Some(i), None) => drop(all.remove(i)),
                (None, Some(m)) => all.push(m.clone()),
                (None, None) => {}
            }
        };
        match &other {
            Other::Mark(mark) => {
                put(&book.disk, mark);
                if !keep_mine {
                    put(&book.now, mark);
                    self.marks.set(book.now.borrow().clone());
                }
            }
            Other::Words(words) => {
                *book.words_disk.borrow_mut() = words.clone();
                if !keep_mine {
                    *book.words.borrow_mut() = Some(words.clone());
                    self.words.set(Some(words.clone()));
                }
            }
        }
        book.held.borrow_mut().retain(|(i, _)| i != id);
        self.clash.set(book.held.borrow().clone());
        self.sync(book);
    }

    fn place(self) {
        let Some(marks) = self.marks.try_get_untracked() else {
            return;
        };
        let page = Page::read();
        let text = Text::new(&page.text);
        let mut found = vec![];
        for m in &marks {
            if let Some((a, b)) = text.find(m)
                && let Some(range) = page.range(a, b)
            {
                found.push((m, a, range));
            }
        }
        let at = self.at.get_untracked();
        let mut done = true;
        for label in Label::ALL {
            let these = found.iter().filter(|(m, ..)| m.label == label);
            done &= paint(class(label), these.map(|(.., r)| r)).is_some();
        }
        let chosen = found.iter().filter(|(m, ..)| m.id == at);
        paint("chosen", chosen.map(|(.., r)| r));
        self.can_paint.set(done);
        let spots: Vec<_> = found.iter().map(|(m, a, _)| (m.id.clone(), *a)).collect();
        let ranges = found
            .into_iter()
            .map(|(m, _, r)| (m.id.clone(), r))
            .collect();
        self.ranges.set_value(ranges);
        if self.spots.with_untracked(|s| *s != spots) {
            self.spots.set(spots);
        }
    }

    /// After the mouse is let go: offer labels for a selection, or open the mark clicked on.
    pub fn released(self, e: &ev::PointerEvent) {
        let (x, y) = (e.client_x() as f64, e.client_y() as f64);
        // The browser updates the selection just after this event.
        set_timeout(
            move || {
                if self.pick.try_get_untracked().is_none() {
                    return; // the note was closed meanwhile
                }
                self.selected();
                if self.pick.with_untracked(Option::is_some) {
                    return;
                }
                let hit = |r: &Range| {
                    let all = r.get_client_rects();
                    let all = all
                        .into_iter()
                        .flat_map(|a| (0..a.length()).filter_map(move |i| a.item(i)));
                    all.into_iter()
                        .any(|r| r.left() <= x && x <= r.right() && r.top() <= y && y <= r.bottom())
                };
                let id = self.ranges.with_value(|all| {
                    all.iter()
                        .rev()
                        .find(|(_, r)| hit(r))
                        .map(|(id, _)| id.clone())
                });
                if let Some(id) = id {
                    self.open.set(true);
                    self.at.set(id);
                }
            },
            Duration::ZERO,
        );
    }

    pub fn selected(self) {
        let pick = || {
            let chosen = window().get_selection().ok()??;
            if chosen.is_collapsed() || !self.ready.get_untracked() {
                return None;
            }
            let range = chosen.get_range_at(0).ok()?;
            let page = Page::read();
            let (a, b) = page.selected(&range)?;
            let mark = Text::new(&page.text).mark(a, b)?;
            let end = range.get_bounding_client_rect();
            Some((end.left() + end.width() / 2.0, end.bottom(), mark))
        };
        let pick = pick();
        if self.pick.with_untracked(|p| *p != pick) {
            self.pick.set(pick);
        }
    }

    /// 1, 2 and 3 choose a label, so selecting with the keyboard needs no mouse.
    pub fn key(self, e: &ev::KeyboardEvent) {
        let typing = e.target().and_then(|t| t.dyn_into::<Element>().ok());
        let typing = typing.is_some_and(|t| t.matches("input, textarea, select") == Ok(true));
        if typing || e.ctrl_key() || e.alt_key() || e.meta_key() {
            return;
        }
        let label = Label::ALL.into_iter().zip(["1", "2", "3"]);
        let label = label.into_iter().find(|(_, k)| *k == e.key());
        if let (Some((label, _)), Some((.., mark))) = (label, self.pick.get_untracked()) {
            e.prevent_default();
            self.add(Mark { label, ..mark });
        }
    }

    fn add(self, mark: Mark) {
        let now = js_sys::Date::new_0();
        let chance = (js_sys::Math::random() * 1e9) as u64;
        let id = format!("urn:dryad:{}-{chance:x}", now.get_time() as u64);
        let created = now.to_iso_string().into();
        let note = mark.quote.is_empty();
        self.edit(|all| {
            all.push(Mark {
                id: id.clone(),
                created,
                ..mark
            })
        });
        self.pick.set(None);
        if let Ok(Some(s)) = window().get_selection() {
            let _ = s.remove_all_ranges();
        }
        // On a narrow screen the notes would cover the page being read.
        let wide = window().inner_width().ok().and_then(|w| w.as_f64());
        if note || wide.is_some_and(|w| w > 1100.0) {
            self.open.set(true);
        }
        self.at.set(id);
    }

    fn remove(self, id: &str) {
        let mark = self
            .marks
            .with_untracked(|all| all.iter().find(|m| m.id == id).cloned());
        self.edit(|all| all.retain(|m| m.id != id));
        self.gone.set(mark);
    }

    /// Bring a mark's words into view.
    fn show(self, id: &str) {
        self.at.set(id.into());
        let start = self.ranges.with_value(|all| {
            let found = all.iter().find(|(i, _)| i == id);
            found.and_then(|(_, r)| r.start_container().ok()?.parent_element())
        });
        if let Some(e) = start {
            let middle = ScrollIntoViewOptions::new();
            middle.set_block(ScrollLogicalPosition::Center);
            e.scroll_into_view_with_scroll_into_view_options(&middle);
        }
    }
}

/// Send a change. `Ok(Some(_))` is the version another tab saved first.
async fn put<T: serde::Serialize, O: serde::de::DeserializeOwned>(
    url: &str,
    change: &T,
) -> Result<Option<O>, String> {
    let lost = || {
        "The Dryad server did not answer, so this is not saved yet. Keep this page open and start the server.".to_string()
    };
    // A server that never answers must not look like a save still under way.
    let limit = web_sys::AbortSignal::timeout_with_u32(10_000);
    let request = Request::put(url).abort_signal(Some(&limit));
    let request = request.json(change).map_err(|_| lost())?;
    let reply = request.send().await.map_err(|_| lost())?;
    match reply.status() {
        204 => Ok(None),
        409 => reply.json().await.map(Some).map_err(|_| lost()),
        500 => Err(reply.text().await.unwrap_or_else(|_| lost())),
        _ => Err(
            "The server refused this change, so it is not saved. Reload after copying your text."
                .into(),
        ),
    }
}

/// The text on screen, and the piece of it in each text node.
#[derive(Default)]
struct Page {
    text: String,
    /// Each node, where it starts, and how many characters it holds.
    nodes: Vec<(Node, usize, usize)>,
}

impl Page {
    fn read() -> Self {
        let mut page = Self::default();
        let root = document().query_selector(".reader .pages, .reader article");
        let Some(root) = root.ok().flatten() else {
            return page;
        };
        const TEXT: u32 = 4;
        let Ok(walk) = document().create_tree_walker_with_what_to_show(&root, TEXT) else {
            return page;
        };
        let mut from = 0;
        while let Ok(Some(node)) = walk.next_node() {
            let text = node.node_value().unwrap_or_default();
            let count = text.chars().count();
            page.text += &text;
            page.nodes.push((node, from, count));
            from += count;
            // Nodes stand for separate lines, or for words of one line with a space between.
            if !text.ends_with(' ') {
                page.text.push('\n');
                from += 1;
            }
        }
        page
    }

    fn range(&self, a: usize, b: usize) -> Option<Range> {
        let holds = |at: usize| {
            self.nodes
                .iter()
                .find(|(_, from, n)| (*from..from + n).contains(&at))
        };
        let (first, last) = (holds(a)?, holds(b - 1)?);
        let range = document().create_range().ok()?;
        range
            .set_start(&first.0, units(&first.0, a - first.1))
            .ok()?;
        range.set_end(&last.0, units(&last.0, b - last.1)).ok()?;
        Some(range)
    }

    /// The part of a selection that lies in the page, as character positions.
    fn selected(&self, range: &Range) -> Option<(usize, usize)> {
        let edge = |node: Option<Node>,
                    offset: Option<u32>,
                    (here, from, count): &(Node, usize, usize),
                    whole| {
            match (node, offset) {
                (Some(n), Some(o)) if n == *here => from + chars(here, o).min(*count),
                _ => whole,
            }
        };
        let inside = |(n, ..): &&(Node, usize, usize)| range.intersects_node(n).unwrap_or(false);
        let first = self.nodes.iter().find(inside)?;
        let last = self.nodes.iter().rev().find(inside)?;
        let start = edge(
            range.start_container().ok(),
            range.start_offset().ok(),
            first,
            first.1,
        );
        let end = edge(
            range.end_container().ok(),
            range.end_offset().ok(),
            last,
            last.1 + last.2,
        );
        (start < end).then_some((start, end))
    }
}

/// The browser counts in UTF-16 units, the rest of Dryad in characters.
fn units(node: &Node, chars: usize) -> u32 {
    let text = node.node_value().unwrap_or_default();
    text.chars().take(chars).map(|c| c.len_utf16() as u32).sum()
}

fn chars(node: &Node, units: u32) -> usize {
    let text = node.node_value().unwrap_or_default();
    let mut left = units;
    let fits = |c: &char| {
        let size = c.len_utf16() as u32;
        let fits = left >= size;
        left = left.saturating_sub(size);
        fits
    };
    text.chars().take_while(fits).count()
}

/// Colour ranges without touching the page itself. `None` if the browser cannot do it.
fn paint<'a>(name: &str, ranges: impl Iterator<Item = &'a Range>) -> Option<()> {
    let get = |from: &JsValue, name: &str| {
        let value = Reflect::get(from, &name.into()).ok()?;
        (!value.is_undefined()).then_some(value)
    };
    let all = get(&get(&window().into(), "CSS")?, "highlights")?;
    let make: Function = get(&window().into(), "Highlight")?.dyn_into().ok()?;
    let ranges: Array = ranges.collect();
    let colour = Reflect::construct(&make, &ranges).ok()?;
    let set: Function = get(&all, "set")?.dyn_into().ok()?;
    set.call2(&all, &name.into(), &colour).ok().map(|_| ())
}

fn class(label: Label) -> &'static str {
    match label {
        Label::Important => "important",
        Label::Question => "question",
        Label::Build => "build",
    }
}

/// The three labels, shown beside selected text.
#[component]
pub fn Picker(desk: Desk) -> impl IntoView {
    let choices = move || {
        desk.pick.get().map(|(x, y, mark)| {
            let one = |(label, key): (Label, u8)| {
                let mark = Mark { label, ..mark.clone() };
                view! { <button on:click=move |_| desk.add(mark.clone())><i class=class(label)>{key}</i>{label.name()}</button> }
            };
            view! {
                <div class="picker" role="group" aria-label="Mark the selected text" style:--x=format!("{x:.0}px") style:--y=format!("{y:.0}px")
                    on:mousedown=|e| e.prevent_default()>
                    {Label::ALL.into_iter().zip(1..).map(one).collect_view()}
                </div>
            }
        })
    };
    let said = move || {
        let shown = desk.pick.with(Option::is_some);
        shown.then_some("Press 1 for Important, 2 for Question or 3 for To build.")
    };
    view! { {choices}<p class="said" role="status">{said}</p> }
}

/// Everything marked and written on this page.
#[component]
pub fn Panel(desk: Desk) -> impl IntoView {
    // In reading order, with what could not be found kept apart.
    let ids = move |want: u8| {
        let spots = desk.spots.get();
        let spot = |id: &str| spots.iter().find(|(i, _)| i == id).map(|(_, at)| *at);
        let mut all: Vec<(usize, String)> = desk.marks.with(|all| {
            let kind = |m: &&Mark| match (m.quote.is_empty(), spot(&m.id)) {
                (true, _) => want == 0,
                (_, Some(_)) => want == 1,
                _ => want == 2,
            };
            all.iter()
                .filter(kind)
                .map(|m| (spot(&m.id).unwrap_or(0), m.id.clone()))
                .collect()
        });
        all.sort_by_key(|(at, _)| *at);
        all.into_iter().map(|(_, id)| id).collect::<Vec<_>>()
    };
    let cards = move |want: u8| {
        view! { <ul><For each=move || ids(want) key=String::clone let:id><Card desk id /></For></ul> }
    };
    let empty = move || desk.marks.with(Vec::is_empty);
    let lost = Memo::new(move |_| !ids(2).is_empty());
    let status = move || match desk.save.get() {
        Save::Ready => "Notes stay on this laptop. GitHub does not back them up.".to_string(),
        Save::Saving => "Saving".into(),
        Save::Saved => "Saved on this laptop. GitHub does not back it up.".into(),
        Save::Choose => "Choose a version below to finish saving.".into(),
        Save::Failed(why) => why,
    };
    let failed = move || matches!(desk.save.get(), Save::Failed(_));
    let escape = |e: ev::KeyboardEvent| {
        // Escape leaves the text box first. A second press closes the note.
        if e.key() == "Escape"
            && let Some(t) = e
                .target()
                .and_then(|t| t.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
        {
            let _ = t.blur();
        }
    };
    view! {
        <section class="panel" aria-label="My notes" on:keydown=escape>
            <div class="top">
                <h2>"My notes"</h2>
                <button class="tool" aria-label="Hide my notes" title="Hide my notes" on:click=move |_| desk.open.set(false)>{icon(icons::CLOSE)}</button>
            </div>
            <p class="status" class:failed=failed role="status">{status}</p>
            <Show when=failed><button class="plain" on:click=move |_| desk.sync(desk.book.get_value())>"Try saving again"</button></Show>
            <Show when=move || !desk.can_paint.get()><p class="status failed">"This browser cannot colour the page. Your marks are still listed here."</p></Show>
            <Show when=move || desk.gone.get().is_some()>
                <p class="status" role="status">"Deleted. "<button class="plain" on:click=move |_| {
                    if let Some(m) = desk.gone.get_untracked() {
                        desk.gone.set(None);
                        desk.edit(|all| all.push(m));
                    }
                }>"Undo"</button></p>
            </Show>
            <Show when=empty><p>"Select words on the page to highlight them, then write why they matter."</p></Show>
            {cards(0)}
            {cards(1)}
            <Show when=move || lost.get()>
                <h3>"Text not found"</h3>
                <p class="status">"These are safe, but their exact words are not in this view. Try the other view, or the note may have been edited."</p>
                {cards(2)}
            </Show>
            <button class="plain" on:click=move |_| desk.add(Mark::default())>"Write a note on the whole page"</button>
            <Show when=move || desk.words.with(Option::is_some)><Words desk /></Show>
        </section>
    }
}

#[component]
fn Card(desk: Desk, id: String) -> impl IntoView {
    let id = StoredValue::new(id);
    let mark = Memo::new(move |_| {
        let all = desk.marks.read();
        id.with_value(|id| all.iter().find(|m| m.id == *id).cloned())
            .unwrap_or_default()
    });
    let change = move |with: &dyn Fn(&mut Mark)| {
        desk.edit(|all| id.with_value(|id| all.iter_mut().filter(|m| m.id == *id).for_each(with)));
    };
    let card = NodeRef::<leptos::html::Li>::new();
    let on = Memo::new(move |_| id.with_value(|id| desk.at.with(|at| at == id)));
    Effect::new(move || {
        if let (true, Some(card)) = (on.get(), card.get()) {
            request_animation_frame(move || {
                let near = ScrollIntoViewOptions::new();
                near.set_block(ScrollLogicalPosition::Nearest);
                let card: &Element = &card;
                card.scroll_into_view_with_scroll_into_view_options(&near);
                if let Ok(Some(t)) = card.query_selector("textarea")
                    && let Ok(t) = t.dyn_into::<web_sys::HtmlElement>()
                {
                    let _ = t.focus();
                }
            });
        }
    });
    let label = move |e| {
        let name = event_target_value(&e);
        if let Some(label) = Label::ALL.into_iter().find(|l| l.name() == name) {
            change(&|m| m.label = label);
        }
    };
    let options = Label::ALL.map(|l| {
        view! { <option selected=move || mark.get().label == l>{l.name()}</option> }
    });
    let about = move || {
        let quote = mark.get().quote;
        if quote.is_empty() {
            "Note on the whole page".into()
        } else {
            format!("Note on: {quote}")
        }
    };
    view! {
        <li class="card" class:on=on node_ref=card>
            <Show when=move || !mark.get().quote.is_empty()>
                <button class="quote" title="Show on the page" on:click=move |_| id.with_value(|id| desk.show(id))>
                    <span class=move || class(mark.get().label)>{move || mark.get().quote}</span>
                </button>
            </Show>
            <textarea rows="3" placeholder="Write a note" aria-label=about prop:value=move || mark.get().note on:input=move |e| {
                let note = event_target_value(&e);
                change(&|m| m.note.clone_from(&note));
            }></textarea>
            <div class="row-end">
                <Show when=move || !mark.get().quote.is_empty() fallback=|| view! { <span></span> }>
                    <select aria-label="Label" on:change=label>{options.clone().collect_view()}</select>
                </Show>
                // Deleting would hide the two versions before one is picked.
                <Show when=move || !desk.clash.with(|all| id.with_value(|id| all.iter().any(|(i, _)| i == id)))>
                    <button class="tool" aria-label="Delete this note" title="Delete" on:click=move |_| id.with_value(|id| desk.remove(id))>{icon(icons::BIN)}</button>
                </Show>
            </div>
            <Clash desk key=id.get_value() />
        </li>
    }
}

/// The owner's explanation, saved in the study note itself.
#[component]
fn Words(desk: Desk) -> impl IntoView {
    let typed = move |e| {
        let text = event_target_value(&e);
        let book = desk.book.get_value();
        *book.words.borrow_mut() = Some(text.clone());
        desk.words.set(Some(text));
        desk.later(book);
    };
    view! {
        <div class="own">
            <h3 id="own">"In my own words"</h3>
            <p class="status" id="own-help">"Two or three sentences, without looking. This part is saved in the study note itself, so it becomes public when you commit it."</p>
            <textarea rows="6" aria-labelledby="own" aria-describedby="own-help" prop:value=move || desk.words.get().unwrap_or_default() on:input=typed></textarea>
            <Clash desk key=WORDS.to_string() />
        </div>
    }
}

/// Both versions, when another tab or program changed the same text.
#[component]
fn Clash(desk: Desk, key: String) -> impl IntoView {
    let key = StoredValue::new(key);
    let other = move || {
        let found = desk.clash.with(|all| {
            key.with_value(|k| all.iter().find(|(id, _)| id == k).map(|(_, o)| o.clone()))
        })?;
        let text = match found {
            Other::Mark(None) => "It was deleted there.".to_string(),
            Other::Mark(Some(m)) if m.note.is_empty() => {
                format!("{}, with no note.", m.label.name())
            }
            Other::Mark(Some(m)) => format!("{}: {}", m.label.name(), m.note),
            Other::Words(w) if w.is_empty() => "It is empty there.".into(),
            Other::Words(w) => w,
        };
        Some(view! {
            <div class="clash" role="alert">
                <p>"This was also changed somewhere else. Both versions are kept until you choose. The other version:"</p>
                <blockquote>{text}</blockquote>
                <button class="plain" on:click=move |_| key.with_value(|k| desk.settle(k, true))>"Keep mine"</button>
                <button class="plain" on:click=move |_| key.with_value(|k| desk.settle(k, false))>"Replace mine with it"</button>
            </div>
        })
    };
    view! { {other} }
}
