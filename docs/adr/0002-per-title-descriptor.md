# ADR 2: One descriptor per title for values and small functions

Status: Accepted (2026-12-31).

This comes after [ADR 1](0001-per-game-pauses-and-screens.md). Neither depends on the other, but both edit `session.rs`, so they are done one after the other. This one changes where values come from, so it needs more care.

Paths are under `crates/silky-runtime/src/` unless they start with `crates/` or `docs/`. The counts are from cd4c20e.

## Problem

The shared runtime outside `games/` names a specific `Title` 158 times: 54 in `host.rs`, 50 in `render.rs`, 20 in `ui.rs`, 16 in `session.rs` and 18 in other files. It also calls helpers such as `is_apeiria()` about 75 times.

By a rough count, about 70 of the 158 only choose a value, a list or a function. Examples are `TextLayout::for_title`, `Settings::for_title`, the voice group of a file and the `nothing_to_do` list. These choices are spread over eight files, and most end in a default. A new game that is missed in one of them silently gets that default.

The others are conditions inside a drawing or call path, such as one sprite layer that なないろリンカネーション treats differently.

## Options

| Option | Gain | Cost |
| --- | --- | --- |
| Do nothing | No risk | Each new game searches eight files for places to edit |
| Move only the tables into `games/` | Smallest change | The shared files still need a `match` on the title for each table |
| Descriptor: a static struct per title | One place per game; the compiler asks for every field | About 70 places change, and the struct can grow into a list of flags |
| `GameModule` trait | Could also cover commands, drawing and loading | Modules hold no state of their own, so each would be an empty type taking `&mut Runtime`. Default methods hide a missing game, as the defaults do now |

## Decision

Use a descriptor for the 70 or so choices, and leave the conditions where they are. The engine `Profile` in `crates/silky-format/src/engine.rs` already works this way for differences between builds.

```rust
// games/mod.rs
pub struct Spec {
    pub screen: (u32, u32),
    pub text_layout: fn(Language) -> TextLayout,
    pub defaults: fn(&mut Settings),
    pub voice_group: fn(&str) -> usize,
    pub nothing_to_do: fn(i32, i32) -> bool,
    pub global_bytes: &'static [Range<usize>],
    pub save_records: bool,
    pub after_load: fn(&mut Runtime, &mut Vm),
}

pub fn spec(title: Title) -> &'static Spec {
    match title {
        Title::Kotonatsu => &kotonatsu::SPEC,
        // every title, with no `_` arm
    }
}

// games/kotonatsu/mod.rs
pub const SPEC: Spec = Spec {
    text_layout: window::text_layout,
    ..apeiria::SPEC
};
```

- A field is added only when it replaces an existing choice between titles. A single odd case stays a condition, or becomes a function in the game's module.
- Two checks for シンソウノイズ become fields as well: `after_load` rebuilds its stage effects after a load, and `save_records` turns on the `Save` records that バタフライシーカー already uses.
- What depends on the build stays in `Profile`. What depends on the game goes in `Spec`. The system menu tables of four games (`Tables::of`) are already a small descriptor, and `Spec` can point to them.
- `Runtime::game` keeps its chain of checks. The order matters there: きまぐれテンプテーション, its sequel and バタフライシーカー get the arguments before the sub command is removed. 同級生 Remake and シンソウノイズ also limit what reaches the common commands.

The trait would become worth its cost if each game had one state object of its own. That is a separate decision, planned as ADR 0003 after both refactors.

## Consequences

- A new game writes one `SPEC`, and the compiler lists what it must fill in.
- A game built on another's code states only its differences. The risk is that a change to 景の海のアペイリア's `SPEC` also reaches the games that copy from it.
- About 85 title checks remain outside `games/`, so this does not finish the separation. `silky-run` keeps a few title checks of its own; `silky-player` and `silky-mobile` have none.
- `returns_value` stays in `silky-vm`, which cannot depend on the runtime.
- The save format does not change. `global_bytes` decides which script bytes are kept between sessions, so a wrong range there could lose a player's progress.

## Verification

Before each table moves, a test compares the old function with the new field for every `Title`. The old function is deleted in the next commit. This needs no game data and is the strongest check here. It works for choices that depend on the title alone. Inline matches must first be pulled into a function, and the loaders in `ui.rs` and `Screens::load` need game files.

After that, run `cargo test --workspace` and `routes.py check`. The saved traces have 12 routes for 7 titles. There are none for きまぐれテンプテーション, its sequel, なないろリンカネーション, 先輩が私の妄想にドージンする, カサブランカ, リルカ or シンソウノイズ. For those, compare `silky-run snap` pictures and the list of unhandled calls before and after. Neither tool shows the settings screen or the player UI, so use `silky-run play` for them.

## Steps

1. Add `Spec` with `screen` and `nothing_to_do`, and the comparison test.
2. Move the text layouts, then the settings defaults, then the voice groups, in one commit each.
3. Move `global_bytes` in its own commit, then `save_records` and `after_load` in another.
4. Move the title and window loading in `ui.rs`, and the flags in `Screens::load`.
5. Update `docs/adding-a-game.md` and `docs/engine.md`.

## Not decided here

This does not decide on per-game fields, or on one state object per game with reset, save and load. That object is meant to prevent state left over after a reset or load. A descriptor alone does not prevent it. ADR 0003 is planned for it.
