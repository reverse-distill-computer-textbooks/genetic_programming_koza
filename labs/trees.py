"""A tiny prefix-tree regression lab. Only arithmetic on supplied integers."""
OPS = "+*"
LEAVES = "x12"


def trees(depth):
    if depth == 0:
        return list(LEAVES)
    sub = trees(depth - 1)
    return sorted([*LEAVES, *(op + a + b for op in OPS for a in sub for b in sub)])


def run(t, x, i=0):
    c = t[i]
    if c not in OPS:
        return (x if c == "x" else int(c)), i + 1
    a, j = run(t, x, i + 1)
    b, end = run(t, x, j)
    return (a + b if c == "+" else a * b), end


def stop(t, start):
    need = 1
    while need:
        need += 1 if t[start] in OPS else -1
        start += 1
    return start


def cross(a, i, b, j):
    return a[:i] + b[j:stop(b, j)] + a[stop(a, i):]


def oracle(t):
    # Independently interpret right-to-left into polynomials, not point values.
    stack = []
    for c in reversed(t):
        p = [0] * max(2, len(t))
        if c in OPS:
            a, b = stack.pop(), stack.pop()
            if c == "+":
                p = [u + v for u, v in zip(a, b)]
            else:
                for i, u in enumerate(a):
                    for j, v in enumerate(b[:len(p)-i]):
                        p[i+j] += u*v
        else:
            p[int(c == "x")] = 1 if c == "x" else int(c)
        stack.append(p)
    assert len(stack) == 1
    return stack[0]


def main():
    fits = range(-2, 3)
    chosen = []
    for t in trees(2):
        pred = [run(t, x)[0] for x in fits]
        p = oracle(t)
        assert pred == [sum(c*x**i for i, c in enumerate(p)) for x in fits]
        if pred == [x*x+x for x in fits]:
            assert p[:3] == [0, 1, 1] and not any(p[3:])
            chosen.append(t)
    cross_checks = 0
    for a in trees(1):
        for b in trees(1):
            for i in range(len(a)):
                for j in range(len(b)):
                    c = cross(a, i, b, j)
                    p = oracle(c)
                    for x in fits:
                        v, end = run(c, x)
                        assert end == len(c)
                        assert v == sum(k*x**n for n, k in enumerate(p))
                    cross_checks += 1
    print(f"depth-2 candidates: {len(trees(2))}; exact matches: {len(chosen)}; first: {chosen[0]}")
    print(f"crossover fixtures: {cross_checks}; checked inputs per fixture: {len(fits)}")


if __name__ == "__main__":
    main()
