# Maintaining the documentation

Run these commands from the repository root. Install the same mdBook version
used by the documentation workflow:

```sh
cargo +stable install mdbook --version 0.5.4 --locked
```

The recipes require just 1.54.0 or newer. Unstable recipe caching is enabled
in the justfile. Build the book or preview it locally:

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
