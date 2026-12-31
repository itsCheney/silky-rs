# リルカは幾重に夜を彩る

English | [简体中文](riruka.zh-CN.md)

Silky's Plus, 2026, Japanese download edition. The runtime knows the game by `riruka.exe` in its folder. That file is the store's licence launcher (3,085,312 bytes, SHA-256 `23a8831930f03b38817b363229664af5deb4385cc072ce353c04a0e1dce86de3`), with the engine program inside: version 1.0.1.0, linked 2026-03-05 with Visual Studio 2022. Engine profile: [engine-2026](../builds/engine-2026.md). Its own `Game` commands: [game-commands.md](../game-commands.md#リルカは幾重に夜を彩る).

The title, the whole 5-chapter story to the ending (37,312 lines, zero unhandled engine calls), the system screens and the CG, scene and music modes run.

## What works

- All 126 scripts and all 1,356 images decode.
- Title menu with New Game, Extras and the chapter page, which opens with the chapter flags.
- Story text, backgrounds, standing characters (placed by character, the face laid over the body), voice and music.
- Close-ups and pans over the large pictures, and the cut-in pictures (`Game.210`). A close-up matches the original pixel for pixel; pans and cut-ins follow the program and have not been compared on screen.
- Save, load, confirmation dialog, settings and backlog screens, compared with the original under Wine.
- Message window: the band in the window colour under its pattern, speaker name, the button bar with its tooltips, the padlock and the click-wait arrow. Compared with the original under Wine, the window and the buttons are pixel for pixel the same; only the letters are drawn differently. The jump button greys while the line is unread, while a skip or jump runs and in a scene replay, as the program's button state function has it.
- `Game.42` (a white flash over the captured screen) and the one-off light band of `Game.210.0` follow the program; not compared on screen with it.
- CG, scene and music modes (`Game.50` to `Game.52`): their own area files (`cgmode.area`, `scmode.area`, `soundmode.area`), sheets and backgrounds, mode switching with the left buttons, and the seen flags in the script's byte variables (CG one bit from 3300 for 576 pictures in 79 entries, scenes in bytes 3100 to 3119, music in bytes 3051 to 3075, 3077, 3080 and 3078). Entering extras starts `M01.wav` if no music is playing. "Unlock all" asks with the program's own question row (9 for CG, 10 for scenes) and unlocks every CG, or only the current scene page returning to page 0, as the program does. Hovering an unlocked scene cell shows the `scene_thumbNN.akb` two-frame crossfading preview (500 ms hold, 1000 ms fade, then a 2000 ms cycle). The CG viewer (`CCGView` layout) opens on the entry's grid page first, pages entries over 12 pictures, steps across entries, steps back on Esc/right-click, and syncs the main CG page to `entry / 12` when closed; `AKB+` base images recorded as `.bmp` fall back to the same-stem `.akb`, so all 576 CGs decode. Music playback and the volume knob work. Picking a scene closes the mode with its index, sets G 19 to 1 and lets `omake.mes` and `scmode.mes` play it, and coming back (or exiting early via right-click/Esc and confirming row 8's scene-select return dialog, which restarts `omake.mes`) opens the same scene page.
- The whole 5-chapter story (`chapter_01_01.mes` to `chapter_05_14.mes`, 37,312 lines, returning to `main.mes`) plays through headless with zero unhandled engine calls, including movies, `HEffect` sounds (`engine-2026`), queued effects (`Effect.5`/`6`) and the no-op `Game.10.18` in `start.mes`.
- The engine calls of the first 644 compared calls of the story agree with the original.

## Not done yet

- Some effects (`Game.42`, `Game.210.0`, pans and cut-ins) and the scene mode screen have only been run here, not compared on screen with the original. CG mode, music mode and the CG unlock confirmation dialog were compared on screen against the running game, which caught the active left mode button drawing from the empty row 3 instead of row 2 (fixed).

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
| Light band (`Game.210.0`, `FUN_00470cb0`) | 0x470cb0 |
| White flash (`Game.42`, `FUN_004a60a0`) | 0x4a60a0 |
| CG mode `CCGMode`: vtable, load, page, unlock all | 0x528d90, 0x45cee0, 0x45e470, 0x45ef40 |
| CG viewer `CCGView`: init, layers, update, input | 0x462030, 0x460090, 0x462270, 0x460c30 |
| Scene mode `CHScMode`: vtable, open, page, unlock all | 0x5294a8, 0x474770, 0x475400, 0x475d00 |
| Music mode `CMusicMode`: vtable, draw, heard flags, volume | 0x529d88, 0x485be0, 0x487740, 0x4873f0 |
| Replay exit choice dialog (`FUN_004a7d70`) | 0x4a7d70 |
| Message bar button states (`FUN_0047aa00`) | 0x47aa00 |
