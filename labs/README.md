# Bounded tree crossover and regression

```sh
python3 labs/trees.py
rustc --edition=2021 -D warnings labs/trees.rs -o /tmp/koza-trees
/tmp/koza-trees
```

Each prefix tree contains only binary addition and multiplication and leaves x, 1, and 2. The interpreter accepts only internally generated trees; it does not execute candidate programs as host code. Depth zero has three leaves, depth one has 21 trees, and depth two has 885 trees. One directed crossover takes a selected donor subtree and replaces a selected subtree of the first tree. The tests enumerate every ordered depth-one pair and every position pair, including replacing the entire tree and copying just a leaf. A separate reverse traversal constructs polynomial coefficients and checks the point evaluator at five distinct inputs. For the exhaustive depth-two regression exercise we also check that every exact fit has polynomial coefficients matching x²+x. 

This is an exact finite baseline and a test of variation, not an evolutionary run and not a claim about broader search performance. A later experiment could compare fixed-budget tournament selection with uniform sampling while reusing this exact oracle.
