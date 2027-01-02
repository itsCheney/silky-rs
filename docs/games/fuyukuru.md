# ふゆから、くるる。

English | [简体中文](fuyukuru.zh-CN.md)

International build 1.0.1.0 (Japanese, English, Simplified Chinese). The runtime knows the game by `fuyukuru.exe` in its folder; the build described here has SHA-256 `eeaf1f25cfcc8105c0d0720a46266815c2bb3ee28696cc1374f863f8cdfdb707`. Program version 1.0.1.0, linked 2026-03-18. Engine profile: [engine-2026](../builds/README.md#engine-2026). Its own `Game` commands: [game-commands.md](../game-commands.md#ふゆからくるる).

The Japanese package (`fuyukuru.exe` 1.0.0.0, or 1.0.1.0 with official update 1.01, both linked in 2021) also runs. Its text is in the scripts, its art has no language suffix, and its movie calls are older ([engine-2021](../builds/README.md#engine-2021)). The rest of this page describes the download.

Headless, all 56 scripts and 3,255 images decode, and every route reaches its ending in all three languages with no engine call left undone.

## What works

- Message window: text cells, wrap at 61 letters, drop shadow, window band under the paper texture, button bar with balloons, loop voice, jump button and skip all (buttons compared, pixel positions).
- Title menu: buttons drop and bounce, and the extras page swaps in (read).
- Selections: bars sized to the longest choice (compared at the first choice).
- Settings, backlog, save and load, music and the other extras screens (not compared).
- Movies for the running scenes, on by default (not compared).
- Effects: wipes, snow, future flash, zoom flashes, slash, screen quake, character hops and swings, queued music, pictures that change with a voice line (read).

## Notes

- Text is `Font.0(28, 28)` cells (14 pixels a letter); lines are 36 apart in Japanese and 28 in English and Chinese.
- `Game.10` sub 4 marks a scene start, where a jump ends.
- `Game.12` sub 10 names a still that the download does not contain.
- `Flag` calls keep bytes 1000 and up across games in the system data, as the original does.
- The title buttons take the pointer 16 pixels above where they rest, as in the original.
- A right click or Escape in a replayed scene (`h[69]` = 1, or at a message `h[55]` = 1) asks to go back to the scene list; yes ends the message with 1, a selection with -1. Read from the program.

## Not done yet

- Only the opening has been traced against the original.
- The "fixed window" setting is kept but changes nothing, since the window never moves here.
- The Japanese package is only known to run; its differences are not described here.

## Where things are in the executable

Addresses in `fuyukuru.exe` of the download build above. The code itself does not name them.

| What | Address |
| --- | --- |
| Future flash (`Game.112`) | 0x4a2770 |
| Future flash animation (spin and scale per frame) | 0x46d7f0 |
| Title buttons: drop and bounce | 0x498440 |
| Button bar: set up, button looks, click | 0x473fa0, 0x476130, 0x477d20 |
| Tooltip: text, balloon | 0x474960, 0x476ec0 |
| Jump button: start (skip picture, scene skip on), end at a scene start | 0x474540, 0x474790 |
| Selection bars (size and placement, drawing) | 0x485aa0, 0x485ea0 |
| Character hop and swing steps, keyframe table | 0x460a40, 0x45fb50 |
| Question that leaves a replayed scene | 0x4a5370 |
