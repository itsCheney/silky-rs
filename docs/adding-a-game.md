# Adding a game

English | [简体中文](adding-a-game.zh-CN.md)

How to bring another Silky Engine game to silky-rs. The engine is shared, so most of a new game runs as it is; the work is in its own `Game` commands and screens.

## 1. Run it as it is

Point the runner at the folder:

```sh
silky-run snap <game folder> --out snaps --font <font> --lines 0,10,100
```

A folder without a known program file runs as a game not known yet: the engine classes and the common `Game` commands work, and every call nobody handles is listed at the end with how often it came. The list is the to-do list. If the scripts or images do not decode, the formats come first (`silky-tool` inspects archives, scripts and images, see [running.md](running.md#silky-tool)).

## 2. Give it a name

Add a variant to `Title` in `crates/silky-format/src/game.rs` and detect it by its program file in `Title::detect`. Add the program to `BUILDS` in `crates/silky-format/src/engine.rs` (version, link time, size, SHA-256) with the profile its engine matches (see [builds/](builds/README.md)). Where its engine classes differ from every profile, add a profile, with a section there.

Then add a module `crates/silky-runtime/src/games/<game>/` with a `commands.rs`, and send the game's calls to it in `Runtime::game` (`games/mod.rs`). If its program is built from nearly the same code as a known game's, run it on that game's module and keep only what differs in the new one: 言の葉舞い散る夏の風鈴 and 缶詰少女ノ終末世界 run on 景の海のアペイリア's this way.

The module also describes the title in one `SPEC` (`games::Spec`): screen size, message text layout, default settings, voice groups, kept byte variables, the calls with nothing to do, the title menu and window buttons, what a right click stops and how a scene replay is left (`playback`), and a few switches. Add the arm in `games::spec`; the compiler asks for the arm, and for every field of a `SPEC` written out in full. A game built on another's writes only what differs, with `..apeiria::SPEC`. A change to the `SPEC` it copies from reaches it too. See [ADR 2](adr/0002-per-title-descriptor.md).

In `silky_vm::native::returns_value`, list the game's `Game` commands that leave a value on the stack. Read them from the executable: a handler that pushes a result. A wrong list breaks the script's stack, so this comes before anything else.

## 3. Its commands

For each command in the list from step 1, find out what it does from the scripts that call it and, where needed, from the executable, then:

- Use the common set when the command behaves the same way, and add the number to the game's list of shared commands (as `kimaten2::SHARED_COMMANDS` does). Same number does not mean same command, so check the scripts first.
- Otherwise handle it in the game's `commands.rs` and return `None` for anything not understood, so it is reported.
- Add it to [game-commands.md](game-commands.md) with what it takes, what it returns, what it does and how sure that is.

Never handle a call just to make it go away. A call that really needs nothing (a set up of something this runtime does differently) can be counted as done, with a comment saying why.

## 4. Its screens

With the story running to its endings, do what the player sees around it: effects, the title menu, the message window, the save, load, settings and backlog screens, the extras (CG, scene and music modes) and the staff roll. Compare them with screenshots of the original, and the engine calls with a trace of it (see [trace.md](trace.md)).

A screen or a pause of this game alone stays in its module. Give the module a `Screen` enum (and a `Pause` enum if it needs more than one pause), add it to `GameScreen` or `GamePause` in `games/mod.rs`, and fill in the matches there for what the screen does with input, time and drawing. `session.rs`, `screens.rs` and `host.rs` do not change. See [ADR 1](adr/0001-per-game-pauses-and-screens.md).

State that belongs to the game in play goes in one struct in the game's module, with one field in `Play` (`host.rs`), or in `Scene` if it has to be saved. `Play` starts afresh on a reset and on a load, so nothing there needs clearing by hand. Put a field on `Runtime` itself only if it outlives a game, and say why. See [ADR 3](adr/0003-per-game-state.md).

## 5. Its page

Add `docs/games/<game>.md` and its Chinese copy: the build tested, the SHA-256 of its program file, what works and what is left, and the executable addresses behind what was read from it. Add the game to [games.md](games.md). Game data never goes into the repository; tests build their small files in code.

## 6. Check the others

A change to the engine or the common set touches every game. Before committing, run `cargo test --workspace`, check the saved traces with `tools/trace/routes.py check`, and play the known games again with `silky-run snap`: on ふゆから、くるる。 `--path 0,1,1 --lines 99999999` must reach the ending with no call left undone.
