# Which states wait longest?

**Measure:** OP_18b · median minutes in the ED before leaving · lower is better

I ranked all 52 states and territories, then pulled the **10 longest** and **10 shortest** medians. Bars above the national median (**154 min**) are red; below are green.

![Longest and shortest states by ED wait time](assets/charts/state-wait-times.svg)

## Standouts

| | State | Median | vs national |
| --- | --- | ---: | ---: |
| Longest | DC | 310 min | +156 min |
| | PR | 302 min | +148 min |
| | MD | 251 min | +97 min |
| Shortest | ND | 110 min | −44 min |
| | SD | 113 min | −41 min |
| | NE | 114 min | −40 min |

DC and Puerto Rico sit more than **double** the national median. North Dakota and neighbors land near **110–120 minutes**, roughly 40–45 minutes faster than the middle of the pack.

## Distribution

Most states cluster between **125 and 175 minutes**. The histogram below shows where the bulk of states fall; the long right tail is what pulls the headline rankings.

![Distribution of state-level OP_18b medians](assets/charts/state-wait-spread.svg)

**How I read it:** waits are not normally distributed. A handful of eastern states and territories stretch the tail while a group of Plains states anchors the lower end. That bimodal feel matters more than any single ranking table.

## Caveats

- Footnotes 25 and 26: some averages include VA or DoD hospitals.
- DC and PR are small jurisdictions with different hospital counts than full states.
- OP_18b is one ED metric; see [ED measures](./ed-measures.md) for psychiatric waits and left-without-being-seen rates.

[Next: ED measures →](./ed-measures.md)
