# Appendix D · Experiments that can be reproduced

A research kernel becomes a usable experiment system when its outputs explain how they were obtained.

## D.1 · Results on disk

Record one structured row per generation: best raw loss, median loss, and evaluation count. Include the run identifier and case set identifier so a later join cannot mix unrelated traces.

## D.2 · Parameter ingestion

Reject invalid values before seeding the run. For instance, a negative maximum depth is an input error, while a depth of zero is valid only if the grammar has usable terminals.

## D.3 · Making progress visible

Plot best-so-far and median score separately. A flat best curve and improving median can coexist; progress in much of the population need not create a new record.

## D.4 · Interactive inspection

Inspect copies or immutable snapshots. Pause at generation boundaries, rather than letting a viewer see a half-built population that cannot be replayed.

## D.5 · A known-answer reference

Score a hand-written tree with known output on every case before testing search. If the reference cannot achieve its expected score, fix the evaluator or the fixture before tuning operators.

## D.6 · Independent subruns

For restart experiments, derive and record a distinct seed per run. Compare the distribution of outcomes for the same total budget, not just the luckiest restart.

## D.7 · Append-only history

Keep a durable summary of configurations and outcomes even if bulky traces expire. Store completion separately from a partial-run record so failure is not mistaken for a low score.

## D.8 · Monitoring randomness and health

Log seed, generator identity and state or draw count at checkpoints. Track repeated-genotype and rejection rates; an apparent randomizer fault may be a grammar that has only one legal tree.

## D.9 · Resume without changing the run

A restart checkpoint needs the ordered population, generation, search-state counters and random state. Compare a resumed run with an uninterrupted control before relying on archived snapshots.

## D.10 · Run batches

Expand parameters into an explicit grid, assign every configuration the same seed set, and preserve all outcomes. Keep the process budget fixed when comparing settings.

## D.11 · Representing populations

Use immutable trees plus per-individual score metadata. Shared subtrees reduce storage but entail distinct ownership of evaluator caches where environments differ.

## D.12 · Handle failures by type

An overflowing expression can receive a documented penalty; a malformed test table should abort as an invalid experiment. Silently equating the two can make an entire run look valid.

## D.13 · Representation and numerical precision

Keep expected integer results exact when possible. If using floats, decide how NaNs affect ordering and apply the same comparison rule on each platform.

## D.14 · Support for equation tasks

Reduce deterministic equation scoring to computing residuals across a fixed input set. For $y=2x+1$, evaluate residual at several independent inputs; exact agreement at $x=0$ alone only fixes the intercept.

## D.15 · Tools for regression testing

Use fixtures for grammar validation, evaluator semantics, and one-generation behavior. Include a deliberately invalid subtree insertion and verify it is rejected rather than repaired silently.

## D.16 · Adding capabilities cleanly

Add optional inspectors behind stable interfaces. Verify that toggling an observer leaves the offspring trace and evaluation count unchanged with identical inputs.

**Check:** Is saving the best tree and seed enough to resume? **Answer:** No. A precise continuation also needs the rest of the population, the generator state, and the counters that influence future behavior.
