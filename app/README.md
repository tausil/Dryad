# Dryad app

Shows the notes in this repo as a graph. Click a node to read its note. It runs only on your laptop.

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

You need [Rust](https://rustup.rs) with the `wasm32-unknown-unknown` target, and [Trunk](https://trunkrs.dev).

## How it fits together

| Folder | Job |
|---|---|
| `crates/core` | reads the Markdown, builds the graph, places the nodes, makes safe HTML |
| `crates/server` | sends notes and figures to the browser, on this laptop only |
| `crates/web` | the graph and reader, compiled to WebAssembly |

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
