# バタフライシーカー ～カオスナイトメア～

English | [简体中文](chaosnightmare.zh-CN.md)

The fan disc of [バタフライシーカー](butterflyseeker.md), Japanese build 2018 (Silky's Plus). The program is `ChaosNightmare.exe`, version 1.0.0.0, linked 2018-08-19 22:52:54 UTC with Visual Studio 2013 (linker 12.0), 3,503,104 bytes, SHA-256 `89f911d627195c7d9a395adfb786cac439c4861c7fa03cdb7f7cdc08a15a600a`. Engine profile: [engine-2017](../builds/README.md#engine-2017). Its `Game` commands: [game-commands.md](../game-commands.md#バタフライシーカー).

The whole story runs, from the title through `S42.MES` (some 7,700 lines), with no engine call left undone. It shares the engine and commands of the first game, so this page lists only what differs.

The archives sit next to the program: `Script.arc` (with `LIBLARY.LIB`), `data.arc`, `layer.arc`, `effect.arc`, `movie.arc`, `music.arc` and `voice.arc`. On the disc they are in `image`, and silky-rs also opens the [disc image](../running.md#disc-images).

## What works

The story was compared with the original under Wine by replaying its random play ([trace.md](../trace.md)): 44,167 engine calls agree, except the random logo sound, a wait loop and lines that follow other answers in two deductions of `S23.MES`.

- **Choices**: five or more show four to a page with ▲ and ▼ bars. Page bars not compared.
- **Search select 20.6 to 20.8**: a third kind, judging each pick. Not compared on screen.
- **Swap puzzles** (21.3 to 21.5): drag keywords onto wrong brackets, then 確定. Screenshots of the puzzle and its tutorial match.
- **Find puzzles** (21.6 to 21.8): click the words hidden in the text. Look not compared.
- **Tutorials** 25(4) and 25(5).
- **Save, load, settings, sound and backlog screens**: the first game's, with 音無　凛子 as one more voice. Run headless, not compared on screen.
- **Slides** (`1002.3`, `1002.4`) and **staff roll**: screenshots match.
- **Extras**: CG mode (23 entries, 224 pictures), scene mode (two scenes), music mode (26 tracks). No ending list. Read from the program, not compared.
- **Title**: the extras panel also has 捜査手帳.

## Notes

- The disc's eleven puzzles are kept in code (`games/chaosnightmare/puzzles.rs`).
- Music mode plays `op_short_inst.wav` first; its list is `bata_02.wav` to `bata_24.wav`, `op_short_inst.wav`, `op_short.wav`, `ed_short.wav`.
- Standing characters whose names start with `j` follow the size too.
- For a headless run to the staff roll, cycle through the choices: a deduction repeats until answered right, so always taking the first never leaves `S32.MES`.

```sh
silky-run snap <game folder> --xml /Config/Movie/Play=0 --lines 9999 --path 0,1,2,3,4,5,0,1,2,3,4,5,...
```
- A right click or Escape in a replayed scene (`h[69]` = 1, or at a message `h[55]` = 1) asks to go back to the scene list; yes ends the message with 1, a selection with -1. Read from the program.

## Not done yet

- The slides are not shortened when `/Config/DisplayEffect/Speed` is 1.
- The extras, the system screens, the find puzzle's look, the third search select and the choice page bars are not compared on screen.

## Where things are in the executable

Addresses in `ChaosNightmare.exe` 1.0.0.0 as linked (image base 0x400000).

| What | Address |
| --- | --- |
| `Game` dispatcher | 0x4934d0 |
| `Game.10`, portrait | 0x4938a0 |
| `Game.11`, speaker name | 0x493ae0 |
| `Game.12`, pictures | 0x493bf0 |
| `Game.13`, standing characters; name class | 0x493fd0; 0x44ba10 |
| `Game.14`, auto save point | 0x494670 |
| `Game.16`, animated background | 0x4947d0 |
| `Game.17`, search view | 0x494b30 |
| `Game.18`, monitor overlay | 0x494e80 |
| `Game.19`, centred picture | 0x4951d0 |
| `Game.20`, search select; run, judging | 0x497740; 0x483a10, 0x4862e0 |
| Third kind of search select: constructor, click | 0x488210, 0x488560 |
| `Game.21`, puzzles | 0x497a30 |
| Puzzle of the first game: constructor, setup | 0x453280, 0x4536f0 |
| Swap puzzle: constructor, setup, drop, check of 確定 | 0x45d4f0, 0x45d970, 0x460710, 0x460860 |
| Find puzzle: constructor, setup, click, text | 0x4634d0, 0x463710, 0x464090, 0x465350 |
| Puzzle tables: the first game's kind, the two new kinds | 0x52e860, 0x5aaca0 |
| `Game.22`, notebook | 0x498010 |
| `Game.23`, case allocation | 0x497ed0 |
| `Game.24`, picture on layer 6 | 0x495690 |
| `Game.25`, tutorial | 0x4980f0 |
| `Game.30` to `Game.33`, extras | 0x496ac0 |
| `Game.110`, title menu; `CTitle` | 0x495a40; 0x48f5e0 |
| `Game.990`, staff roll; pictures and strip, clock, fades | 0x4969a0; 0x48db90, 0x48e050, 0x48e0f0 |
| `Game.993`, screen shake | 0x495b80 |
| `Game.1002`, screen effect; mosaic, slush, the two slides | 0x495dd0; 0x491910, 0x492080, 0x4922b0, 0x4928f0 |
| `Game.1005`, zoom and white flash | 0x496140 |
| `Game.1006`, animation list | 0x495f50 |
| `Game.1007`, voice-timed pictures | 0x496530 |
| `Game.1009`, `Game.1010` | 0x496620, 0x496710 |
| Choice list: page, click | 0x476690, 0x4759d0 |
| Voice slider of a speaker's letter; default volumes | 0x4998a0; 0x49a210 |
| CG mode: page, click, registration | 0x443fe0, 0x4433b0, 0x444df0 |
| CG mode: grid, full screen | 0x447360, 0x447bc0 |
| CG mode: picture table (224 rows of 0x24 bytes), entry table (23 rows of 0x10 bytes) | 0x6d4c80, 0x6d2b50 |
| Scene mode: page, click | 0x4686d0, 0x467f10 |
| Music mode: click, track list, volume bar | 0x473440, 0x473ec0, 0x474410 |
| Title extras panel: strip, entries, click | 0x48fc50, 0x4904b0, 0x48ff70 |
| Question that leaves a replayed scene | 0x4ba7a0 |
