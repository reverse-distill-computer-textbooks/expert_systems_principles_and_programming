"""Tiny grounded, positive production engine, not a CLIPS emulator."""
from dataclasses import dataclass


@dataclass(frozen=True)
class Rule:
    needs: int
    adds: int
    priority: int


def run(rules, facts):
    fired = set()
    trace = []
    while True:
        ready = [
            i for i, r in enumerate(rules)
            if i not in fired and facts & r.needs == r.needs
        ]
        if not ready:
            return facts, trace
        i = min(ready, key=lambda i: (-rules[i].priority, i))
        trace.append(i)
        fired.add(i)
        facts |= rules[i].adds


def least_model(rules, seed, n):
    models = (
        state for state in range(1 << n)
        if state & seed == seed and all(
            state & r.needs != r.needs or state & r.adds == r.adds
            for r in rules
        )
    )
    common = (1 << n) - 1
    for state in models:
        common &= state
    return common


def main():
    rules = (Rule(1, 2, 0), Rule(1, 4, 5), Rule(6, 8, 0), Rule(8, 1, 9))
    assert run(rules, 1) == (15, [1, 0, 2, 3])
    assert run(rules, 0) == (0, [])
    count = 0
    for a in range(8):
        for b in range(8):
            for c in range(8):
                rules = (Rule(a, 1, 0), Rule(b, 2, 1), Rule(c, 4, -1))
                for seed in range(8):
                    facts, trace = run(rules, seed)
                    assert facts == least_model(rules, seed, 3)
                    assert facts == run(rules[::-1], seed)[0]
                    assert len(trace) == len(set(trace))
                    count += 1
    print(f"agenda=1,0,2,3; closure fixtures={count}")


if __name__ == "__main__":
    main()
