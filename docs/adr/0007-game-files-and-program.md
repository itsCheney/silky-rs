# ADR 7: Game files stay out of the repository, and the program is only read

Status: Accepted (2026-12-31).

This records how the project already works at c43dc2d.

## Context

The games belong to their makers, and a player brings their own copy. Some games keep text and tables inside their program file. The behaviour of the engine also has to be learned from the programs.

## Decision

- The runtime never runs the game's program. Where it needs something from the program, it reads the file as data: the text pages of 言の葉舞い散る夏の風鈴 are found this way, for example. Only the trace tools run the original, to compare with it.
- No game files go into the repository: no scripts, sound, programs or dumps, and no pictures other than the screenshots in `docs/screenshots/`.
- Tests use small files made for them, mostly built in code. Tests that need a real game take its folder from an environment variable and return early without it.
- Tables read from a program, such as puzzle texts with their answers and CG lists, may go into the code as data.
- Three related items are also allowed: 同級生 Remake's rules for who is where, lifted into decision graphs (`games/doukyuusei/who_data.rs`), the per-frame movement of its intro petal (`games/doukyuusei/intro_data.rs`), and test cases whose answers came from running the original code in an emulator (`crates/silky-runtime/tests/who_cases.txt`).
- Decompiled code does not go into the repository. What was learned from a program is written down as behaviour.
- Code and comments do not name addresses in a program. The addresses are in the docs, next to the build they belong to, and in the trace specs under `tools/trace/specs/`.

## Consequences

- `cargo test` and CI run without any game, but they skip the tests that need one. Those have to be run by hand.
- An address is only valid for one build. Keeping it with that build in the docs means the code has nothing to go stale.
- A reader of the code has to open the game's page to find where a behaviour was read.
- A table in the source belongs to the build it was read from. Another build of the game gets the same table unless someone checks it.
