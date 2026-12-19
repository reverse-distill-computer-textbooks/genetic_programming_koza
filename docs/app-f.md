# Appendix F · Simplifying expression trees

## Require a valid rewrite model

A post-processing editor makes learned expressions smaller by applying local rewrites. Over mathematical integers, adding zero is an identity. But an expression that manipulates a finite runtime budget may time out before simplification and succeed afterwards: compare numerical semantics and execution-cost semantics separately.

## Keep a before-and-after record

For the tree $((x+0)+2)+0$, two zero-eliminations retain $x+2$. Store the raw tree as well as the edited one. On a finite domain check every input; on an unbounded domain reason from sound rewrite rules and test implementation corner cases.

**Check:** Can testing five inputs prove a rewrite correct over all integers? **Answer:** No; it can find counterexamples but cannot replace a general argument.
