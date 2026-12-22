# The web site of SG

[sg-lang.org](https://sg-lang.org) is built from this folder by [`plain/`](plain/README.md) (choice 2081): plain
pages made from Markdown by one script, with a page for each word of the language, its manual page, and the
wildcat logo. How to build and check it is in [`plain/README.md`](plain/README.md).

- **What goes on the site** (choice [2316](../design/decisions/2026-11-29.md#site-for-developers)): what a
  developer using SG needs: what a thing is, how to write it, what it does, examples, errors, limits, costs. The
  reasons of the design, choice and slice numbers, the history of the project and its process stay in the
  repository (`design/`, `interpreter/docs/`); a page says what is, not how it came to be. What was measured is in
  the repository's `benchmarks/` alone (choice [4058](../design/decisions/2026-12-22.md#the-numbers-in-the-repository-alone)):
  the menu leads there, and no page of the site gives a time or a ratio against another language.
- `docs/` holds the pages: `learn/` (install, the tour, the book), `library/`, `about/` (why SG, and the
  community: the mailing list, Discussions and where each kind of question goes) and `status.md`. A page of
  `library/` is a module of the library in the index `sg help` reads, unless its front matter says `guide: true`:
  a page that shows how the parts go together.
  `learn/for-rust.md` is made from `design/06-rust-to-sg.md` by `scripts/sync-docs.mjs` before every build: change
  that file, not the copy. It is the repository's full record, so the copy leaves out the numbers of choices and slices,
  and what lies between `<!-- site: leave out -->` and `<!-- site: end -->`: whole paragraphs, lists or tables
  with each marker on a line of its own, or a part of one line (a sentence, a part of a table's cell) with both
  markers on that line.
- `words/` holds one page for each word, sign, type and command that has a page of its own.
- Every ```` ```sg ```` block on a page of `docs/` is a whole program or a file of one, and `scripts/check-examples.mjs` runs it
  with `sg` (`npm run check` in `plain/` runs it first): the ```` ```text ```` block after it is what it prints.
  ```` ```sg error ```` must be refused, and ```` ```sg test ```` runs its tests. A program of several files is a
  block for each, its path in `title` (```` ```sg title="shop/orders/routes.sg" ````): the folder its first name
  gives is run as `sg shop` once its last file on the page is written, and the ```` ```text ```` after that file is
  what it prints. The program in the repository's
  root README is held to the same rules. A slice that changes what a page shows changes the page in the same
  commit. The job `site` of `.github/workflows/linux.yml` runs `npm run check` on every push to `main`, with the
  `sg` of that commit; Cloudflare Pages only builds the site.

The Docusaurus site that published sg-lang.org until 27 November 2026 (choices
[1383-1390](../design/decisions/2026-11-19.md#slice-121)) was taken out of the repository on 28 November 2026
(choice [2263](../design/decisions/2026-11-28.md#docusaurus-taken-out)); the history keeps it.
