# DRYAD app: design

**DRYAD: Digital Repository for Yoked Annotations and Documents**
*Discover · Read · Yoke · Annotate · Develop*

Status: approved 1 January 2027. Step 1 is done and step 2, highlighting and writing, is built. Items marked **(call)** were chosen by the agent and can be changed.

## Why

Notes in separate files do not show how one paper relates to another, or which ideas came from it. Dryad should show the owner's knowledge as a graph, open any note from it, and let them mark it up like paper. The goal is to learn well and find things to build or propose in 2027.

## Goals

1. See papers, concepts and ideas as a connected graph.
2. Click a node to open its study note, with figures and equations.
3. Highlight text, write notes and draw on a note, and find them there next time.
4. Keep everything as plain files in this repo, so nothing depends on the app.

## Non-goals for now

Accounts, editing from a phone, cloud sync, several users, built-in AI, and editing the original PDFs.

## What would make it a failure

- A highlight or sentence is lost or attached to the wrong text without warning.
- The graph looks impressive but does not say why two things connect.
- Maintaining the app takes more time than reading.

## Approaches

| | For | Against |
|---|---|---|
| A. TypeScript + Svelte | ready-made graph and highlighting libraries | does not teach Rust |
| **B. Rust + WebAssembly (chosen by the owner)** | one language throughout, strong types, real Rust experience | graph view, highlighting and drawing are our own code, so it is slower to build |
| C. Blood | the owner was curious about it | pre-alpha, days old |

Consequence of B: we write the graph view and highlighter ourselves, and keep each one small. Browsers still need a thin layer of generated JavaScript to start WebAssembly. We write none by hand.

## What it looks like

The artwork and the work are kept apart. The front page is a poster, and the library has no scenery behind the text.

- **Front page:** a blue sky with a globe, clouds, wind turbines and a library building, inside a white frame. Each road sign opens the library at that topic. The picture carries no information, so it can be changed freely.
- **Library:** a blue panel of topics, an index of every entry, and the map, all visible together.
- **Index:** each row turns into a road sign when pointed at, and the map lights up the same entry. It also serves keyboard and screen-reader users.
- **Map:** a blue sign with a page is a paper with a note, a white one is a paper to read, and a green block is an idea to build. A pale sign with a plus is a suggested paper. The index headings show the same symbols.
- **Study note:** opens as a PDF viewer with page pictures, page number, zoom, print and download. A switch shows the same note as text, with the quiz and equations.
- **My notes:** a panel beside the page lists its highlights and notes in reading order. Selecting text offers three labels: Important, Question and To build. Each has its own colour and is also named in words.
- **Idea:** opens in place of the index, so the map stays visible beside it.
- **Motion:** the plane, clouds and turbines move slowly on the front page only. They stop when paused, and for people who ask their system for less motion.

Hovering a line on the map shows the reason for the connection. Selecting a node fades everything not connected to it.

## Architecture

```
Markdown + annotation files in the repo
        │  read / safe write
  Rust server (Axum), this laptop only
        │  JSON
  Rust in the browser (Leptos, WebAssembly)
```

Code lives in `app/`, as three Rust crates **(call)**:

| Crate | Job |
|---|---|
| `core` | read notes, build the graph, match highlights to text. No browser or network code, so it is easy to test |
| `server` | serve the app, read and save files, ask OpenAlex for connected papers |
| `web` | graph, reader, highlighter and drawing |

Libraries **(call)**: Leptos 0.8 and Trunk for the web part, Axum for the server, pulldown-cmark for Markdown, pulldown-latex for equations. Raw HTML in notes is escaped except for the quiz tags, so no cleaning library is needed. All are released versions. The graph layout is our own small force simulation drawn on a canvas.

## Data

Existing files stay the source of truth. There is no database.

| In the graph | Comes from |
|---|---|
| Papers with a note | `papers/*.md` |
| Papers not read yet | entries in `README.md` without a note |
| Concepts | `concepts/*.md` |
| Ideas | numbered sections in `ideas.md` |
| Suggested papers | OpenAlex, until the page is reloaded |
| Connections | links in ideas and concepts, with the sentence after the link as the reason |

The first design had a separate `yokes.toml` for reasons. It was dropped because `ideas.md` already gives a reason beside every link.

Highlights, notes and drawings go in `annotations/`, in one file per page such as `annotations/papers/agent-undo.json`, using the W3C Web Annotation model. Each highlight stores the quoted text and up to 60 characters on each side. It stores no position, because the PDF pages and the text view of one note break their lines differently. The same highlight therefore appears in both.

**When a note changes,** the app looks for the quote again using the surrounding words. If there is no single clear match, the highlight moves to a "Text not found" list in the panel, with its note. It is never deleted or guessed.

Drawings are strokes attached to a section. The reading column has a fixed width so they stay aligned **(call)**.

## Safety

- The server accepts connections only from this laptop, and rejects requests that come from other websites. Saving also requires that the request comes from Dryad's own page.
- It can write only to `annotations/` and the "In my own words" section of a note.
- Saving writes a temporary file, then swaps it in. If the file changed on disk meanwhile, the app shows both versions instead of overwriting, and the owner picks one. A damaged file is reported and left as it is.
- HTML inside notes is cleaned before display.
- PDF pages are made only for notes that exist, so the address cannot be used to open another file.
- Searching for connected papers is the only time the app uses the internet, and only when the button is pressed. It sends the paper's arXiv number and OpenAlex's own numbers for the paper and its sources. Notes, highlights and names are never sent.
- The app never runs git. Commits stay a separate, deliberate step.
- **Annotations are private.** `annotations/` is ignored by git, so it stays on this laptop and GitHub does not back it up. The app says so beside the save status.

## Academic standards

- **W3C Web Annotation** for highlights and notes.
- **BibTeX:** one `references.bib` covering every paper, with a copy button in the reader.
- **PRISMA:** a search log for any literature review that leads to a thesis.
- **FAIR:** stable names, open formats, stated licences, and a `CITATION.cff` file.

## Build order

Each step is usable by itself and is approved before the next one starts.

1. **Graph and reader.** Done when every paper and idea appears, clicking one opens it, and the agent undo note shows its figures and equations correctly.
2. **Highlight and write.** Done when highlights survive a restart and an edit elsewhere in the note, and an edited quote lands in "Text not found".
3. **Draw.** Done when strokes survive a restart and stay aligned after resizing the window.
4. **Read-only public site.** The same app without saving, on GitHub Pages.

### Added to step 1: find connected papers

Built on 1 January 2027, after the owner approved it. A button on each paper asks [OpenAlex](https://openalex.org) for papers that cite it and papers published since 2022 that use the same sources.

- **Order:** papers that cite this one or share at least three sources come first. Within that group, sharing more sources ranks higher, and a long reference list counts against a paper so that surveys do not always win. At most eight are shown.
- **Reason:** each suggestion says why it is there, such as "Shares 13 of its 63 sources".
- **Keeping one:** suggestions disappear when the page is reloaded. To keep one, the owner copies its entry and pastes it into `README.md`. The app does not write it.
- **Limits:** it works only for papers with an arXiv link that OpenAlex already lists. A shared source shows a related topic, not a good paper.

OpenAlex was chosen after a trial with the security note. Its citation data put two studies of AI assistants and security APIs first, each sharing 13 of the 63 sources. Its own "related" list shared at most 4, and Semantic Scholar's first five suggestions were general web security papers.

Later ideas, not planned: spaced quiz review, reading suggestions, and trying Blood for the graph layout.

## Testing

- `core`: automated tests written first, run against the real notes in this repo.
- `server`: tests for blocked paths, requests from other sites, and files changed during a save.
- `web`: a browser check of each "done when" line above, with screenshots.
- Speed target: smooth movement with 500 nodes. The repo has 11 today.

## Needs before starting

- Install Rust and Trunk. The C++ build tools are already here.
- About 42 GB is free on the disk, and Rust build folders can grow to several GB. They stay out of git.

## Risks

- **Rust has a learning curve.** Each step ends with a plain-language walkthrough, so the owner can explain the code.
- **Highlighting is the hardest part.** It gets its own step and the most tests.
- **Few papers means a small graph.** Reading more papers matters more than more features.
