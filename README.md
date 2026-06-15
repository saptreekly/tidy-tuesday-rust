# Tidy Tuesday Analyses

My [TidyTuesday](https://github.com/rfordatascience/tidytuesday) write-ups, one section per week, published as a static [mdBook](https://rust-lang.github.io/mdBook/) site on GitHub Pages.

**Live site:** https://saptreekly.github.io/tidy-tuesday-rust/

## Analyses

| Week | Topic |
| --- | --- |
| [2025-04-08](book/src/analyses/2025-04-08/overview.md) | Emergency department wait times by state |

## Site structure

Each week lives under `book/src/analyses/<YYYY-MM-DD>/`:

```
analyses/2025-04-08/
├── week.toml              # Title, dataset, research questions
├── overview.md            # Dataset intro, questions, headline numbers
├── state-wait-times.md    # Finding: state ranking + distribution
├── ed-measures.md         # Finding: OP_18b/18c/22/23 compared
├── conclusions.md         # Takeaways
├── methods.md             # Sources, filters, chart defs
└── assets/charts/
    ├── state-wait-times.svg
    ├── state-wait-spread.svg
    └── ed-measures.svg
```

Matching data and code:

| Path | Purpose |
| --- | --- |
| `data/<week>/` | Vendored TidyTuesday CSV |
| `output/<week>/` | Generated charts and stats (gitignored) |
| `crates/tt-analyze/src/weeks/` | Per-week analysis logic |

## Rebuild locally

```bash
make build-site    # analyze all weeks + copy assets + build book
mdbook serve book  # preview
```

Add a new week: create `book/src/analyses/<week>/` following the template above, add a module under `crates/tt-analyze/src/weeks/`, extend `WEEKS` in the `Makefile` and deploy workflow.

## Deploy

Push to `main` → GitHub Actions builds and publishes to Pages. Set **Settings → Pages → Source: GitHub Actions** and update `site-url` in `book/book.toml` to match your repo name.

## License

Dataset: [TidyTuesday](https://github.com/rfordatascience/tidytuesday) / CMS. Code: MIT.
