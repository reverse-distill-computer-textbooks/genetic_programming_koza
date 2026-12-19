# Appendix J · Reading function signatures

The body on printed p. 789 identifies this appendix as the function list. It records arity and points readers to the function definitions in context.

## Arity is only the beginning

A function's arity tells you the required child count. For interpretation and variation, also specify child and result types, protected or partial behavior, evaluation order, and any state effects. For instance, a conditional with signature $(\mathrm{Bool},\mathrm{Int},\mathrm{Int})\to\mathrm{Int}$ has three children, but visits only one integer branch at runtime.

**Check:** Does replacing a two-child node with any other two-child node preserve validity? **Answer:** No. Operand types and result type must match the context, and preservation of tree validity says nothing about preservation of behavior.
