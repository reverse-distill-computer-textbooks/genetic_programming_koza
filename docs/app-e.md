# Appendix E · A focused tree interpreter

## Restrict the evaluation boundary

Parse candidate terms into data and handle a fixed set of legal nodes. For a toy interpreter with literals, a variable, addition and conditional, define each rule explicitly; a conditional evaluates only the selected branch. That matters even with arithmetic: a bounded interpreter can reject an oversized inactive subtree during validation, yet should not incorrectly count it against the runtime step budget.

## Test semantics before measuring speed

Compare with a straightforward interpreter on a fully enumerable tiny grammar, including very small step budgets and illegal input. Use a cutoff to report exhaustion, not a made-up numeric answer.

**Check:** Why not call the host language evaluator on every candidate string? **Answer:** It weakens experimental control and can give candidate programs operations outside the intended grammar.
