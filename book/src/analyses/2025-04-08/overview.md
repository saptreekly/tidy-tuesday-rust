# 2025-04-08: Emergency Department Wait Times

**Dataset:** [TidyTuesday 2025-04-08](https://github.com/rfordatascience/tidytuesday/tree/main/data/2025/2025-04-08) · CMS Timely and Effective Care by state

State-level hospital quality scores from Medicare.gov. I focused on emergency department performance, especially median time in the ED before leaving (**measure OP_18b**, in minutes; lower is better).

## Questions

| # | Question | Write-up |
| --- | --- | --- |
| 1 | Which states have the longest emergency room wait times? | [Which states wait longest?](./state-wait-times.md) |
| 2 | How do ED measures compare within the Emergency Department category? | [ED measures compared](./ed-measures.md) |

## Headline numbers

| Metric | Value |
| --- | ---: |
| National median (OP_18b) | 154 min |
| Psychiatric ED stay (OP_18c) | 254 min |
| Shortest state median | ND, 110 min |
| Longest state median | DC, 310 min |
| Rows analyzed | 1,077 of 1,232 |

Most states cluster between **125 and 175 minutes**, but DC and Puerto Rico sit far above that band. [Conclusions](./conclusions.md) pulls the threads together; [data & methods](./methods.md) covers filters and chart definitions.

> **Note:** Descriptive analysis only. I am not claiming any single factor *causes* longer waits.
