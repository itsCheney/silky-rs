# ADR 4: Engine classes are shared, `Game` commands belong to each game

Status: Accepted (2026-12-31).

This records how the code already works at c43dc2d.

## Context

Scripts call the program by class number. Classes 1 to 28 are the engine, which every game carries. Class 29 (`Game`) is written for each game, and the same command number can mean different things in two games.

## Decision

- Classes 1 to 28 are implemented once, in `host.rs` and the modules it uses. They follow the engine as the executables show it, not only what one game happens to need.
- A `Game` call goes to the running game's module in `games/` first. What the module leaves may go to the common set in `games/mod.rs`.
- A game can limit what reaches the common set, or keep numbers for itself. きまぐれテンプテーション, its sequel, 同級生 Remake and シンソウノイズ do.
- A game built from nearly the same code as another runs on that game's module and adds only its differences.

## Consequences

- A game not known yet gets the engine classes and the common set, which is enough to start work on it.
- An engine fix reaches every game, so the other games have to be checked again.
- A shared number is no proof of a shared command. The scripts or the executable have to confirm it before a game uses the common set.
- The split is not complete. The shared engine code still has conditions on the title, and some calls are on only for the games they were checked with: `Anime` for 同級生 Remake and `Wait` for なないろリンカネーション, for example.
- The list of `Game` commands that return a value is in `silky-vm`, not in the game modules, because `silky-vm` cannot depend on the runtime.
