# Dryad app

Shows the papers and ideas in this repo as a map. Click a study note to read its PDF pages, or switch to plain text. It runs only on your laptop.

## Start it

```
cd app/crates/web
trunk build --release
cd ../..
cargo run --release -p dryad-server
```

Then open http://127.0.0.1:4747. Press Ctrl+C to stop.

- Changed a note? Reload the page.
- Changed the app's code? Run both commands again.
- The first build takes several minutes. Later ones are much faster.

To see a note as pages, build its PDF once with `python tools/build_pdf.py papers/<name>.md`. Without a PDF, the note opens as text.

You need [Rust](https://rustup.rs) with the `wasm32-unknown-unknown` target, and [Trunk](https://trunkrs.dev). The page view also uses `pdftoppm` and `pdftotext` from Poppler, which come with MiKTeX.

## Reading a note

- Arrow keys and Page Down scroll. Type a page number to jump.
- Ctrl and the mouse wheel zoom. The double arrow fits the page to the width of the window.
- Text on the pages can be selected, copied and found with Ctrl+F.
- **Links**, beside the page pictures, lists what the note connects to and why.
- Escape closes the note.

## How it fits together

| Folder | Job |
|---|---|
| `crates/core` | reads the Markdown, builds the graph, places the nodes, makes safe HTML, finds the lines of text in a PDF |
| `crates/server` | sends notes, figures and PDF pages to the browser, on this laptop only |
| `crates/web` | the map and reader, compiled to WebAssembly |

The sky behind the map is drawn by `crates/web/scene.py`. Run it after changing it, and it rewrites `scene.html`.

## Where the graph comes from

| You see | It comes from |
|---|---|
| Paper | an entry in `README.md`, filled in once it links a study note |
| Idea | a numbered section in `ideas.md` |
| Concept | a file in `concepts/` |
| Line, and its reason | a link in an idea or concept. The reason is the text after a label such as `(Read).`, or the whole line if there is no label |

## Check it

```
cargo test -p dryad-core -p dryad-server
cargo clippy --all-targets -- -D warnings
```
