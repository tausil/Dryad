# Dryad app

Shows the papers and ideas in this repo as a map. Click a study note to read its PDF pages, or switch to plain text. Highlight what matters and write beside it. It runs only on your laptop.

## Start it

```
cd app/crates/web
trunk build --release
cd ../..
cargo run --release -p dryad-server
```

Then open http://127.0.0.1:4747 and choose a road sign, or go straight to http://127.0.0.1:4747/#map. Press Ctrl+C to stop.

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
- Escape closes the note. In a text box, the first press only leaves the box. The logo leads back to the front page.

## Highlighting and writing

1. Select words on a page or in the text view.
2. Choose **Important**, **Question** or **To build**, or press 1, 2 or 3. Part of a word counts as the whole word.
3. Write in the note that opens. It saves by itself, and the panel says when it has.

Click a highlight to open its note. **My notes** lists everything on the page and can also hold a note on the whole page. Ideas can be marked too.

- **Where it goes:** `annotations/`, which git ignores. Your highlights stay private, and GitHub does not back them up, so copy that folder somewhere safe now and then.
- **In my own words** is different. It is saved in the study note itself and becomes public when you commit it. Build the PDF again to see it on the pages.
- **If the note is edited,** each highlight is found again by its words. One whose words changed moves to "Text not found" and keeps its note.
- **If two tabs change the same note,** both versions are shown and you choose.
- **If saving fails,** your text stays in Dryad and a message says so, even after you close the note. Keep the browser tab open, start the server again, and open the note to save it.

## Find connected papers

1. Open a paper and choose **Links**. A paper without a note shows the button straight away.
2. Press **Find connected papers**. Up to eight suggestions join the map, each with its reason.
3. Open a suggestion to read the paper or copy its entry for `README.md`. Suggestions you do not add are gone after a reload.

This needs the internet. It sends the paper's public identifiers to [OpenAlex](https://openalex.org), and nothing from your notes. No account or key is needed, but there is a free daily limit.

## How it fits together

| Folder | Job |
|---|---|
| `crates/core` | reads the Markdown, builds the graph, places the nodes, makes safe HTML, finds the words in a PDF, finds each highlight again |
| `crates/server` | sends notes, figures and PDF pages to the browser, on this laptop only, saves highlights and notes, and asks OpenAlex for connected papers |
| `crates/web` | the front page, index, map and reader, compiled to WebAssembly |

The artwork on the front page is drawn by `crates/web/scene.py`. Run it after changing it, and it rewrites `scene.html`.

## Where the graph comes from

| You see | It comes from |
|---|---|
| Paper | an entry in `README.md`, filled in once it links a study note |
| Idea | a numbered section in `ideas.md` |
| Concept | a file in `concepts/` |
| Suggested paper | a search of OpenAlex |
| Line, and its reason | a link in an idea or concept. The reason is the text after a label such as `(Read).`, or the whole line if there is no label |

## Check it

```
cargo test -p dryad-core -p dryad-server
cargo clippy --all-targets -- -D warnings
```

To try something without touching your own notes, copy `README.md`, `ideas.md` and `papers/` elsewhere and start the server with `DRYAD_REPO` set to that folder.
