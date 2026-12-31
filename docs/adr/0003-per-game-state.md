# ADR 3: Clear state by lifetime, not one state object per game

Status: Accepted (2026-12-31).

This follows [ADR 1](0001-per-game-pauses-and-screens.md) and [ADR 2](0002-per-title-descriptor.md), which both left the per-game fields open. Both refactors are done.

Paths are under `crates/silky-runtime/src/` unless they start with `crates/` or `docs/`. The counts are from c43dc2d.

## Problem

Four shared structs hold fields that belong to particular games. A field is counted here when its comment names a game or its type comes from `games/`, so the numbers are approximate.

| Struct | Fields | Per game | What clears it |
| --- | --- | --- | --- |
| `Runtime` | 68 | about 35 | `reset` names 21 fields, `load_state` sets 15 |
| `Session` | 54 | 10 | `clear_play` and `restore`, each with its own list |
| `Ui` | 71 | 49 | Built again from its default on every reset and load |
| `Scene` | 68 | 45 | Replaced whole; 53 fields are saved, 15 are skipped |

`Ui` and `Scene` are large but hard to get wrong: a new field is cleared without anyone thinking of it. In `Runtime` and `Session` a field survives unless someone adds it to two lists, and the lists already differ. `reset` clears `lip`, `jolts` and the queued sounds; `load_state` does not.

Four cases of state left over were reproduced with small tests that need no game data:

| What stays | Effect |
| --- | --- |
| `Runtime::then`, the second step of an effect | Going to the title during a white flash plays the rest of the flash there. During the fade into the mail screen of 景の海のアペイリア, it opens an empty selection. The title button of the mobile app allows this at any time |
| `Notices` of きまぐれテンプテーション, with its own clock | The session clock starts again at 0 after a load or a return to the title, but this one does not. A strip that was up freezes, and so does every new one, until the session has run as long as before. `Game.44.4` answers "still up" all that time |
| `Session::system_stored` | The same clock. After an hour of play and a load, changed system data is not written on the timer for up to an hour. Leaving normally still writes it |
| `Runtime::cg_track` of 景の海のアペイリア | It is neither saved nor rebuilt. After a load in the middle of an event picture, the next variant of that picture is not marked as seen |

Only the notices and the CG track belong to a game. `then` and `system_stored` are shared fields, which a state object per game would not touch.

Many fields named after one game are also not its own. `k1` is used by four game modules, `k1_title_extras` by five and `roll_locked` by six.

## Options

| Option | Gain | Cost |
| --- | --- | --- |
| Do nothing | No risk | The four bugs stay, and the next field can add another |
| Fix the four bugs only | A few lines | The lists still have to be kept by hand |
| Group fields by how long they live | A new field is cleared by default, for shared and per-game state alike | Many small edits in `Runtime` and `Session`; per-game names stay in the shared structs |
| One state object per game, as an enum | A new game adds no field to the shared structs | Shared fields are not covered. State used by several games needs a home. Moving the `Scene` fields changes the save files |
| The same with a `GameModule` trait | Could also cover commands, drawing and loading | All of the above, and handlers need `&mut Runtime` while the runtime owns the object |

## Decision

Fix the four bugs, then group by lifetime. Do not add one state object per game, and do not add the trait.

```rust
// host.rs
pub struct Runtime {
    // Kept for the whole session:
    // assets, config, audio, system, xml, unhandled, caches
    pub scene: Scene,
    pub play: Play,
}

/// What belongs to the game in play. Cleared on a reset and on a load.
#[derive(Default)]
pub struct Play { /* then, k1_notices, lip, jolts, ... */ }
```

- `reset` and `load_state` both start from `Play::default()`. `load_state` then fills in what the save holds and what can be rebuilt from the scene.
- `Session` gets the same split, with one function that `clear_play` and `restore` both call.
- The session clock keeps running over a load and a return to the title.
- A field that must outlive a reset is put outside `Play`, with a comment that says why.
- `Scene` stays as it is. Its fields are the save format.
- A new game keeps its state in one struct in its own module, with one field in `Play`, or in `Scene` if it has to be saved. `Scene::riruka`, `Scene::bsfx` and `Runtime::shinsou_fx` already work this way. The existing per-game fields move into `Play` one by one; they are not regrouped by game.

ADR 2 said the trait would become worth its cost if each game had its own state object. Without that object it is not: `Spec` holds the values and the `after_load` step, and the enums of ADR 1 hold the screens.

## Consequences

- The main trade-off: forgetting to clear a field stops being possible, but the shared structs still name games. A new game still adds a field or two to them.
- The save files do not change. If `Scene` fields were moved, old saves would still open, because unknown keys are ignored and missing ones get a default. The moved state would be lost without an error. Raising the save version would refuse every old save instead.
- Some fields may survive today by accident and be relied on. Each one has to be looked at when it moves. This is the main risk.
- About 110 mentions of a specific `Title` remain outside `games/`, down from about 170 before the two refactors (a plain text count, higher than the one in ADR 2). This does not change them.

## Verification

Each fix comes with a test that shows the bug first. On a trial copy, keeping the clock and clearing `then` fixed the first three, and the existing `silky-runtime` tests still passed.

For the move, a test sets the fields of `Play`, resets and loads, and checks that they are cleared. Another loads a save made before the change. Then run `cargo test --workspace` and `routes.py check`. Calls are traced with the session clock, so look at the ticks after a return to the title. As in ADR 2, the games without a saved trace need `silky-run play`, with a load and a return to the title in the plan.

Whether the original marks the picture in the `cg_track` case has not been checked.

## Steps

1. Fix the clock and `then`, with their tests.
2. Keep what `cg_track` holds in saves, as one more field that older saves lack. The scene does not tell it, since some calls set it for the CG mode alone.
3. Add `Play` and move the fields that `reset` already clears.
4. Move the other fields in small groups, deciding for each whether it outlives a reset.
5. Do the same for `Session`.
6. Update `docs/adding-a-game.md`.

Steps 1 and 2 are worth doing even if the rest is not.

## Not decided here

The names of shared fields that began in one game (`k1_hold`, for example) can be changed later. So can the load steps of three games that `load_state` still calls by title.
