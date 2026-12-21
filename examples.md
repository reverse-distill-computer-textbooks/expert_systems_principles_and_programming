# Python and Rust agenda lab

## Match, order, fire

Imagine an inspection fixture with four facts: a tray has arrived (bit 0), it needs a visual check (bit 1), its lot record is present (bit 2), and it is ready for review (bit 3). Starting from arrival, two rules activate. The record rule has the higher priority; a third rule needs both derived conditions. The fourth adds an already-known arrival, so the trace still terminates. The expected trace is rule indices 1, 0, 2, 3. It is a teaching scenario, not a production release policy.

Run from the repository root:

```sh
python3 examples/agenda.py
rustc --edition=2021 -D warnings examples/agenda.rs -o /tmp/experts-agenda
/tmp/experts-agenda
```

Expected output in each language: `agenda=1,0,2,3; closure fixtures=4096`.

- [Python source](examples/agenda.py)
- [Rust source](examples/agenda.rs)

## Independent oracle

For every three-rule system in the fixture family, try all seed fact sets. Enumerate all supersets of each seed that satisfy the implications, then intersect them. The closure must equal that intersection; reversing the rules must not change it. Trace order can change, because ties follow rule order. This is exhaustive over the stated family, not a proof of a full rule system.

This lab uses only finite ground facts, positive antecedents, monotone insertions, and one firing per rule. It does not implement variables, negative matches, retractions, side effects, CLIPS refraction by matched tuple, or incremental Rete. Those distinctions matter: when facts can be removed, a previously eligible action can become stale.
