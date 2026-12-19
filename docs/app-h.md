# Appendix H · Spend less evaluation time

## Profile the actual workload

Measure time in generation, evaluation, and reporting before optimizing. Cheap tree generation is irrelevant when long repeated test episodes dominate. Cache immutable subtrees only against the same variable bindings and interpreter semantics. With stateful cases, caching only the printed subtree can be wrong.

## Reduce cost without moving the goalposts

An additive nonnegative loss admits early rejection when accumulated loss already exceeds a known threshold. This can preserve a yes/no improvement decision but loses exact scores for the rejected candidates. Don't use these truncated scores when selection needs their exact ranking.

**Check:** Is scoring every candidate on half the cases necessarily faster at equal reliability? **Answer:** No. Measure the changed false-selection rate, variance, and eventual holdout quality as well as elapsed time.
