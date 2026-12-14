# Maintaining the documentation

Run these commands from the repository root. Install the same mdBook version
used by the documentation workflow:

```sh
cargo +stable install mdbook --version 0.5.4 --locked
```

The recipes require just 1.54.0 or newer. Unstable recipe caching is enabled
in the justfile. The Plotting chapter uses the `mdbook-typst-math`
preprocessor (tested with 0.4.0). Build the book or preview it locally:

```sh
just build-docs
just serve-docs
```

Both commands prepare `docs/theme/favicon.svg` from `assets/logo.svg` for mdBook
to use as the site's favicon. Just caches this copy until the logo changes or
the copied file is removed; the book build and preview server always run.
The copied file and `.justcache/` are ignored by Git. The Pages workflow copies
the logo before building.

The generated site is written to `docs/book/` and is ignored by Git. Edit pages
in `docs/src/` and register new chapters in `docs/src/SUMMARY.md`.
The existing `run.d2` and `run.svg` files remain development diagrams outside
the book source.

## Maintaining Inside Phase

[Inside Phase](src/inside-phase/index.md) is the book's guide to the codebase.
Follow the [pairing process](../AGENTS.md#pairing-on-code) for every coding
task. Revise the guide during each step, including when review changes how
the algorithm should be explained. A reader should be able to predict what
the code will do, locate the implementation and check their prediction.

1. Read the existing explanation and its tests. Update the relevant chapter
   in place. For a new topic, add a page under `docs/src/inside-phase/`, nest
   it in [SUMMARY.md](src/SUMMARY.md) and link it from the guide.
2. Start with a concrete problem. Work through an example, connect it to the
   Rust types and functions, and explain the trade-offs and failure cases.
   Give diagrams text equivalents. Describe what each check can establish.
3. Write a continuous account in your own words. Fold corrections and useful
   alternatives into the explanation. Keep prompts, personal feedback, project
   status logs and local machine paths out of the published book.
4. Reconcile examples, figures, source links and any description of what is
   still provisional with the current code. Use short Rust excerpts and mark
   fragments that rely on crate-private context with `rust,ignore`.
5. Run `just build-docs` from the repository root. Check the generated chapter
   under `docs/book/inside-phase/`, its navigation and links, and diagram
   legibility in light and dark themes. Show the revised pages at review.

### Drawing diagrams

Keep each diagram in [figures/inside-phase/](figures/inside-phase/). Import
the [shared Typst helpers](figures/inside-phase.typ) for page dimensions,
colours, labels and marks. Use one geometry for both palettes. Label the
points or distinguish them by shape so the explanation survives greyscale.

After changing a diagram, the helpers or [Phase's palette](../assets/palette.typ),
regenerate the SVGs from the repository root with Typst (tested with 0.15.1).

```sh
just build-doc-figures
just build-docs
```

Keep both generated SVGs in [the book source](src/inside-phase/figures/)
alongside the change to their Typst source. Ordinary book builds copy the
SVGs directly. The figure recipe uses Typst's bundled fonts and needs no
additional packages.

Follow the [sampling chapter](src/inside-phase/sampling.md) for the HTML.
Give the wrapper one descriptive `aria-label` and leave both image alt
attributes empty. The [stylesheet](css/inside-phase.css) follows the
selected mdBook theme. Light and Rust use the light SVG. Coal, Navy and
Ayu use the dark SVG. With JavaScript disabled the system preference
applies. Print uses the light SVG. Check the theme picker and print preview
after a change.

## GitHub Pages

In the repository's **Settings → Pages → Build and deployment**, select
**GitHub Actions** as the source. Push these files to `main` to build and deploy
the book, or run **Documentation** manually from the Actions tab.
Pull requests targeting `main` build the book without deploying it.

The workflow uses the official GitHub Pages configuration, artifact, and
deployment actions; no `gh-pages` branch is needed. Once deployed, the book is
available at <https://TimeTravelPenguin.github.io/phase/>.

If the repository is renamed or moved, update the URLs and `site-url` in
`docs/book.toml`. Keep the mdBook version here and in the workflow in sync.
