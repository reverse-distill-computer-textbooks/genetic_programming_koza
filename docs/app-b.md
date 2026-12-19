# Appendix B · Problem adapters for a common search engine

The domain-specific layer supplies a grammar, a case generator, an evaluator, and a score. Keeping that layer out of the population engine makes experiments comparable and testable.

## B.1 · Fit an expression to examples

Use arithmetic operators with defined behavior over the entire domain. Fit a toy target $2x-3$ on $x\in\{-2,0,2\}$. The candidate $x-3$ has absolute error $2+0+2=4$; do not confuse the aggregate with mean error. Reserve new inputs for checking generalization and record any output clamps as part of the domain.

## B.2 · Score a Boolean rule against a truth table

A small finite input domain lets you use every row rather than estimate accuracy. For a fresh example, let the output be true iff exactly one of three switches is on. Constant false gets five rows correct; that is a baseline, not a successful exact learner. Compare the full truth table, and add a size tiebreaker only if small equivalent trees are desirable.

## B.3 · Plan moves in a toy state machine

Use a token on a five-cell line as a harmless analogue for discrete policy experiments. A controller sees its cell and a target and chooses left, right, or stay. Reset state for each start, clamp moves at boundaries, stop at a six-step ceiling, and score time-to-target with a penalty for a missed deadline. Separate the tree evaluation budget from the episode duration.

**Check:** Why can two adapters use the same selection rule on different objectives? **Answer:** Selection consumes the adapter's declared scores. It does not need the world state or even the units of the raw measurements.
