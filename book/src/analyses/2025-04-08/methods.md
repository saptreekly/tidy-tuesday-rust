# Data & methods

## Source

TidyTuesday snapshot of CMS **Timely and Effective Care** scores by state. Each row is one state-level score for a quality measure within a clinical category.

## Cleaning

| Rule | Action |
| --- | --- |
| Missing `score` or `"Not Available"` | Excluded |
| `footnote == 5` | Excluded |
| Null `footnote` | Kept |

**Result:** 1,077 of 1,232 rows · 52 states/territories · 6 condition categories

## Charts

| File | What it shows |
| --- | --- |
| `state-wait-times.svg` | Top/bottom 10 states by OP_18b; color vs national median |
| `state-wait-spread.svg` | Histogram of state OP_18b medians (25-min bins) |
| `ed-measures.svg` | National medians for OP_18b, OP_18c, OP_22, OP_23 |

Figures are static SVG generated at build time from `data/2025-04-08/care_state.csv`.
