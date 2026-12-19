# Appendix C · The reusable search kernel

## Give the kernel one job

The kernel creates and evolves populations; it should not know which polynomial or discrete task it is solving. Pass a typed grammar and an evaluator to it. Within a generation, evaluate the old population, select parent indices, produce new trees into a separate buffer, and only then replace the old population. Mutating a selected parent in place silently changes later draws.

## Follow the fitness accounting

Record generated candidates and evaluation calls separately. A duplicate may use a cached evaluation only when the grammar, case set, interpreter semantics and raw fitness objective are unchanged. For example, in a population of four with one repeated tree, you can have four candidate instances but three distinct evaluator calls.

**Check:** Why test the kernel with a deterministic tiny grammar? **Answer:** Enumerating its trees makes invalid offspring and mistaken evaluator accounting easy to expose independently of convergence.
