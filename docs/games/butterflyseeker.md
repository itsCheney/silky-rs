# バタフライシーカー

English | [简体中文](butterflyseeker.zh-CN.md)

Japanese build 2018 (Butterfly Seeker, Silky's Plus A5和牛). The runtime knows the game by `ButterflySeeker.exe` in its folder. Engine profile: [engine-2017](../builds/README.md#engine-2017). Its own `Game` commands: [game-commands.md](../game-commands.md#バタフライシーカー). The story runs through chapter 6, with the hidden route, the deduction screens, the system screens, the staff roll and the extras.

## Builds

Both are linked with Visual Studio 2013 (linker 12.0) and have the engine-2017 profile in `crates/silky-format/src/engine.rs`.

| Version | Linked (UTC) | Size | SHA-256 | Notes |
| --- | --- | --- | --- | --- |
| 1.0.1.0 | 2018-03-27 03:54:10 | 2,535,424 | `4eb6b44c84917f37e7e50bf1892ff71b5d91213d8a108bc1851e49929786790a` | The official update. The build tested |
| 1.0.2.0 | 2018-04-23 10:30:16 | 2,954,240 | `455c7ae5f9e335d1e7b27ccba1f55c05f701fc7fe6cfb8919c8d0c048e080956` | The purchaser bonus scenario patch: adds `Script2.arc` and `layer3.arc`. Headless playthrough runs all routes including `S06_22.MES` to `S06_29.MES` (32,867 lines, 0 unhandled calls); extra 1.0.2.0 CG/scene/ending entries are not in the extras tables yet |

The addresses below are those of 1.0.1.0.

## What works

What a bullet does not call compared has not been compared on screen with the original.

- Title menu, message window (including vertical dragging when `/Config/MesWnd/IsMove` is 0, clamped to 10..467), speaker name row, text layout, normal choices, the notebook icon's blink and the chapter 1 effects: compared under Wine.
- Standing characters (including the 48 px fade-in/out slide of side slots 1 and 2): compared under Wine (sizes 55 and 70).
- The overlays, pictures and screen effects the story uses (`Game.16` to `19`, `24`, `25`, `1002`, `1005`, `1007`, `1010`): read from the program. The zoom of `19` was compared.
- Search select screens (20), fill-in-the-blank puzzles (21) and case allocation (23): six bottom-left system buttons (config, sound, backlog, save, load, notebook) with original gray rules, plus the option bubbles' slow scale pulse. Search select compared for the first question (to about a pixel); fill-in-the-blank compared for the first puzzle.
- Notebook (22) and case allocation (23): read from the program.
- Extras (30 to 33): CG mode (83 entries, 675 pictures), scene mode (8 scenes), music mode (26 tracks), ending list (9), with mouse wheel and arrow-key navigation. Read from the program.
- Staff roll (990): read from the program.
- Settings, sound, save, load and both backlogs, in this game's own look: compared under Wine. The pages match but for letter edges; the save thumbnails are smoother here, and going from the full backlog to a settings page is not animated.
- Run under Wine with the agent ([trace.md](../trace.md)) from the start to the first notebook (Ctrl held, movies off, with the main-script `only` filter and `result` breakpoint), the original and `snap` agree on 7,281 compared calls including `Voice.5`, `Game.11` and return values, apart from the logo's sound wait loop and three `MesWnd.3` calls whose text only the runtime's trace carries. The engine calls follow [engine-2017](../builds/README.md#engine-2017) with the four differences listed there; the trace probe is on that page.

## Notes

- Archives: `Script.arc` (with `LIBLARY.LIB`), `data.arc`, `layer.arc`, `layer2.arc`, `effect.arc`, `movie.arc`, `music.arc` and `voice.arc`, listed in `FileInfo.xml`. `data.arc` holds 22 `.AREA` layouts, 25 `.BIN` files and 311 `.VO` files (laid out as in 景の海のアペイリア).
- The message window, text, portrait, button bar, click-wait icon and title menu are laid out from the executable's own set-up code, not the layout shared with other games.
- Standing characters: the 2048 px picture scales about the middle of its top edge, at the screen's middle plus the slot's offset (slot 0: 0, 1: -400, 2 and 3: +400). The top is -1.84 x size (truncated) for names starting with a to i, else -120.
- A normal choice returns the picked option's own number plus one, not its place in the list.
- `Save.2`, `4`, `5`, `6` keep records of the script's string variables by table and key; the other games keep one number per entry.
- A line of text still pending when a script stops the music (`Music.2`) stays for the next `MesWnd.3`.
- Extras tabs are unlocked by bytes 3002 to 3005. A CG picture counts as seen only when the background and every layer match one of the 675 rows, and not while scene skip is on.
- The staff roll plays when `/Config/Movie/Play` is not 1; otherwise the script plays `end0N.vsd`.
- The notebook (`Game.22`) reads the chapter from byte 899 when c is large; bytes 800 and up decide what it shows. Its button works once byte 800 is set.
- Fill-in-the-blank puzzles: all 21 are in code, from the executable's table. The game seeds cloud and card positions from the clock; the runtime uses a fixed seed.
- A right click or Escape in a replayed scene (`h[69]` = 1, or at a message `h[55]` = 1) asks to go back to the scene list; yes ends the message with 1, a selection with -1. Read from the program.

## Skip and chapter 6

The skip button of the three deduction screens (20, 21 and 23) works when raw byte 7600 of the script variables (the area of `st.r8` and `ld.r8`, not the byte memory) is not zero. Only the scripts write it: before each deduction they copy its "solved before" byte (1100 to 1116) there, and set that byte to 1 once it is solved. Bytes from 1000 up are kept across games in the system flag file (the runtime's `system.json`), so skip is off the first time and on in later playthroughs.

Skip returns 2 and does not set byte 998. That byte, which opens a third option at `S02-03`, comes from the second option of the choice in `S01-33`, offered after byte 999 (second option in `S01-25`). Both choices need byte 1000, set once the chapter 3, 4 and 5 endings (bytes 1012, 1014, 1016) have all been reached.

To reach chapter 6: take that third option, then the second option at `S02-05`, `S02-06` and `S02-08`. This leads to `S02-16` and `S06_01` to `S06_21`; the case allocation is in `S06_14_B`.

The other chapters branch at the case choice of `S02-07`, which offers only the cases whose bytes (200 to 202) are set: chapter 3 is the second option at `S02-03`, then 優衣; chapter 4 is the first options at `S02-05` and `S02-06`, then 千歳; chapter 5 the same, then 羽矢.

Without `--path`, `snap` plays the same default story every time. This path goes through the chapter 3, 4 and 5 endings and the hidden route (`--plays 3` is enough; the fourth play begins inside the third):

```
silky-run snap <game folder> --lines 99999999 --plays 3 --path 1,0,0,0,1,0,0,0,0,1,0,0,0,1,0,1,1,2,1,1,1
```

`--skip-deductions` makes `snap` press skip instead of answering when it can. The staff roll shows with `--xml /Config/Movie/Play=0` (end of the chapter 3 route), and `--title 257` opens the extras with nothing unlocked.

## Not done yet

- Puzzles: the look of a held cloud and the flash length are not checked.
- Provisional: which layers the 1002 mosaic covers, and the black screen between a mosaic out and the next in when the script waits.
- Notebook: fades, hover look, the last victim page of chapters 3 and 4, and the unlock flags of a few extra blocks are not checked. The closing sound is assumed.
- Case allocation: whether the hover frame clears when the pointer leaves and the grow animation are provisional.
- The first line's baseline assumes the ascent of the game's font.
- The place of the memo's letters in the save box was not compared.
- Extras: click sounds, hover colours and the scene thumbnail animation are not checked; the extra CG, scene and ending entries added by 1.0.2.0 are not yet in the extras tables.
- The staff roll's timing is not compared.
- Trace: recorded only up to the first notebook (three `MesWnd.3` calls carry the line's text only in the runtime's trace).

## Where things are in the executable

Addresses in `ButterflySeeker.exe` 1.0.1.0 as linked (image base 0x400000). The code itself does not name them.

| What | Address |
| --- | --- |
| `Game` dispatcher (class 29; the command is in `edi` at 0x48b29d) | 0x48b270 |
| `Game.10`, portrait | 0x48b640 |
| `Game.11`, speaker name (kept with the line and the backlog) | 0x48b880 |
| `Game.13` dispatcher; character create, apply sprite, slot table (jump table), name class, apply (13.2), fade slides | 0x48bd70; 0x44a0a0, 0x448d40, 0x44b7f0 (0x44b860), 0x44b870, 0x44ac20, 0x449500 and 0x449630 |
| Name row drawn at the start of a line (message window method, box 262, 6) | 0x465f00 |
| `Game.12`, background and difference pictures | 0x48b990 |
| `Game.13`, standing characters | 0x48bd70 |
| `Game.14`, auto save point | 0x48c410 |
| `Game.16`, animated background overlay | 0x48c570 |
| `Game.17`, search view | 0x48c8d0 |
| `Game.18`, monitor overlay | 0x48cc20 |
| `Game.19`, centred picture with zoom | 0x48cf70 |
| `Game.20`, search select screens | 0x48f470 |
| `Game.21`, fill-in-the-blank puzzle | 0x48f680 |
| `Game.22`, notebook | 0x48fa00 |
| `Game.23`, case allocation puzzle | 0x48f8c0 |
| Fill-in-the-blank: setup and the sentence layout | 0x453480, 0x45a180 |
| Fill-in-the-blank: top of the sentence and its line count, the blank pictures by their looks, the frame and the "Information" label | 0x458ae0, 0x45b9a0, 0x455800, 0x455c60 |
| Fill-in-the-blank: drop judged in the sequential mode, check of 確定 | 0x457830, 0x457f10 |
| Fill-in-the-blank: judging the dragged-out condition, click handler | 0x457d50, 0x455320 |
| Fill-in-the-blank: table of the 21 puzzles (0xb4c0 bytes each) | 0x525860 |
| `Game.24`, picture on layer 6 | 0x48d430 |
| `Game.25`, tutorial screen | 0x48fae0 |
| `Game.1002`, mosaic and slush flash | 0x48a100, 0x48a870 |
| `Game.30` to `Game.33`, extras | 0x48e7f0 |
| `Game.110`, title menu | 0x48d7e0 |
| `Game.990`, staff roll | 0x48e6d0 |
| Staff roll: pictures and strip set up, clock, fades and strip, cancel | 0x485f70, 0x486780, 0x486820, 0x486680 |
| Staff roll: fade times table, strip times | 0x64ff80, 0x64ff18 |
| `Game.10.15`, notebook icon blink | 0x461af0 |
| Normal choice screen (`CNormalSelect`): hover, click | 0x46b090, 0x46b210 |
| Case allocation: card set-up with slot draw, pick-up, look redraw, click, card up next grown to the middle | 0x43fe80, 0x43edd0, 0x43f5a0, 0x43f0d0, 0x440c90 |
| Notebook: click handler, cancel | 0x46d4c0, 0x46d9c0 |
| Message window, text box, line break, portrait (region of the set-up and draw code) | 0x4638f0 to 0x466f30, 0x4623a0 to 0x462a00 |
| Message window tooltips: texts, balloon | 0x45f130, 0x4604a0 |
| Settings page, sound page (regions) | 0x44bea0 to 0x44d030, 0x482340 to 0x484060 |
| Sound page: voice letter to slider, names | 0x491290, 0x491170 |
| Save and load pages (region), save note, question box | 0x474e00 to 0x479d00, 0x47b1c0, 0x44f520 |
| Backlog, full screen and window (regions) | 0x436860 to 0x438e10, 0x4392c0 to 0x43bf90 |
| Frame of the system screens: open, close, button looks, help line | 0x486f80, 0x4876f0, 0x487d10, 0x4880a0 |
| Notebook opened by its button | 0x4b2870 |
| Glyph drawing | 0x4a0aa0, 0x4a0f40 |
| Title menu (`CTitle`, region) | 0x487d10 to 0x489500 |
| CG mode (`CCGMode`): page, click handler, cancel | 0x443de0, 0x4431a0, 0x4435d0 |
| CG mode: picture registration, picture table (675 rows of 0x24 bytes), entry table (83 rows of 0x10 bytes) | 0x444c20, 0x649fa0, 0x643b50 |
| CG view (`CCGView`): grid, full screen, next and previous picture | 0x4471d0, 0x447a30, 0x447f40, 0x4482f0 |
| Scene mode (`CHScMode`), music mode (`CMusicMode`), ending list (`CEndMode`): click handlers | 0x45d350, 0x468a60, 0x450300 |
| Music mode cancel | 0x468df0 |
| `Game.993`, screen shake | 0x48d920 |
| `Game.1002`, screen effect | 0x48db70 |
| `Game.1005`, zoom and white flash | 0x48de70 |
| `Game.1006`, animation list | 0x48dc80 |
| `Game.1007`, voice-timed pictures | 0x48e260 |
| `Game.1009` | 0x48e350 |
| `Game.1010` | 0x48e440 |
| Skip flag read by the search select, the puzzle and the case allocation (cached when each is set up) | 0x47d41b, 0x43e750, 0x453835 |
| `st.r8` (raw area store) | 0x49cc80 |
| `Flag.11` (merge bytes from 1000 on into the flag file) | 0x45cd60 |
| Question that leaves a replayed scene | 0x4b2190 |
