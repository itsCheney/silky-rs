# リルカは幾重に夜を彩る

English | [简体中文](riruka.zh-CN.md)

Silky's Plus, 2026, Japanese download edition. The runtime knows the game by `riruka.exe` in its folder. That file is the store's licence launcher (3,085,312 bytes, SHA-256 `23a8831930f03b38817b363229664af5deb4385cc072ce353c04a0e1dce86de3`), with the engine program inside: version 1.0.1.0, linked 2026-03-05 with Visual Studio 2022. Engine profile: [engine-2026](../builds/README.md#engine-2026). Its own `Game` commands: [game-commands.md](../game-commands.md#リルカは幾重に夜を彩る).

The whole 5-chapter story (`chapter_01_01.mes` to `chapter_05_14.mes`, 37,312 lines) plays headless to the ending with no unhandled engine call.

## What works

What a bullet does not call compared has not been compared with the original.

- All 126 scripts and all 1,356 images decode.
- Title menu with New Game, Extras and the chapter page, which opens with the chapter flags.
- Story text, backgrounds, standing characters, movies, voice, music and sounds.
- Message window, button bar and tooltips: compared under Wine, pixel for pixel but for the letters.
- Save, load, confirmation dialog, settings and backlog: compared under Wine.
- Close-ups: compared, pixel for pixel. Pans, cut-ins, the white flash (`Game.42`) and the light band (`Game.210.0`): read from the program.
- CG, scene and music modes, the CG viewer and both "unlock all" dialogs (without the "do not ask again" checkbox): compared on screen. Scene replay returns to the same page.
- The first 644 compared engine calls of the story agree with the original.

## Notes

- The extras use `cgmode.area`, `scmode.area` and `soundmode.area`. Seen flags in the byte variables: CG one bit each from byte 3300 (576 pictures, 79 entries), scenes in bytes 3100 to 3119, music in bytes 3051 to 3075, 3077, 3080 and 3078.
- CG base images that an `AKB+` header names as `.bmp` are found as the `.akb` of the same name.
- "Unlock all" unlocks every CG, but only the current page of scenes (and returns to page 0), as the program does.
- `Game.10.18` in `start.mes` has nothing behind it in the program.
- The jump button is greyed on an unread line, during a skip or jump and in a scene replay.
- While a scene replays, right click or Escape at a message or a selection (`h[69]` = 1), or at a message with `h[55]` = 1, asks whether to return to the scene list. Read from the program.

## Not done yet

- Pans, cut-ins, `Game.42` and `Game.210.0` have not been compared on screen with the original.

## Where things are in the executable

Addresses in the engine program inside `riruka.exe`. The code itself does not name them.

| What | Address |
| --- | --- |
| `Game` command dispatch | 0x4a1cc0 |
| Speaker name (`Game.5`) | 0x4a2590 |
| Portraits, pictures, characters (`Game.10`, `12`, `13`) | 0x4a2140, 0x4a2840, 0x4a3360 |
| Character slots, top edge by character | 0x465dc0, 0x465e50 |
| Title menu: run, unlocks, drawing | 0x4a50d0, 0x49cf10, 0x4a00a0 |
| CG, scene and music modes | 0x4a5560 |
| Screen effects (`Game.210`) | 0x470b00 |
| Light band (`Game.210.0`) | 0x470cb0 |
| White flash (`Game.42`) | 0x4a60a0 |
| CG mode `CCGMode`: vtable, load, page, unlock all | 0x528d90, 0x45cee0, 0x45e470, 0x45ef40 |
| CG viewer `CCGView`: init, layers, update, input | 0x462030, 0x460090, 0x462270, 0x460c30 |
| Scene mode `CHScMode`: vtable, open, page, unlock all | 0x5294a8, 0x474770, 0x475400, 0x475d00 |
| Music mode `CMusicMode`: vtable, draw, heard flags, volume | 0x529d88, 0x485be0, 0x487740, 0x4873f0 |
| Replay exit choice dialog | 0x4a7d70 |
| Message bar button states | 0x47aa00 |
