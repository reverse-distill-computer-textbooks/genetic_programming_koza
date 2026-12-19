# Appendix A · Running and inspecting experiments

A human-facing experiment interface should make a run inspectable without changing what gets measured. Treat the editable setup, current progress, and final record as distinct objects. Store the frozen setup before producing the initial population; otherwise a comparison may accidentally mix two configurations.

## A small experiment console

For a toy polynomial search, offer a configuration preview, a progress display (generation, number evaluated, best validation score), and a result view that prints the best tree without evaluating it again. Sample plots at predictable boundaries. An observer should not consume from the random stream that drives selection and variation.

**Check:** If disabling the graph changes the generated population under the same seed, should you trust the graph as a passive observer? **Answer:** No. Find whether it consumed random values, reordered parallel results, or changed the stopping condition.
