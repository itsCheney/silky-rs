# きまぐれテンプテーション

English | [简体中文](kimaten1.zh-CN.md)

Japanese build with the official update 1.04. The program is `kimaten.exe`, 2,039,808 bytes, version 1.0.4.0, linked 2019-12-16, SHA-256 `36148a0286bd9d31ceaec4323f4be987319bd759e68b5961c59c992b07b54700`. Engine profile: [engine-2017](../builds/README.md#engine-2017). Its own `Game` commands: [game-commands.md](../game-commands.md#きまぐれテンプテーション).

The player and `silky-run snap` run it; headless, `K1_ROUTE` reaches every ending. The E-mote models are the kind of the sequel ([kimaten2.md](kimaten2.md)), and calls with the same arguments share its code. The screens are its own.

## What works

"Compared" means compared with the original under Wine; the rest is read from the program.

- **Title**: main and extras pages, the changing face, sparkles, arrow keys. Buttons compared.
- **Message window and button bar**: all buttons, grey rules, fold, tooltips, voice, skip modes, jump. Partly compared.
- **Action menu**, with the skip button and its tutorial; **investigation**; **evidence choice** and cards. Action menu compared.
- **Option list** and **map**: compared (option list: first list only).
- **Notebook** (捜査手帳), with scroll bar, recording and keys: chrome, lock marks and help line compared.
- **Notices** and the notebook button's blink: compared, except slide timing.
- **Saves**: ten quick and ten auto save slots. 
- **Settings, sound, save, load and backlog screens**, the yes/no box and the save note: places and cells read from the exe. Not seen or compared.
- **Replay question** (return to the scene list): compared.
- **E-mote**: companion, standing models, CG models, voice-timed changes, white flash.
- **Effects**: looping screen effects, one-shot sequences, shake, text strips. Compared: `1001` types 0 to 4 and `1002` sub 1.
- **Extras**: CG mode (32 entries, 261 pictures), scene mode (8), music mode (24 tracks), Anne viewer.
- **Staff roll**: both versions.
- **Window menu**, Alt+F4, Alt+Enter, and the close button's quit question. Read; see [below](#menu-bar-and-keys).
- Full screen is kept from run to run; F1 flips auto read.

## Buttons and menus

### Message bar

Cells of `message_p.akb`: x = 682 + 44 × id, y = 440 + 36 × row (row 0 normal, 1 hover, 2 on, 3 grey); the fold button sits at x = 1210, the cross at (682, 584 + 33 × row). A grey button does nothing and plays nothing; a button that is on or grey ignores the hover. In the table "skipping" is skip-all or the jump (one skip flag), "fast" is read skip over a read line, "busy" is either of them at a message (not at a selection).

| Id | Button | Grey when | Press | Sound |
| --- | --- | --- | --- | --- |
| 0 | Save | busy, replay | save screen | OK |
| 1 | Load | busy, no save, replay | load screen | OK |
| 2 | Quick save | busy, replay | quick save | `ses_003` |
| 3 | Quick load | busy, no quick save, replay | quick load | `ses_004` |
| 4 | Voice loop | skipping, fast at a message; on while `/Config/Voice/Loop` | flips it | OK |
| 5 | Jump | skipping, a selection, replay, h68, fast, an unread line | jump | OK |
| 6 | History | busy, no log lines | backlog | OK |
| 7 | Auto | skipping, fast; on while auto read | flips `/Config/AutoRead` | OK |
| 8 | Read skip | skipping; on while `/Config/OneMes` | flips it | OK |
| 9 | Skip all | fast; on while skipping | flips the skip flag (ignored during the jump) | OK |
| 10 | Settings | busy | settings, on the page last left (`/Config/TopPage`) | OK |
| 11 | Notebook | skipping, fast at a message, replay, byte 899 off | notebook screen | OK |
| 12 | Fold | skipping, read skip | folds or unfolds the bar | OK |
| 13 | Cross | never | hides the window | cancel |

`/Config/OneMes` is the read skip (既読スキップ), not a one-message mode. It stops at unread text but stays on and goes on at the next read line; turning it on unfolds the bar; a right click at a message, or a selection (unless skipping is kept after choices), turns it off. The jump shows `skip.akb`, passes read lines at once and ends at unread text or a selection.

### Selection screens

The action menu, investigation, evidence choice, option list and map share eight system buttons: 0 settings (system page), 1 settings (sound page), 2 backlog, 3 save, 4 load, 5 quick save, 6 quick load, 7 notebook. Sounds are as on the message bar (all eight play OK in the option list). The grey rules are the same, except that the option list greys button 5 while the notebook is locked and never greys 6 or 7.

### Menu bar and keys

The exe's window has a menu bar (resource 105):

| Menu | Item | Does |
| --- | --- | --- |
| 終了 | ゲームの終了 | quits (as the window's close command does) |
| 終了 | タイトルへ戻る | returns to the title |
| ウィンドウ | 最小化, 最大化, 元のサイズに戻す | window size |
| ウィンドウ | ウィンドウ設定 | window settings |
| メッセージ | 既読スキップ | flips `/Config/OneMes` |
| メッセージ | 文章自動再生 | flips `/Config/AutoRead` |
| 環境設定 | (no items) | settings |
| ヘルプ | 電子マニュアル | opens the manual in the game folder |
| ヘルプ | バージョン情報 | version window |

Keys (accelerator table 108): Alt+F4 quits, Alt+Enter switches full screen, F1 flips auto read. Menu 103 belongs to a debug build and is never loaded.

Quit asks as soon as no box is up; back to the title and settings wait until a message or a selection waits with nothing over it. Title and settings are greyed by bits 4 and 8 of variable G 55, quit while a box is up, and the close button asks the same question as quit. The player shows the menu on Windows and macOS (none on Linux; the keys still work). Window settings, manual and version are greyed.

## Notes

The runtime reads the update's `update.arc` over the other archives, newest first.

### Saves and kept state

- Ten quick slots (100 to 109) and ten auto slots (110 to 119) are stacks with the newest first; quick load reads 100. The runtime's quick files are `quick`, `quick02` to `quick10`.
- Continue is lit by a latest-save record. A numbered or quick save sets it (auto save does not); deleting that slot, or clearing all, clears it even if other saves remain. Saves made before the runtime kept the record leave it grey until the next save.
- `/Screen/Status` is 1 windowed, 2 full screen, 3 minimised (3 starts in a window).
- `/Config/MesWnd/WndOpen` keeps the bar's fold state. Unfolding through read skip does not write it. A new game or a load never starts read skip from `/Config/OneMes` (a load writes 0). Right-click mode 3 toggles read skip but leaves a folded bar folded.
- Bytes from 1000 on are kept outside a game in `system.json`; the notebook opened from the title shows the copy the scripts keep there, with an open-all button (`archive00_p.akb`).
- Extras unlock bytes: CG, scene, music 0xbba to 0xbbc, Anne viewer 0xbbd, notebook 0xbbe. Byte 0xbbf unlocks the skip tutorial, 0xbc0 marks it shown.
- The save thumbnail is 192 x 108. On the five selection screens the runtime takes it from the screen as drawn, so it shows the selection, as in the original.
- The exe greys the message bar's load button by a "some save exists" saved variable; the runtime looks at the slots.

### Waits, input and replay

- Skip mode ends message waits but not animation or effect waits (`Game.10`, `40`, `999`, `1001`, `1002`, E-mote fades); clicks do not end them either. The `Game.1000` strip wait ends on Enter, Ctrl or a click, not on skip mode. Scene skip never shortens a wait already running.
- A voice does not play when its line starts with Ctrl held or in skip mode.
- Right click on the action menu, investigation, evidence choice, option list, map without a back button and extras follows `/Config/System`: 0 puts the buttons away (the next right click brings them back), 1 auto read, 2 settings, 3 read skip, 4 load, 5 save.
- The `/Config/DisplayEffect/Speed` setting scales awaited effect timelines: 1 halves each key's frames and the first wait, 2 plays them in one frame. Unawaited ones keep full length.
- A right click or Escape at a message in a scene replay (h69) asks "return to the scene list?" (dialog 7, `dialog.area`: 0 yes, 1 no, 256 the "don't ask" box, `/Config/Dialog/07/Enable`). Yes makes the message wait answer 1, which the script takes as the return. Enter presses the button under the pointer; Space does nothing. An active skip, auto or hidden window is cleared first, without asking.

### Screens

- Option list: option n is on while byte 7500 + n of the raw area is 1 (the script sets bytes 7500 to 7563 before opening; unavailable options clear theirs). Labels are centred by 24 px cells but drawn with 28 px cells, a quirk that is copied.
- Map: a room is locked while its byte (0 to 5) is 0; byte 810 + room marks it visited.
- Evidence held: bytes 224, 231, 212, 213 and 138.
- Notebook: 36 entries, byte 900 and on: 0 locked, 1 read, 2 or 3 new. No `Game` command opens it. One entry plays `kt_b0155`, `kt_c0201`, `kt_b0156`, `kt_c0202`, `kt_c0203` in turn.
- CG mode: picture `i` is seen when bit `i % 8` of byte `3300 + i / 8` is set; nothing is registered while h69 is set. Scene mode: bytes 3101 to 3108. Music mode: bytes 3051 to 3074. Anne viewer: outfits open by bytes 3010 and on.
- Staff roll: a card for 8 s, the strip (1280 x 3080) rises from 13 s to 107 s. A press ends it only while bit 11 of global 55 is set.
- The title sparkles (`Prism.akb`, 20 sprites, layer 30) use a fixed seed, so runs repeat.

### E-mote

- Models: `_h0007` has faces 0 to 7, `_h0813` faces 8 to 13, two files per costume, same key as the sequel. The driver's axes are opposite to the sequel's: positive x moves right, positive y down.
- Companion: size 0.35 at (-542, 400). Standing slots are at x 0, -400, 400; y follows the size.
- `Game.1007` `.vo` files list changes timed from a voice line's start. Record kind 2 (pictures in a layer) is used by no file of the game.
- `Game.40.100` flash: the model's colour byte runs from 0x80 (unchanged) to 0xff (channels doubled, clamped), multiplying each mesh as drawn and leaving alpha alone.
- Models removed by `40.3` and `40.4` keep animating while they fade and slide 48 px.

### Effects

- `Mouse.4` returns the wheel counter and `Mouse.5` sets it; the voice wait clears it and ends once it is not 0.
- `1001` types: 0, 1, 4 soot; 2 darkening pulse; 3 adds two waving screen copies; 5 red room; 6 swelling lights with a sound (awaited); 7 turned, doubled screen with streaks; 8 eight-picture film. An effect copies the base background (no overlays, models or window) once at its start and uses that throughout.
- Depth: an effect at 3 or below draws between the standing models, 4 to 36 over them and under the companion (depth 37), the rest over everything. Lights, film and the `1002` flashes and pictures blend additively.
- Types 2 and 3 pick the darkening depth (128, 64 or 24 of 255) each 136-frame lap; the original draws it from the clock, the runtime from the stage's generator. Type 5's room stays after stopping until `1002` sub 4, 5 or 6 replaces it.
- `1002` sub 1 puts its black at depth 0, under the standing models in front and over the background, including the `Game.1000` strips already baked into it. The runtime puts the strip pieces at depth -1, which looks the same.
- `1002` pictures: sub 4 arg 0 uses `eff02` then `HG011100_02`, arg 1 `eff08` then `HG011100_03`; sub 5 `eff08` then `eff09`; sub 6 `HG011400_01` and `_02`.

### Edged text

The notices, the notebook's help line and the Anne viewer's rows and help line share one routine: a 24, 20 or 16 px cell; a bold font of cell height minus 2 (GDI cell height, so ascent plus descent) from `/Font/Face` (default MS Gothic); the glyph at (1, 1) with an edge drawn eight times around it. Script global 29 selects bold (bit 0), edge (bit 1), another draw mode (bit 2) and shadow (bit 3); `START.mes` sets the first two. The runtime fits its font the same way but keeps the glyph's own width, not the narrower one the exe asks for. Against the original a line differs by a pixel here and there.

## Not done yet

- The system screens have not been looked at, only their clicks tried headless. The backlog's text baseline is a guess.
- A save at a selection holds the message before it. Loading shows that message and then the selection again; with several selections in a row, what the scripts set from the earlier answers is lost.
- With the E-mote CG switch off, a CG still fades in; the original shows it at once.
- The menu's window settings, manual and version entries are not carried out, and the menu has not been tried on Windows or macOS.
- Effect types 5 to 8 and `1002` subs 2 to 6 are not compared with the original (`1002` sub 3 is too short to capture; only the type 6 and 8 and sub 2 frame counts were checked against the exe).
- Notice slides and the step down are frame counts in the exe, so the original's speed follows its frame rate; the runtime does not reproduce the 100 to 200 ms stagger seen under Wine.
- The y origin of a model (350 on screen) was fitted on one screenshot, not read from the exe.
- The fold bar's 15 ms step is inferred, not read directly.
- Option list text: glyph shapes differ, and headless frames leave history and load lit where the original greyed them.
- Edged text off the three screens above (message window, option lists, balloons) still uses measured sizes.
- A right click on the map did nothing in one Wine run although the exe cancels there; taken as a test artefact.

## Headless routes

`K1_ROUTE` lets a headless `silky-run snap` reach every ending (`05_bad1`, `05_bad2`, `05_03_5` with `ed00`, `06_2`, `06_1` with `06_TRUE` and `ed01`, `06_BAD3`). Use it with `--path 0`. Entries are separated by `;`.

- `sel=LABEL,...`: at a talk list, takes the first listed label found. Other lists go as before.
- `KIND@SCRIPT=N,...`: forces the result of a screen (`actmenu`, `area`, `exselect`, `item`, `map`) in that script, one per screen in turn.

Routes for `sel=`:

| Ending | Labels |
| --- | --- |
| bad2 | 耐える,断じてイチャイチャしない,振り払う,可愛いおじさん,あまり読まない,これ以上は近づかない,その場に腰を下ろす,声をかけつづける |
| ed00, 06_2 | 耐える,ここではイチャイチャしない,振り払う,実はまだ……,参考になります,漫画の好みを聞いてみる,知っていると答える,可愛いおじさん,あまり読まない,これ以上は近づかない,その場に腰を下ろす,声をかけつづける |
| true | 抱きしめる,ここではイチャイチャしない,振り払う,これ以上は近づかない,その場に腰を下ろす,声をかけつづける |
| bad3 | 抱きしめる,イチャイチャしていく,振り払う,実はまだ……,参考になります,漫画の好みを聞いてみる,知っていると答える,可愛いおじさん,あまり読まない,これ以上は近づかない,その場に腰を下ろす,声をかけつづける |

## Where things are in the executable

Addresses in `kimaten.exe` of the build above. The code itself does not name them.

| What | Address |
| --- | --- |
| `Game` dispatcher (vtable 0x53d328) | 0x496800 |
| Window: shared init, window init, colour fill | 0x470f00, 0x4755b0, 0x475830 |
| Window: text box reset, begin message and position, update | 0x475a00, 0x476680, 0x476be0 |
| Window: hide and close, typewriter, name draw, name parameters | 0x475ff0, 0x478f60, 0x477960, 0x541ec0 |
| Window: `Game.11`, button state (reads h69), draw a cell, hover | 0x496fa0, 0x472350, 0x472740, 0x471a30 |
| Window: area updates, skip toggles, scene skip | 0x477500, 0x478130, 0x471260 |
| Window: bar slide down and up, fold button handler, `Game.10` sub 15 blink | 0x4731a0, 0x472e30, 0x473500, 0x473bc0 |
| Window: open and close, tooltip balloon | 0x471bd0, 0x471cf0, 0x472950 |
| Window: open save, load, backlog, settings, notebook | 0x4c00d0, 0x4c0100, 0x4bffa0, 0x4c0130, 0x4c0350 |
| Message window vtables | 0x53af2c, 0x53af44 |
| Wait mark: vtable, draw frame, step | 0x53bea0, 0x4839e0, 0x483aa0 |
| Sound defaults: OK `ses_001`, cancel `ses_002` | 0x49d2e0, 0x49d310 |
| Action menu: `Game.42`, create, init, run | 0x49c1e0, 0x441e50, 0x442040, 0x442400 |
| Action menu: draw, click, hover, right click | 0x443390, 0x443520, 0x443fd0, 0x4429b0, 0x442940, 0x442e40 |
| Action menu: system button enabled | 0x443d30 |
| Investigation: `Game.41`, create, init, run | 0x49c0c0, 0x4484a0, 0x4486d0, 0x448a40 |
| Investigation: hover, tint, draw, pixel, help line, click, cancel | 0x448fe0, 0x44a150, 0x4495b0, 0x449060, 0x449f30, 0x4490f0, 0x4493d0 |
| Evidence choice: `Game.46`, create, init, run | 0x49c400, 0x46bef0, 0x46c110, 0x46c560 |
| Evidence choice: layout, draw, help line, click, tables | 0x46d520, 0x46d3d0, 0x46de60, 0x46cb90, 0x570110, 0x541f40 |
| Evidence cards: `Game.47`, setup, animation | 0x49c770, 0x46e0f0, 0x46e300 |
| Option list: `Game.45`, vtable, create, init, run | 0x49c4f0, 0x53a474, 0x4618f0, 0x461ae0, 0x461f10 |
| Option list: open (`areaselect.area`), hover, click, cancel | 0x462430, 0x462630, 0x4626f0, 0x462970 |
| Option list: draw by id, sprite layout, page layout | 0x462df0, 0x462ff0, 0x463190 |
| Option list: option cell draw by id (tests the on flag), flag base set in init (this+0x130) | 0x462df0, 0x462430 |
| Option list: bar state (id 5 grey by byte 899), help line, cell draw, up and down arrows | 0x463ff0, 0x464240, 0x463960, 0x463a30, 0x463b00 |
| Option list: up and down strings, back help string | 0x53a454, 0x53a458, 0x5380d8 |
| Help lines: investigation (「ここを調べる」), action menu strings, evidence strings | 0x5380c8, 0x53793c..0x537988, 0x53a77c..0x53a7c4 |
| Standard selection | 0x47c530, 0x47c970 |
| Map: help line by id, highlight by id, floor frames | 0x470b20, 0x470070, 0x470220 |
| Map: `Game.43`, vtable, create, load assets | 0x49c2f0, 0x53aba4, 0x46f210, 0x46f340 |
| Map: run, init, exit fade, show, hide | 0x46f690, 0x46f7e0, 0x46f7c0, 0x46f610, 0x46f650 |
| Map: hover, click, right click, keyboard | 0x46f8c0, 0x46f930, 0x46fc40, 0x46fe70..0x46ffd0 |
| Map: draw static, element, info line, info text, fade in and out | 0x470220, 0x470070, 0x470b20, 0x4709a0, 0x470580, 0x470790 |
| Map: place positions, room info strings, menu info strings | 0x570150, 0x53ab10, 0x5379a4 |
| Notices: `Game.44`, sub table | 0x49c600, 0x49c754 |
| Notices: create, init, add, frame, show, clear | 0x46b760, 0x46b8b0, 0x46b940, 0x46b9b0, 0x46bb20, 0x46be30 |
| Notices: build strip, draw text, strip step, created in the game object | 0x46b190, 0x46b680, 0x46b570, 0x4bed10 |
| Window: hover tooltip, balloon text, `Game.10` sub 15 balloon | 0x471790, 0x472870, 0x472950 |
| Notebook: vtable, create, exit, init, update, click | 0x53bca8, 0x47e140, 0x47e4d0, 0x47e5c0, 0x47e6c0, 0x47e7e0 |
| Notebook: draw element, static, list, page | 0x47f1c0, 0x47f740, 0x47f880, 0x480ed0 |
| Notebook: scroll bar draw, thumb draw, drag loop | 0x480490, 0x4805a0, 0x480640 |
| Notebook: select entry, info line, voice lines and next line, unlock all | 0x480a70, 0x47ffe0, 0x482100, 0x4821b0 |
| Notebook: fade in and out, wheel, thumb press | 0x47fb60, 0x47fda0, 0x47edb0, 0x47ee70 |
| Notebook: keyboard (up, down, left, right), entry variable table | 0x47eeb0, 0x47ef70, 0x47f040, 0x47f110, 0x5368f0..0x536980 |
| Notebook: menu button state (grey or current), help text draw, pointer to element, element lookup | 0x4904e0, 0x4908b0, 0x49cd50, 0x49ccc0 |
| Skip tutorial: vtable | 0x53cf34 |
| Skip tutorial: create, open, hover, press and close | 0x4928a0, 0x4929e0, 0x492ae0, 0x492bb0 |
| Skip tutorial: fade in, fade out | 0x492d80, 0x492f30 |
| Skip tutorial: modal run, run loop, opened from the skip press | 0x444660, 0x4b1510, 0x4429b0 |
| Confirm dialog: build, press, right click | 0x45c6d0, 0x45c9b0, 0x45ca50 |
| Selection screens (action menu, investigation, evidence, option list): 12-frame fade in and out, blocking, no input meanwhile | 0x4cb9e0 (arg 1), 0x4b1510 |
| Confirm dialog and tutorial: fade in 12 and 8 frames, no input meanwhile | 0x45c6d0, 0x492d80, 0x492f30 |
| Text strip wait (`Game.1000`): ends on Enter, Ctrl or left click | 0x4b1510 |
| Extras: CG cell sound check on g[16] (value at +0x204) | 0x49a1d0 |
| Message bar buttons 0 and 2 grey on h[69] (+0x8a4) | 0x472350, 0x443d30 |
| Bar state shared by action menu, area, item and map; callers | 0x443d30, 0x4429b0, 0x443390, 0x4490f0, 0x4495b0, 0x46cb90, 0x46d3d0, 0x46f930, 0x470070 |
| Bar state: history test (window flag), log line count | 0x42ac20, 0x443ce0 |
| Window flags default 0x57 | 0x4c1380 |
| Save flags: slot scan, set | 0x486e60, 0x4886c0, 0x488510 |
| Replay right-click confirm | 0x4bfa80 |
| Sprite animation wait (blocking flag +0x4d, key wait bit), per-cell effect speed | 0x4cb9e0, 0x4cdee0 |
| Snapshot bit: capture if needed | 0x4c0310 |
| `Mouse` class table, `Mouse.4`, `Mouse.2`, `Mouse.3` | 0x4b6090, 0x4b6310, 0x4b6180, 0x4b6240 |
| Input device: vtable, get and set (vtable +0x3c, +0x40) | 0x53fb94, 0x4c4da0, 0x4c4db0 |
| Cursor show and hide, wheel notch handler | 0x4c4fb0, 0x4c50c0 |
| Wait loops that read the wheel counter | 0x42ae60, 0x4b1510 |
| Title: start, create | 0x4912d0, 0x490e10 |
| Title: `Game.110`, tab lock check, button state | 0x497c90, 0x491470, 0x491a50 |
| Title: source cells (main, extras, widths), destination cells | 0x570180, 0x570198, 0x570240, 0x5701e0, 0x570210 |
| Title: extras buttons start, main start, fall-out, bounce | 0x491ff0, 0x492190, 0x4920a0, 0x492450 |
| Title: tick, face change and fade | 0x492380, 0x492530, 0x4926d0 |
| Title sparkles (prism): create sprites, update, spawn, step, random | 0x45d2b0, 0x45d480, 0x45d3d0, 0x45d400, 0x45d550, 0x45d690, 0x45d790 |
| Title sparkles: MT seed, MT draw | 0x45cff0, 0x45d040 |
| Title sparkles: sprite create (layer 30), sprite create base | 0x45d480, 0x4b3590 |
| Title buttons: create (layer 1), create call | 0x490e10, 0x4b1e90 |
| Sprite layer set and sort | 0x4cd820, 0x4cfae0 |
| Title sparkles: constants (alpha table 0x541e40) | 0x541e40, 0x541ee0, 0x541da4, 0x541d10, 0x541e08, 0x541df8, 0x541da0 |
| Extras: mode loop, `Game.30` to `Game.33` | 0x49a1d0 |
| CG mode: picture table, view and registration copies, grid entries | 0x56ad70, 0x56d250, 0x56ab60 |
| CG mode: page draw, element states, info strings, unlock and dialog, dialog draw | 0x450f80, 0x450b60, 0x451b20, 0x451d20, 0x45c6d0 |
| CG registration: by background name (reads h69), by id, `Game.12` | 0x452380, 0x4527c0, 0x4970b0 |
| CG view: create, draw, handlers | 0x452b70, 0x453a70, 0x454340, 0x454660 |
| Extras: CG mode press, right click; CG grid press, right click | 0x450220, 0x450690, 0x453180, 0x453370 |
| Extras: scene mode press | 0x469a40 |
| Extras: music mode press, right click | 0x479fd0, 0x47a340 |
| Scene mode: flags 3101 to 3108, percent table, frame counts | 0x56f730, 0x56f760, 0x5368c8 |
| Scene mode: draw, hover animation, percent | 0x46a4a0, 0x46aa40, 0x482c20 |
| Music mode: list draw, row state, scroll, volume, play | 0x47b3b0, 0x47a840, 0x47b530, 0x47b0c0, 0x47ae30, 0x47ab90 |
| Tabs: availability (0xbba and on), CG percent, digits | 0x482960, 0x4829d0, 0x482ce0 |
| Anne viewer: mode loop case, create, init, result, run start | 0x49a1d0, 0x444270, 0x4443f0, 0x444660, 0x4447e0 |
| Anne viewer: hover, press, right click, wheel, release, keyboard | 0x444880, 0x4448e0, 0x444c40, 0x444cc0, 0x444d90, 0x444dd0..0x445170 |
| Anne viewer: slider knob, draw element, draw all (unlock bytes 0xbc2 to 0xbcd), button fade in and out | 0x445310, 0x4453b0, 0x445850, 0x445ce0, 0x445ef0 |
| Anne viewer: slider drag, motion rows ("アクション%03d" at 0x537cd4), scroll | 0x446100, 0x446580, 0x446640, 0x446980, 0x446e90 |
| Anne viewer: scroll bar press and drag loop, bar map, knob redraw | 0x446980, 0x446e90, 0x446d30 |
| Anne viewer: help text rect table | 0x541fe0 |
| Anne viewer: model load (names 0x537ce4..0x537d14), face, outfit, face picture | 0x446f10, 0x447520, 0x447590, 0x447740 |
| Anne viewer: motion press with stop-first list, model swap, glyph box, pose cycle | 0x4475f0, 0x4476f0, 0x447810, 0x4479c0 |
| Anne viewer: glyph draw with edge flags, font size, font create, glyph blit | 0x4adfc0, 0x4adef0, 0x4ae250, 0x4ae2e0 |
| Edged text fonts: positive height (cell height) and average width, normal (cell, cell / 2, 400) and bold (cell - 2, cell / 2 - 2, 700) | 0x4adef0, 0x4ae250 |
| Replay question: dialog vtable (Return and keypad Enter press, Escape, keypad 0 and Delete cancel, Space empty), its key loop | 0x53a060, 0x4b1510 |
| Edged text: font face config key, glyph box and baseline (grey bitmap, ascent), text callers with their cells | 0x4d97a0, 0x4adfc0, 0x4ae2e0, 0x447810, 0x46b680 |
| Sounds: OK, cancel | 0x4b2010, 0x4b2110 |
| Anne viewer: help text (table 0x537d38..0x538014), unlock | 0x447b00, 0x447f30 |
| E-mote: `Game.10`, scene skip check | 0x496c10, 0x471430, 0x4713e0 |
| E-mote: `Game.10` sub 6 load (x -542, y 400, 0.35, fade 16) | 0x43fc20, 0x43fcc0 |
| E-mote: `Game.10` subs 7, 8, 9, 11, 12, 13, 16, 17 | 0x43dd60, 0x43fef0, 0x43ff50, 0x4401f0, 0x43fbe0, 0x43db10, 0x43da70, 0x43de30 |
| E-mote: `Game.10` subs 10, 14 (message window) | 0x475b60, 0x4763a0 |
| E-mote: companion, fade wait | 0x4402b0, 0x440100, 0x440250 |
| E-mote: `Game.40`, subs 0 and 12 load, slot x table, costume name to id | 0x49b3b0, 0x43b5c0, 0x43c6f0, 0x43c770 |
| E-mote: `Game.40` y formula constants | 0x541da4, 0x541de0, 0x541d28, 0x541e10 |
| E-mote: `Game.40` subs 1, 2, 3, 4, 8, 9 | 0x43c1a0, 0x43bd70, 0x43be90, 0x43bda0, 0x43bf60, 0x43c290 |
| E-mote: `Game.40` subs 13 to 18 | 0x43b9f0, 0x43b930, 0x43b990, 0x49bd40, 0x43c1f0, 0x43c9c0 |
| E-mote: `Game.40` subs 21 and 31 | 0x43c170, 0x4403f0, 0x439cd0, 0x43ef20, 0x43f3a0 |
| E-mote: `Game.40` sub 100 white flash, white-out vtable | 0x43b210, 0x5378b4 |
| E-mote: standing model manager | 0x43ba40 |
| E-mote: main timeline, face, extra timeline | 0x4361a0, 0x4362f0, 0x436510 |
| E-mote: `Game.48`, load, face, remove, fade out, main timeline | 0x49bea0, 0x439a00, 0x43a4b0, 0x439d10, 0x439b60, 0x439be0, 0x43a6e0 |
| E-mote: CG model vtables, fade in and out | 0x537148, 0x537160, 0x537250, 0x440a20, 0x440b40 |
| Voice-timed models: `Game.1007`, `.vo` parser, record start, reset | 0x499990, 0x464a10, 0x464cc0, 0x464c70 |
| Voice-timed models: kinds 0 to 4 | 0x465200, 0x465900, 0x4663e0, 0x466c90, 0x467fb0 |
| Strip wipe: `Game.1000`, setup, start | 0x498310, 0x46e6d0, 0x46e800 |
| E-mote colour (`Game.48`, `Game.40`) | 0x43b210, 0x441d50, 0x441d70, 0x441d90, 0x43ce40 |
| E-mote colour: `emotedriver.dll` SetColor | 0x10002790 -> 0x10014690 |
| E-mote colour: model colour set (vtable +0x124) | 0x43ce40 |
| E-mote colour: pixel shader with the (2,2,2,1) multiply (`emotedriver.dll`) | 0x1009fab0 |
| `Game.35`: handler and subs | 0x49aeb0, 0x46eb60, 0x46edd0, 0x46f010 |
| `Game.993`, `999`, `14`, `961`, `13` | 0x497db0, 0x4981f0, 0x497b40, 0x49b1d0, 0x4974a0 |
| `Game.1001`, `1002`, `1006`, `1009`, `1010`, `1011` | 0x4985b0, 0x498000, 0x4993f0, 0x499a60, 0x499b50, 0x499d20 |
| `Game.10008`, `10009`, `989` | 0x49ca40, 0x49c990, 0x499df0 |
| `Game.1003`, its callee | 0x496a34, 0x4bec70 |
| Effect classes: soot vtable, create, setup, update, spawner | 0x53a3ec, 0x45ff50, 0x460060, 0x460370, 0x4603e0 |
| Effect classes: soot speck setup, update, cleanup of dead specks | 0x45fc40, 0x45fe70, 0x4607b0 |
| Effect classes: film (type 8) vtable, create, start, update, picture start | 0x53a3b0, 0x45f650, 0x45f770, 0x45f8a0, 0x45f8d0 |
| Effects: wait on a `1002` sub (blocking, no key ends it) | 0x4cb9c0 |
| Wheel counter: getter and setter (input vtable), accumulation in the window procedure | 0x4c4da0, 0x4c4db0, 0x53fb94, 0x4c50c0 |
| Strip wait (`Game.1000`): key list, timer after the wipe, start | 0x46ea90, 0x46ea00, 0x46e8e0 |
| Message wait loop: skip delay, scene-skip sleep check | 0x42ae60, 0x42ac20 |
| Input ids (Shift 0x102, Ctrl 0x103, held flag 0x108) | 0x4a02a0 |
| Ctrl at a message start: no voice (two copies) | 0x47711a, 0x478d8b |
| Quick save (stack of ten, writes 100), auto save (stack, writes 110), slot move (renames the three files) | 0x488510, 0x4886c0, 0x488f40 |
| Slot file names (`SaveData%03u.dat`, `FLAG%03u`, `sel%03u`) | 0x4d90f0, 0x4d8ef0, 0x4d92f0 |
| Replay question: build (title or scene list), build of the box, element states, press, dialog text table | 0x4bfa80, 0x45baf0, 0x45c130, 0x45bea0, 0x5368a4 |
| Replay question: argument table (dialog 6 title, dialog 7 scene list; script names) | 0x53f83c |
| Snapshot: capture, gate (bit 0 allowed, bit 1 taken) | 0x4a18e0, 0x4c0310 |
| Snapshot: selection screen start sets bit 0 (when h69 is 0), run clears bit 1 then bit 0; action menu bar (save, load, quick save, quick load) | 0x442400, 0x442580, 0x4429b0 |
| Save thumbnail: write (192 x 108 halftone, rows bottom up), read, file name | 0x487780, 0x487930, 0x4d91f0 |
| Voice at a line start: skip flag check, set and play (Ctrl check, play) | 0x4768df, 0x478d10, 0x478d98, 0x478dac |
| Message right click and Escape (modes off, show window, question or hide) | 0x478130 |
| Replay question: fade in (12 frames), close, cancel, OK and cancel sounds | 0x45c3c0, 0x45bd80, 0x45bfb0, 0x4b2010, 0x4b2110 |
| Edged text flags (global 29: bold, edge, draw mode, shadow); script globals get and set | 0x4adfc0, 0x4a9060, 0x4a9fe0 |
| Effect classes: random numbers (rejection sampling) | 0x45d040 |
| Effect classes: S0402 vtable, setup, init (depth pick, called each lap), update, per-row wave | 0x53a2bc, 0x45d950, 0x45da50, 0x45dad0, 0x45dc00 |
| Effect classes: S04022 constructor, setup, init, update | 0x45de90, 0x45dfc0, 0x45e190, 0x45e590 |
| Effect classes: S04022 piece placement, key, random | 0x45e5f0, 0x45e8a0, 0x45e9b0 |
| Effect classes: S04022 end (clears its layer to black) | 0x45e560 |
| Effects: standing model depth sort | 0x43c2e0 |
| Effects: sprite depth sort (lower first, stable), set-depth with -1 leaving the list; strip wipe end copying into the background layer | 0x4cee80, 0x4cf260, 0x4cd820, 0x461330 |
| Effects: `1002` sub 1 and sub 6 handlers, picture loader with depth argument | 0x493340, 0x493d50, 0x4b3590 |
| Effects: sprite default depth, layer constructors, script layer create and set-depth calls | 0x4cd6e0, 0x4cc240, 0x4b9a30, 0x4ba800 |
| E-mote: companion depth argument (37, the leaving copy 36) | 0x43fc20, 0x43fcc0 |
| E-mote: per-mesh colour (mesh draw with the colour multiply) | 0x1009fab0 |
| Effects: key start (calls the effect's init each lap), key end, per-frame step | 0x4cdbf0, 0x4cdc60, 0x4cdb20 |
| Effect classes: S0405 constructor, setup, mover update, mover setup, mover init | 0x45ea80, 0x45ebb0, 0x45eec0, 0x45f0f0, 0x45e9f0 |
| Effect classes: S0501 vtable, setup | 0x53a37c, 0x45f400 |
| Effect classes: S0501202 constructor, init, update, next picture | 0x45f650, 0x45f770, 0x45f8a0, 0x45f8d0 |
| Effect classes: prism, spiral, string animation vtables | 0x53a28c, 0x53a410, 0x53a440 |
| String animation (unused), key constructor, copy, add | 0x493160, 0x4ce390, 0x4ce410, 0x4cd8b0 |
| Timeline: push, blocking run, graceful stop; key stepper, finish all | 0x4cbec0, 0x4cb9e0, 0x4cbd40, 0x4cdce0, 0x4cd950 |
| Sprites: SetZ, z-list, manager draw; texture draw (additive), transform | 0x4cd820, 0x4ce700, 0x4ce940, 0x4d04c0, 0x4d06a0 |
| Sprite factory, character z table, background loader | 0x4b3470, 0x43c6f0, 0x490b60 |
| Sprite animation task class vtable, blocking wait, non-blocking registration | 0x53ffa4, 0x4cb9e0, 0x4cbec0 |
| Companion model class constructor, model part class constructor | 0x43d270, 0x435e60 |
| E-mote driver Skip, Pass, Step (vtable slots) | 0x10c, 0x110, 0x114 |
| `Game.1002` subs 1 to 6 | 0x493340, 0x4948c0, 0x4945a0, 0x493510, 0x494160, 0x493d50 |
| Staff roll: `Game.990`, vtable, create, start, skip, update | 0x49a0b0, 0x53cb5c, 0x48eec0, 0x48f290, 0x48f430, 0x48f530, 0x48f5e0, 0x48f580 |
| Staff roll: timing tables (roll 106999 ms, strip 1280 x 3080) | 0x56f728, 0x56f784 |
| Message bar: press, actions (message, selection), redraws | 0x473500, 0x477500, 0x47c970, 0x471220, 0x471e00, 0x471e60 |
| Message bar: tooltip strings | 0x53acc4, 0x53ace4, 0x53ad00, 0x53ad14, 0x53ad4c, 0x53ad68, 0x53ad7c, 0x53ad94, 0x5385b0 |
| Jump: start, end, stop; checked at a message start, ended at a selection | 0x471260, 0x471430, 0x4713e0, 0x476680, 0x47c530 |
| Read line check, `OneMes`, `AutoRead`, `Voice/Loop` | 0x42b200, 0x49da10, 0x49da30, 0x49d5e0 |
| Window sound methods (vtable 0x53af44 +0x84 OK, +0x88 cancel) | 0x4b2010, 0x4b2110 |
| Selection bar presses: action menu, investigation, evidence, map, option list | 0x4429b0, 0x4490f0, 0x46cb90, 0x46f930, 0x4626f0 |
| Help lines: action menu, option list, map, evidence, notebook; system button strings | 0x443fd0, 0x464240, 0x470b20, 0x46de60, 0x47ffe0, 0x5379a4..0x537a48 |
| System screens by tab (jump table 0x4c065c), settings by `TopPage`, `TopPage` writes (system, sound) | 0x4c0350, 0x4c0130, 0x459950, 0x4592e0, 0x48d4e0, 0x48d1c0 |
| Title: vtable, press, keys (up, down, left, right), pointer to element | 0x53cdcc, 0x491470, 0x491950, 0x491980, 0x4919b0, 0x491a00, 0x49cd50 |
| Latest-save record: set, cleared by delete and clear all | 0x488ac0, 0x486e60, 0x487210 |
| Menu bar: load (menu 105), command handler, window procedure, accelerators (table 108), close item | 0x4c4350, 0x4ddc10, 0x4c3a10, 0x4c4950, 0x4d7d50, 0x4bf660 |
| Read skip: on-press flag set and cleared, message start sync, cleared at a selection screen unless `/Config/SkipContinue/Enable` | 0x473760, 0x4737b7, 0x476778, 0x4424c0, 0x49e700 |
| Display mode: start-up (`/Screen/Status` 2 posts full screen), `Status` writes (3, 2, 1), full and window switch | 0x4dd1e0, 0x4dd3f0, 0x4dd480, 0x4dd570, 0x4c4820, 0x4c4850 |
| Menu rule table init (table 0x5703b0), pending-request consumer | 0x425cf0, 0x49f4d0 |
| `/Config/OneMes` watcher (unfolds and writes `WndOpen`), load turning read skip off | 0x471e60, 0x47c7f0, 0x4ac9c0 |
| Quick save (slot 100), auto save (slot 110), `onemes.dat` bit set and test, sprite create | 0x488510, 0x4886c0, 0x4af520, 0x4af5c0, 0x4b1ec0 |
