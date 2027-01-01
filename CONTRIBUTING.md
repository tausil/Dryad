# Contributing to Dryad

Dryad is one person's knowledge base, but corrections and paper suggestions are welcome.

## Good contributions

- **A mistake in a note:** open an issue with the note, the sentence, and the page of the paper that shows the right answer.
- **A paper suggestion:** open an issue with its title, link, and one sentence on why it belongs here.
- **A fix:** small pull requests are easiest to accept.

Please search existing issues first, and keep one topic per issue.

## Rules for notes

1. Give a page, section, table or figure for every number and key claim.
2. Use your own words. Do not copy abstracts, long passages or figures.
3. Mark opinions as "my take", and write "not stated" when the paper does not say.
4. Do not add PDFs of papers. Link to them.
5. Leave "In my own words" alone. Only the owner writes there.
6. Do not post secrets, personal data, or security findings about live systems.

## Pull requests

1. Work on a branch named `<type>/<short-name>`, such as `docs/fix-agent-undo-table`.
2. Make one change per commit, with a message like `docs(papers): fix page number`.
3. Check that links work and run `git diff --check`.
4. If you changed a note or figure, run `python tools/build_pdf.py papers/<name>.md` and look at the result. It needs MiKTeX and Windows fonts; if you cannot run it, say so.

The owner decides what is merged. By contributing, you agree to share your work under the licences in [LICENSES.md](LICENSES.md).
