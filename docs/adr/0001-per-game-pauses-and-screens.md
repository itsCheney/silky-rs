# ADR 1: Per-game pauses and screens live in the game modules

Status: Accepted (2026-12-31).

This goes before [ADR 2](0002-per-title-descriptor.md): the compiler checks most of it and it touches no saved data. Neither depends on the other, but both edit `session.rs`, so they are done one after the other.

Paths are under `crates/silky-runtime/src/` unless they start with `crates/` or `docs/`. The counts are from cd4c20e.

## Problem

Every new game with its own screens has to edit shared enums and the shared session code. In `Pause` (`host.rs`), 13 of 21 variants belong to particular games. In `Screen` (`screens.rs`), it is 15 of 19. シンソウノイズ alone added 7 and 8.

The cost is mostly in `session.rs`, which names those 15 screen variants 135 times across 23 functions. Pressing, hit testing, the wheel, going back, ticking and drawing each have their own list of variants. The earlier move of シンソウノイズ and リルカ code into `games/` (cd219d4) took out the function bodies but left these lists.

## Options

| Option | Gain | Cost |
| --- | --- | --- |
| Do nothing | No risk | The next game with screens edits the same functions again |
| Split `Pause` only | Small change in `run` and `silky-run` | Leaves the 135 screen mentions, which are the larger part |
| Nested enums | Shared code has one `Game` arm; the compiler still checks every variant | About 20 functions change, and one list of games remains in `games/mod.rs` |
| `Box<dyn GameScreen>` | No list of games for screens | Handlers need `&mut Session` while the session owns the screen, so it must be taken out and put back. Code and tests that look inside a screen need downcasts |

## Decision

Use nested enums. Each game module owns its variants and their handlers, and `games/mod.rs` only forwards to them.

```rust
// host.rs
pub enum Pause {
    Text { index: usize },
    // Title, Choice, Transition, Frame, Extras, Movie, Quit
    Game(GamePause),
}

// games/mod.rs
pub enum GamePause {
    Kimaten1,
    Kimaten2(kimaten2::Pause),
    Doukyuusei,
    ShinsouNoise(shinsounoise::Pause),
}
pub enum GameScreen {
    Kimaten2(kimaten2::Screen),
    Doukyuusei(doukyuusei::Screen),
    Family(apeiria::system::Screen),
    ShinsouNoise(shinsounoise::Screen),
}

impl Session {
    pub(crate) fn open_game_pause(&mut self, p: GamePause) -> Result<()> { /* one match */ }
    // and press, hit, wheel, back, pointer, tick, frame for GameScreen
}
```

- `Quit` stays shared, because it opens the ordinary quit dialog, although only なないろリンカネーション uses it today.
- `Kimaten1` keeps its name and stays one variant. Four game modules already share it, with the screen itself in `Runtime::k1`.

## Consequences

- A new game adds its enum, its handlers and one line per match in `games/mod.rs`. `session.rs` no longer changes for it.
- Saves are not affected, because neither enum is serialized.
- `silky-run` answers pauses in its own loop, so its matches change too. `silky-player` and `silky-mobile` drive a `Session` and name neither enum, so they should need no change; building both will confirm it.
- Some shared arms treat a game's screen like a common one. For example, `close_screen` handles the 同級生 Remake and シンソウノイズ settings together with the common settings. These cases must be kept explicitly, and they are the main risk.

## Verification

`cargo test --workspace` and the compiler find missing variants, but not a handler that behaves differently. The シンソウノイズ session tests return early without game data.

`silky-run snap` and `routes.py check` drive `Runtime` directly. They cover the pauses a run reaches, but no `Screen`, no clicks and no player UI.

`silky-run play` does run a `Session` from a plan of clicks. For each game with its own screens, a plan should open every screen, use it and close it. The pictures before and after must be identical. Dragging and the wheel need a check by hand where a plan does not reach them.

## Steps

1. Write the `play` plans and keep their pictures from before the change.
2. Move the pauses to `Pause::Game`, including the loop in `silky-run`.
3. Add `Screen::Game` with the シンソウノイズ screens.
4. Move the きまぐれテンプテーション2 screens, then 同級生 Remake, then the 景の海のアペイリア family, in one commit each.
5. Update `docs/adding-a-game.md` and `docs/engine.md`.

## Not decided here

This does not move the per-game fields of `Runtime`, `Session`, `Ui` and `Scene` (such as `k1_*` and `shinsou_*`). It also leaves the many per-game checks in `session.rs` that are not about a screen or a pause. A later ADR (0003, after both refactors) is planned for one state object per game.
