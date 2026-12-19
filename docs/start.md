# Start here

This independent guide follows John R. Koza’s 1992 first edition. A genetic algorithm usually changes an encoding; genetic programming changes the structure of a program. Keep representation, test cases, and search budget separate so you can tell which choice changed the result.

![Replacing an expression subtree](../diagrams/tree.svg)

## Reading path

Read [representations](04.md), [the search procedure](06.md), [symbolic regression](10.md), and [operational choices](25.md). See [edition notes](references.md) for the source used to map section IDs.

## Tree variation lab

The learner builds arithmetic expressions from a tiny grammar. An exhaustive search finds which shallow trees match a five-point target. Separately, a polynomial oracle checks subtree replacement. Neither test is a claim about how quickly evolutionary search discovers a model.

- [Python implementation](../labs/trees.py)
- [Rust implementation](../labs/trees.rs)
- [Running the lab and interpreting results](../labs/README.md)
