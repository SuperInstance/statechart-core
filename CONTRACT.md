# CONTRACT — statechart-core
Agent-facing contract. If behaviour and this file disagree, that is a bug.

## Inputs
States with optional parent, initial child per composite, transitions (event, optional guard/action).
## Outputs
send() handled bool, active leaf/path, transition log, Analysis{unreachable, dead}.
## Invariants (tested)
Event bubbling: ancestor transition fires from leaf. Guard blocks, action mutates context. Orphan reported unreachable; sink reported dead.
## Refusals / errors
Panics if start/send before set_initial/start — programmer error, documented. Unhandled event returns false, state unchanged.
## Determinism
No randomness except caller-seeded; no I/O; no clock. Same inputs, same outputs,
cross-architecture to printed precision.
