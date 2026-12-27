# statechart-core — nested states, guards, and analysis before runtime

Hierarchical state machines in the Harel/XState style: states nest, events bubble from leaf to ancestors, guards and actions run over a context map, and `analyse()` reports unreachable and dead states statically — the two bugs statecharts are bought to prevent.

Status: 0.1.0, MIT, zero dependencies, `#![forbid(unsafe_code)]`. Not yet on
crates.io at first push; the publish sequencer enqueues it and the manifest
version will match the registry when it lands. GitHub is canonical meanwhile.

## Why this exists (the negative space)
XState owns this in JS; crates.io `statechart` has been dead since 2017 (13.9k dl) and `hsmc` is a compile-time macro niche. Rust's typestate crates solve a different problem (states as types, one machine per type). A runtime-interpreted chart you can load, analyse, and log was missing.

## API guide
`add_state(name, parent)`, `set_initial`, `add_transition(Transition::new(..).guard(..).action(..))`, `start()`, `send(event) -> bool`, `active_path()`, `analyse() -> {unreachable, dead}`.

Run the proving ground: `cargo run --example proving` — deterministic numbers,
identical (to printed precision) on aarch64 and x86_64; see
`docs/PROVING-GROUND.md` for the measured verdict.

## Honest limitations
No parallel (orthogonal) regions, no history states, no SCXML import, no timed transitions — v0.1 is the hierarchical core with analysis. Guards are opaque closures, so analysis ignores them (a state reachable only through a false guard still counts reachable; stated, not hidden).

## Near-miss routing — when NOT to use this
Need compile-time state safety for one fixed machine? Typestate / `hsmc`. Need workflow durability/replay? An event-sourced runtime (`dst-core` for deterministic testing of it).

## Goes with
`dst-core` (test the machine deterministically), `invariant-ledger` (actions that move money), `deadband-primitive` (events worth sending), `reactive-cells` (UI state sibling).

## Help improve
Issues and PRs welcome, especially: a failing case with numbers, a sharper
theorem statement, or a fixture from your domain. If a claim in this README
does not reproduce, that is a bug in the README or the code — say which.

## References
Harel, Statecharts (1987); W3C SCXML; XState (Khourshid). Scouting: TRENDING-SCOUT #22.
