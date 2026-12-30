# リルカは幾重に夜を彩る

English | [简体中文](riruka.zh-CN.md)

Silky's Plus, 2026, Japanese download edition. The runtime knows the game by `riruka.exe` in its folder. That file is the store's licence launcher (3,085,312 bytes, SHA-256 `23a8831930f03b38817b363229664af5deb4385cc072ce353c04a0e1dce86de3`), with the engine program inside: version 1.0.1.0, linked 2026-03-05 with Visual Studio 2022. Engine profile: [engine-2026](../builds/engine-2026.md). Its own `Game` commands: [game-commands.md](../game-commands.md#リルカは幾重に夜を彩る).

Support is new: the opening of the story plays, the screens after it are still being done.

## What works

- All 126 scripts and all 1,356 images decode.
- Title menu with New Game, Extras and the chapter page, which opens with the chapter flags.
- Story text, backgrounds, standing characters (placed by character, the face laid over the body), voice and music.
- Close-ups and pans over the large pictures, and the cut-in pictures (`Game.210`). A close-up matches the original pixel for pixel; pans and cut-ins follow the program and have not been compared on screen.
- Save, load, confirmation dialog, settings and backlog screens, compared with the original under Wine.
- Message window: the band in the window colour under its pattern, speaker name, the button bar with its tooltips, the padlock and the click-wait arrow. Compared with the original under Wine, the window and the buttons are pixel for pixel the same; only the letters are drawn differently.
- The engine calls of the first 644 compared calls of the story agree with the original.

## Not done yet

- The flash of `Game.42` and the one-off `Game.210.0`.
- CG, scene and music modes and the endings have not been played through.
- The bar's button that jumps back to a choice has not been checked against the program.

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
