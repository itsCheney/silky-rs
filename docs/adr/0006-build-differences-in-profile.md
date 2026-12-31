# ADR 6: Differences between engine builds go in `Profile`

Status: Accepted (2026-12-31).

This records how the code already works at c43dc2d.

## Context

Each game links its own copy of the engine, and the engine classes changed between copies. `Movie.2` plays a movie in one build and closes it in another. One game can also come with different engines: the package of ふゆから、くるる。 and its later download do. The title alone therefore does not say how the engine behaves.

## Decision

- A build is known by the link time stamp and size of its program. `BUILDS` in `crates/silky-format/src/engine.rs` lists the builds and gives each one a `Profile`.
- `Profile` holds only what was found to differ between builds: a few switches, and the engine calls that return a value in one build and not in another.
- A program that is not listed gets the profile of the listed build with the same file name that was linked nearest in time. An unknown program gets `engine-2026`.
- What depends on the game and not on the build goes in `Spec` ([ADR 2](0002-per-title-descriptor.md)).

## Consequences

- Two builds of one game can run side by side without a check on the title.
- A new build needs an entry in `BUILDS`, and a new profile only if it behaves differently.
- The nearest build is a guess. A program that is not listed may behave differently where nobody has looked.
- `docs/builds/README.md` describes each profile and has to change with it.
- A few engine differences are still chosen by title or program name instead of by profile, such as the volume curve and the kind of `Save` records. New ones should go in `Profile`.
