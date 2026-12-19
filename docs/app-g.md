# Appendix G · Checking the implementation

## Test components and integration separately

Construct an evaluator oracle with tiny hand-labeled cases, a parent-selector test with a fixed draw sequence, and an end-to-end trace with only a few generations. For a grammar of terminals 0 and 1 and binary addition, a depth-one enumeration gives six trees: two terminals and four ordered additions. Assert observed output counts against the known tree set before exploring larger runs.

## Include generalization in reporting

An exhaustive two-switch truth table can prove exact agreement on that finite domain; three points on a real line cannot establish function equality everywhere. Report both the tests and their quantified domains.

**Check:** A change preserves all best-case scores across five runs. Is the search necessarily unchanged? **Answer:** No. It may choose different programs, evaluate a different number of candidates, or have different failure rates.
