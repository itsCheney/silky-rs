# なないろリンカネーション

English | [简体中文](nanairo.zh-CN.md)

Japanese build 2014, program `nanairo.exe` (the runtime knows the game by it), version 1.0.0.2, linked 2014-09-09. Its size and SHA-256 are not recorded. Engine profile: [engine-2017](../builds/README.md#engine-2017). Its own `Game` commands: [game-commands.md](../game-commands.md#なないろリンカネーション).

It plays from the title to the ending. What could not be compared with the original running is listed under "Not done yet".

## What works

"Compared" means checked against the original under Wine; "read" means taken from the executable or the scripts.

- Title menu and its extras page, with their unlocks (read).
- Message window: its buttons with greying and balloons, keys, held Ctrl, skip all, scene skip, dragging (buttons and keys compared; scene skip compared except its end at unread text).
- Message text, speaker name and face window (text place, line pitch and name place measured; line length read).
- Standing characters with their moves and glows (places and sizes of six first-route scenes compared to the pixel; the steady glow within three levels).
- Click-wait mark (place, pictures and steps compared).
- Event pictures, effects and movies (the timing of the main effects compared in scene replays).
- CG registry; CG, scene and music modes (read).
- Calendar (layout and dates compared; timing not compared).
- Staff roll and ending overlay (staff roll compared with a whole recording; overlay read).
- Saves, loads, quick saves and auto saves; the quit box (read).
- The game's own save and load screen (read).
- Window menu, window title and close button (read).
- The game's own system settings and sound settings screens (read).

A trace of the first route agrees with the original's engine calls up to past the first calendar; later scenes were compared through the extras' scene replay.

## Notes

### Message window

- Window colour 19, 70, 133 and transparency 50 are each out of 268 and scaled by 255 / 268. The title button's picture is one pixel right of its click area in `mes.area`.
- Nothing writes `/Config/Sound/OK`, so the OK sound is always `ses_001.wav`.
- Quick saves are a list of ten (slots 120 to 129), auto saves a list of twenty (slots 100 to 119); the new one goes to slot 120 or 100 and the oldest drops off.
- The save and load screen has 13 pages of 10: ten of saves (slots 0 to 99), two of auto saves (100 to 119) and one of quick saves (120 to 129). Saving offers the first ten; loading offers the pages that have a save, and the delete switch and delete all work on both. It comes up on the page of the save written last.
- Pointing at a used row shows that save's picture, the whole screen, behind the rows; so its saves keep the picture at 1280 by 720.
- The save question's box takes a note of up to 32 half-width characters, with a button that clears it; it starts as the note of the save it replaces. With the question switched off, the save has no note.
- A row's number, date, time, note and the calendar's day come from the original's slot table (54 bytes a slot, and the last slot used). The table is not kept: the same is read from the save files. So after the marked save is deleted and the game is started again, the newest one left is marked.
- Its tabs and buttons are the settings pages', without the reset button: title, close and quit stand one place further right. Its help lines and the names of auto and quick saves are read from the program.
- The original writes an auto save at once; here it is written at the next message and needs the player's auto save setting. The calendar saves at its end in the original, at its start here (same saved game).
- Scene skip ends at unread text, a selection or `Game.26` with a restart. The original sets bit 0x1000 of G55, saves to slot 131 and loads it, so `MAIN.MES` runs again from there. Ours rebuilds in place and does not set the bit.
- Original quirk: in a replay with H69 = 2, the cancel asks question 0 (load), and yes sets bit 8 of G55; no script sets H69 to 2.
- The original's Ctrl skip has no delay of its own and is off with bit 0x4000 of G55. The few steps in 5 s seen under Wine are slow emulation.
- A character takes `205 - (v²·0.0084895 + v)` ms, where `v` is the text speed out of 205 (a new install has 102, so about one a frame). The first shows at once.
- A selection can be saved at; the save holds the message before it, as elsewhere in this runtime.
- Balloon texts, menu labels, key table and window title are read from `nanairo.exe` in the game folder (none is kept in this repository). Without it there are no balloons or menu labels and the title is the game's name.

### Window menu, window title and close button

- Resources: menu 105, keys 108, string 101, window settings dialog 111 (page 114). The runtime draws the dialog as a panel over the game.
- Back to the title is greyed unless bit 0x4 of G55 is set, settings unless bit 0x8 is set. Requests wait until the scene allows them.
- The close button and Alt+F4 ask the quit box; Alt+Enter switches full screen. In a recording of the original, display mode 3 minimises the window.
- On Windows the menu is on the window, on macOS on the menu bar (settings goes under the game's title). On Linux there is none, as a native menu would need GTK; the keys still work.

### Figures, pictures and effects

- A frame of `Screen.0` or `Screen.1` is the least they take: `Screen.0(0, 0)` is one black frame. In a recording the black lasts about 0.5 s; what the original waits for there is not read, so no hold is added.
- Line wrap is by cell (31 full-width characters), with no line-start or line-end rules. The shipped scripts break lines themselves at 28 to 30 cells, so it never happens.
- `13.5`: while the full-screen sparkle sprite (`22.1`) is up, faces and figures change at once; otherwise a new face on a standing figure blends in over 12 frames. A face picture's rows replace the body's rows across the full width, so 伊予's faces (tiy21 to tiy23) lose a strand of hair; the original does too (compared).
- `13.15` gives the green glow to `tao` pictures (葵), petals to `tai` pictures, nothing to others, though the screen still darkens. The exe's up roll and 48-frame wipe restart of the green glow do not show in a recording, so they are not drawn.
- CG registry: a combination must match one of the table's 644 rows (picture and first six layers). Its flag is stored in the row (3200 + row only up to row 492). The match also sets byte 3001, and any named picture sets 3002. Scene replays register nothing (extras flag H69).
- The original steps effects 16 ms or more apart and draws each step, so steps run 22 to 30 ms under Wine; recorded frame counts only compare as ratios within one clip.
- Movies play in a layer under the standing figures. The descriptor script decides looping: scene movies (`HG070502`, `HG030603`) play once and hold the last frame. With movies off or a missing file, the picture of the same name stands in if there is one.
- The animator (`1006`) adds to or first runs out its key lists depending on the sub. Ours copies this, including the quirk that jumps in added keys land in the old keys, so an old looping list goes on for ever and the new keys are not reached.
- `1006` sub 5 copies sprite 2 but never shows the copy, so its fade is never seen; ours does the same.
- First-route calls (by message count): `1005.0` in `nanairo_03.mes` at 2381; `1006` sub 20 in `nanairo_08.mes` just before 629 (scene 17); `13.15` in `nanairo_14.mes` at 9040.

### Staff roll and extras

- The staff roll (`31.WAV`, 130.33 s) can be cut only while bit 11 of global 55 is set; an ending sets it only if seen before (bytes 3841 to 3845). When it ends, the closing picture and the last page or logo stay as the screen until a script copies over it.
- After the roll, `CGMODE.MES` (items 81 to 85) waits for input, and a click goes on to the next ending's roll, so the credits seem to start again. The endings themselves do not wait.
- CG viewer variables (G bank): result 18, variant 17, resume flag 16, screen number 19 (0 CG, 1 scene, 2 music). Scene mode keeps its page in 17.
- Music mode: each hand-over to another screen leaves an extra -1 on the script's stack, as here. A track loops only if its file has a `smpl` loop chunk (`25.wav`, the mode's BGM, does). The mode starts `25.wav` whenever music is on and nothing plays.
- Volume in the original is in dB: -5000 + 5000 × (volume / 267) × (master / 267), in 1/100 dB; off is -10000. Voices add the speaker's volume (0 to 153) inside the product; `HEffect` is (volume - 267) × 35 with no master. A new install has music 200, effects 267.
- A voice file's fourth letter is its speaker: `a e d f g b c h k m`, in the order of the settings; a new install has them at 153, 147, 153, 145, 153, 145, 149, 153, 153, 153. An `x` there is a line spoken together: the speakers' letters follow from the tenth character, those switched off are dropped from the name, and the volume is full.
- Where the original fades the BGM to near silence and leaves it playing on entering music mode, ours stops it.

### Traps for comparisons

- Under Wine the game's video renderer refuses every layer-movie sample, so layer movies cannot be recorded; the full-screen player can.

### What a load brings back

The original's save holds only the script variables and the save store. Scripts record the scene with `Save.4(base, count, kind, slot)` (from `H`), delete with `Save.5` and `Save.6`, and library function 30 reads records back with `Save.2` (the key is kind over slot, 16 bits each). It first calls `1006.100`, `1005.2`, `1002.2`, the library clean up and `13.14`, then rebuilds in this order:

| Kind (slot) | Record (`H`) | Command the routine gives |
| --- | --- | --- |
| 5 (0, 1) | the cover is up (black, white) | cover colour for the fade |
| 0 | `H0` background | `Sprite.1(H0, 2)`, `14.10(H0)` |
| 6, 7 (0 to 4, 0 to 2) | `H0` picture | `14.1(slot, H0)`, `14.12(slot, H0)` |
| 1, 8, 11 (figures 0 to 2) | name, size, face | `13.0`, `13.5`, `13.6` |
| 10 | pair | `14.8(H0, H1)`, else `14.6`; then `13.2` |
| 16 (0 to 2) | `H0` slot, `H1` kind of glow | `13.13(H1, 0, 0, H0)` |
| 18 | `H0`, `H1` the two slots | `13.15(0, 0, H1, H0)` |
| 15 | `H0` sub plus 10 (`0, 1, 2, 3, 4, 7, 8, 9, 20` become `10, 11, 12, 13, 14, 17, 18, 19, 30`); `H1` picture for 14 | `1006.H0`; for 14 first `Sprite.1(H1, 2)` |
| 20 | `H0` sub, `H1` movie | `14.4`, `1002.H0(H1, 0)` |
| 19 | `H0` picture | `1003.0(H0, 0)` |
| 21 | `H0` sub (1) | `1001.H0` |
| 17 | `H0` | `1005.3` |
| 14 | `H0` movie, `H1` 0, `H2` picture | movies on: `Movie.1(H1, H0)`; off: `Sprite.1(H2, 2)`, `14.10(H2)`, `14.6` |
| 12, 13 | `H0`, `H1` | `12.4(H0, H1)` or `12.7`, then `12.5` |
| 2, 3 | `H0` | background music (library function 16), `Effect.1(H0, 2)` |

- Effects start again from their beginning (a recording shows the glow fading in again).
- Ours restores the interpreter state and does not run the routine; it keeps the records and rebuilds the effects from them (`games/nanairo/records.rs`). The sparkle, staff roll and calendar are not rebuilt, and `H` is not overwritten.
- With no cover record the screen fades out and in over 16 frames each; a cover record leaves the cover up for the script to take down. The recording takes about 2.2 s; the rest of that time is not read.
- Music restarts from the beginning.
- `Save.10`, at the head of every script, walks the call stack records written by `Save.8`; no script calls `Save.8` or `Save.9`, so it is not needed.

## Not done yet

- No route has been traced against the original from start to end.
- The window menu has not been tried on Windows or macOS.
- Save and load screen: not compared with the original running. It slides in and out as the settings pages do; its own timing is not read.
- Settings and sound screens: not compared with the original running. Their help lines and the text sample are read from the program, so they are in whatever language that file is in.
- A figure growing with `13.9` is also crossfaded with its old size by the commit; the original only resizes it.
- The meaning of the BGM fade that the scenes' skip setting starts is not known.
- Scene skip ending at unread text was not recorded.
- Scene mode: which of the original's script variables match 16 to 19 on a tab press is a reading, not confirmed.
- Frame of the three modes: which layer is tabs, buttons, banner or bar was not traced.
- Movies: the gap when a layer movie starts again is not known, and layer movies' looks are not compared. A late frame is left to the DirectShow renderer in the original. The red of `1001.0` is assumed to be 0xRRGGBB.
- The direction of the `23.0` scroll is assumed.
- Read but not compared: the planes of figures against the `1005` cross, the animator's sizes and pans, the staff roll's layer order, `1004` (no script calls it).

## Where things are in the executable

Addresses in `nanairo.exe` as linked (image base 0x400000). The code itself does not name them.

| What | Address |
| --- | --- |
| `Game` dispatcher; `CFuncExec` vtable | 0x46e9a0; 0x5090a0 |
| Game object (singleton) | 0x494510 |
| `Wait.0` (class 28): dispatcher; wait loop | 0x4918a0; 0x473e60 |
| Game class registration order | 0x47e480 |
| Standing characters: handler, place and zoom | 0x46ee10, 0x443ec0 |
| Standing characters: side (`13.6`), slide (`13.8`), bow (`13.10`, `13.11`), hop (`13.12`) | 0x444290, 0x444910 and 0x442180, 0x444970, 0x4449e0 |
| Standing characters: per-frame update, bow, hop and fade steps | 0x444f40, 0x4451d0, 0x445300, 0x445080 |
| Standing characters: commit loop; offset tables of bow and hop | 0x444d60, 0x444eb0; 0x50d840, 0x50d830, 0x50d420, 0x50d580, 0x50d590, 0x50d3d0 |
| Standing characters: glow start (`13.13`), stop, remove (`13.14`), two figures (`13.15`) | 0x444550 and 0x4422e0, 0x442cb0, 0x444710, 0x4445d0 and 0x443010, 0x443190 |
| Standing characters: expression layer (`13.5`) | 0x444b90, 0x441ae0 |
| Standing characters: expression fade-in step (`13.5`) | 0x445080, 0x441ca0 |
| Standing characters: the face's rows copied over the body's (row range of the file's rectangle, width 1600; rectangle of a difference picture: the whole picture) | 0x441ca0, 0x4847d0, 0x49a270, 0x49b020, 0x49c5c0 |
| Glow pictures; movie name | 0x50673c, 0x506748; 0x506758 |
| Face window: handler, crop and draw | 0x46eca0, 0x4590b0 |
| Speaker name (`Game.15`) | 0x46f830 |
| CG registry: handler | 0x46f3a0 |
| CG table (644 rows of 36 bytes: flag, then up to eight picture names; ends with -1) | 0x533cf0 |
| CG registration: match and set the flags; start (`14.10`); layer (`14.1`) | 0x43d650; 0x43d840; 0x43d9f0 |
| Picture tables (five, three places): set; compose onto the screen | 0x45fc60, 0x45fce0; 0x45fe50 |
| `Game.3` quit: handler; yes or no box constructor; click; button draw | 0x494c50; 0x449650; 0x449a40; 0x449c90 |
| Box setting read (`/Config/Dialog/%02u/Enable`, default on); table of question to setting | 0x474c40 (path at 0x509490); 0x50d440, 0x50d3c0 |
| `Game.17` auto save: handler; setting read (`/Config/AutoSave/Enable`, path at 0x5094c0); slot writer (slots 100 to 119, calls the worker with slot 0x64) | 0x46f970; 0x4750d0; 0x463c20 (worker 0x4644b0, file copy 0x464ac0) |
| Other auto save points: calendar (vtable slot 0x14 of `CCalender`, called by the runner 0x486d40 after its loop; no setting test); selection start (`CNormalSelect` slot 0x18; skipped while H69 is not 0) | 0x43ac30; 0x45c5d0 |
| Script variables: G bank base `[engine+0x3c]`, H bank base `[engine+0x48]`, 0x20 bytes a value (payload at +4); H69 is the extras flag (value at +0x8a0 of the H bank, payload +0x8a4); the extras script: screen number G19, result G18, resume flag G16, variant G17 | engine +0x3c, +0x48; `OMAKE.MES` |
| CG mode layers: picker (plane 5 dim, plane 6 cells), page (planes 0, 1); layer create (slot 0xc8) | 0x43ea40; 0x43b6d0; 0x4877b0 |
| Full-screen sprite (vtable 0x50a7d0, made by 0x482a50), kept in the engine singleton 0x496000 at +0x2c; its visible flag at +8 (read by `13.5`; set to 1 by `22.1`, which also gives it 1.2 times and alpha 255 at (640, 360)) | 0x496000; 0x482a50; 0x46e380; 0x444b90 |
| Veil sprite writers: fade out (only if visible, then hides), fade in (only if hidden, fills a colour), both gated by the scene skip setting; deleted with the engine | 0x482ba0; 0x482da0; 0x4967d0 |
| `Game.22.0`: build two screen sized layers and the white fade in (colour 0xffffff, 0 frames, which takes one), then the fade out of 16 frames; the sprite is the one `22.1` and `22.2` use | 0x46dff0 (fade in call at 0x46e2d6, fade out at 0x46e33f) |
| Character kind: from the second and third letters of the body picture's name (`iy` 0, `ai` 1, `ki` 2, `fu` 3, `ko` 4, `ao` 5, `az` 6, `yu` 7), stored in the figure at +0x64 | 0x443ec0 (store at 0x44425d) |
| Glow of two figures, per figure: green glow for character kind 5 (centre slot 80 right at size 1.0 and 80 left otherwise, right slot 376, left slot not moved), petals for kind 1, nothing else; the 24 step wait only in the green glow's branch | 0x443190 |
| Event animator subs, each key list: 2; 3; 13; 7, 12 and 17 with the bob helper; 8 and 18; 14; 19 | 0x44c1f0; 0x44cfd0; 0x44d710; 0x44c930, 0x44ca50; 0x44e560; 0x44de30; 0x44eaa0 |
| Event animator subs that first run the key lists to the first marker and clear them (1, 11, 2, 3, 8, 18, 20, 30); the stop | 0x49dd50; 0x49dc10 |
| Event animator subs that add to the key list (0, 10, 7, 12, 13, 17: the list is a vector of 0xac byte keys, added to with the vector's push, then the timeline is started with the cursor at the first key); the start; the key step (jump key: target in the key's last field; list erased once the cursor is past the end) | 0x49fe40; 0x49da10; 0x49fad0 |
| Key marker (flag 0x20000000: zero time, skipped in the same step; the list cut at the first marker when the wait is on) | 0x49fad0; 0x4833c0 |
| `Save.10`: walk of the 0xffff records, continue at the root script's label | 0x48e015; 0x497b40; 0x491e00 |
| `1005.3` after a load | 0x472359 |
| Staff roll layer planes: canvas plane 2 (p1, p2, p3, logo), strip and closing picture plane 0 | 0x46a4a0 |
| Standing figure planes: bodies 5 to 7 by slot, expression 4 | 0x443ec0; 0x441b70 |
| Movie sample callback (draws each delivered frame at once) and frame draw | 0x42c6e0; 0x42c8a0 |
| `Game.1005` keys: layer 6 shown with a fade (64 frames for 0, 80 for 1), the effect picture with a fade and the wrapped scroll through layer 5 (64 frames for 0, 96 for 1, one row a frame), the endless scroll as a 24 frame key and a jump back to it; at the end layer 6 is copied into layer 0 and hidden | 0x471f26; 0x4721fa |
| Event animator key kinds used by subs 20 and 30 and 0 to 3 of `1005`: wrapped scroll (flag 0x1000000, 1 row a frame), cross fade to layer (flag 0x800000), finish to the end values; sub 30 reloads A with the beam figure, sub 20 blocks 128 frames | 0x49f720; 0x49ead0; 0x49dc10 |
| Sound thread stream fill: when the loop start is not -1 it reads back to the loop start at the loop end, with no flag from the caller; loop set up from the `smpl` record | 0x433550; 0x432bd0 |
| Move sequencer: tick k of n, whole-number mix | 0x49f8a0; 0x49f950 |
| Wave reader (reads the `smpl` loop chunk); wave class vtable | 0x42f230; 0x502d40 |
| Quick save list writer (slots 120 to 129); save and load dialog pages (13 pages of 10, 54 byte slot table) | 0x463b00 region (worker call with 0x78); 0x4607c0 |
| Save and load screen: page draw, row draw, help line; press; arrows; delete all; picture of a pointed-at row | 0x461410, 0x461840, 0x4625e0; 0x465530, 0x4610a0; 0x460df0 to 0x460fd0; 0x4636b0; 0x463450 |
| Mode loop: key map (Enter 0x1c and 0x9c; Escape, keypad 0 and Delete; arrows 0xc8, 0xd0, 0xcb, 0xcd; the rest do nothing) and BGM check at the top of a pass | 0x486e10 |
| Mode vtables: CG; scene; picker (`CCGView`); music; arrow slots 0x50, 0x54, 0x58, 0x5c, click 0x74, cancel 0x7c | 0x506428; 0x5070d4; 0x506660; 0x507960 |
| Arrow handlers' pointer move to the middle of an area (finds the button by id in the 0x14 byte list; does nothing if there is none, as for the picker's outside id 0x200); picker button list built (cells, 0x100, 0x101) | 0x473da0, 0x473d10; 0x43f770 to 0x43fb70 |
| Music mode start (fade 32 steps to -50 dB, or stop with the music off); mode BGM name (`25.wav`) | 0x45a840; 0x5077b8 |
| Music channel: stop, fade; fade worker and step | `CFuncMusic` vtable 0x507a5c (slots 0x5c, 0x64: 0x48cb50, 0x48cb80); 0x433e10, 0x4339e0 |
| `Game.40` trial notice: handler; object run | 0x472890; 0x46dc60 |
| `Game.22`: handler (sub 0 runs the flash worker, then the CG registry); workers of subs 1 and 2 | 0x46fa10 (flash call at 0x46fa81, registry at 0x46fa89); 0x46e380, 0x46e4f0 |
| `Game.23` scroll: handler; reads two pairs of numbers and moves from the first to the second, a frame a step | 0x4734d0 |
| `/Config/SceneSkip` read; `/Config/DisplayEffect/Speed` read | 0x474ac0; 0x509390 |
| Movie player: open, stop | 0x42a1e0, 0x42b430 |
| Movie layer: rectangle 0, 0, 1280, 720, drawing mode (`engine+0x70`) and key colour (`engine+0x74`); 1002.0, 1002.3, 1001.0 | 0x4708e0, 0x471060, 0x470511 |
| Movie frame copy: mode 0 opaque, mode 1 green as opacity, mode 2 mean as opacity with key colour | 0x42cce0, 0x42cd70, 0x42ce00 |
| Glow petals with movies on: white fill, movie opacity; movie play config | 0x442b9b, 0x509368 |
| Event animator (`Game.1006`): dispatcher on the animator object; move loop helper | 0x44a190; 0x44ca50 |
| `Game.18` handler; title object vtable; its slot 0xb4 reads byte N | 0x46faa0; 0x508e30; 0x487560 |
| Title: buttons drawn, layers placed | 0x46d050, 0x46c940 |
| `Game.19` fill | 0x473430 |
| `Game.26` chapter end: its call of the scene skip restart | 0x46eb0c; 0x454980 |
| Message window: layer creation (window, wait mark, face layer) | 0x455f60 |
| `MesWnd` handler (sub 2 picks the close at slot 3 when its value is not 1); window close: fade over 12 frames, then hide (runs only while the window is up, flag at +0xc8) | 0x42cf40 (table 0x42cfc8), 0x42cfe0; 0x456840 |
| `Screen` handler (jump table 0x48e8a4); `Screen.0` and `Screen.1` (scene skip tested, frames at least 1); cover fade in and out | 0x48e820; 0x48e8c0, 0x48e950; 0x482da0, 0x482ba0 |
| Wait mark: step function (frame, phase, row; timer 100 / 400 ms) | 0x458750 |
| Movie player: end-of-stream handler; descriptor script step (types 0 to 5, jump table) and restart; seek (333333 per frame unit); descriptor open; graph build; stream open; renderer, sample and frame draw | 0x42bb00; 0x42bbb0 (table 0x42bd84), 0x42bda0; 0x42be50; 0x42bf10; 0x42b660; 0x42c010; 0x42c4e0, 0x42c6e0, 0x42c8a0 |
| Descriptor script: table of offsets at file offset 0x212 (ten), entries of 0x114 bytes | 0x42bf10 |
| Save slot writer and worker; library function 30 (scene start and load restore) | 0x463c20, 0x4644b0; LIBLARY 0x2edb to 0x3bab |
| `Save` class: dispatcher (vtable 0x50ae9c); sub 2 read into `H`; sub 4 write from `H`; sub 5 delete; sub 6 delete a kind; sub 10 | 0x48dee0; 0x48e1c0; 0x48e500; 0x48e690; 0x485000; 0x497b40 |
| Glow start (second value selects the fade-in keys; kind picks the picture) | 0x4422e0 |
| Message window: layer creation (band layers +0x10c and +0x110, wait mark +0x114, face window +0x118); fade out keys 12 frames flag 8 | 0x455f60; 0x456840 |
| `Game.1004` handler; `1007` (clears object map); `1008`, `1009` (thumbnail files `thm%03u`) | 0x471b20; 0x497fc0; 0x4727c0, 0x472600 |
| Message window: colour and transparency (K at 0x50d328) | 0x456160 |
| Message window: start-of-message text box reset (box 256, 90 to 1124, 186; cursor 256, 90), called through slot 0xe8 | 0x456370, 0x457b34 |
| Text draw: sets the box and pen from the script variables; pen loop (advance per byte, wrap at the right edge, stop near the bottom) | 0x47f6d0, 0x490950 |
| Text fonts: `Font.0` handler; font set made (heights size and size - 2, weights 400 and 700); glyph draw with edge | 0x48b710, 0x483db0, 0x484070, 0x483e80 |
| Window buttons: layout; button layer placed at (828, Pos + 23) | 0x451af0; 0x4529b0 |
| Window buttons: press handler (selection calls it at 0x45cbab); click and Enter path; cancel (right click, Escape, keypad 0, Delete); Backspace; Ctrl | 0x452de0; 0x457830 (Enter slot 0x457810); 0x457b70; 0x457f30; 0x457ee0 |
| Window keys: dispatcher; arrow pointer move | 0x486e10; 0x473da0 |
| Window buttons: state row set (0 normal, 2 pressed, 3 disabled); tooltip | 0x439850; 0x453cd0 |
| Window OK sound (vtable +0x80, channel 3); `/Config/Sound/OK` read | 0x4878a0; 0x4742e0 |
| Skip all text flag (input flag +8, read with 0x104); right-click skip byte; message read test | 0x476dc0; 0x547b24; 0x4295d0 |
| Keep skip (`/Config/SkipContinue/Enable`) and keep auto (`/Config/AutoContinue/Enable`), both default 1; selection start clearing them | 0x475630, 0x475290; 0x45c3d0 |
| Scene skip: start (`SkipBG.akb` layer, `/Config/SceneSkip` 1, G55 bits cleared); end at unread text; end at a selection; `Game.27` end | 0x454770; 0x456df9; 0x45c5d0; 0x472970 |
| Scene skip restart (called at unread text, a selection and `Game.26`): G55 bit 0x1000 set, slot 131 written (selections, save, flags) and read back, restart thrown | 0x454980 |
| Yes or no box of the window (title, scene list, cancel in a replay): handler; table of question, script and name (12-byte rows, 3 rows; row 2 empty); question to dialog setting table | 0x495010; 0x50b354; 0x50d440 and 0x50d3c0 |
| Quick save (H57 set, list moved down from slot 129, written to 120); quick load (slot 0x79, OneMes 0); save table reset (H53, H57 cleared); H53 set by the slot writers | 0x463a70; 0x465000; 0x4637c9; 0x463c6d, 0x46464a |
| Balloon (nine-slice) | 0x454050 |
| `Game.34` staff roll: handler; set up; worker thread (timeline from the clock) | 0x46fbc0; 0x46a4a0; 0x46a960 |
| `Game.34` staff roll: screen object vtable; start (music, worker); end, run by the mode runner after its loop (closing picture copied into layer 0, the canvas laid over it); cancel test (only with bit 11 of global 55: result 1, loop ends); worker's end at 130.33 s (loop ends) | 0x508a30; 0x46a7d0; 0x46a650; 0x46a910; 0x46abcf |
| Mode loop input slots: primary click and Enter to the buttons (slot 0x74, 0x4870f0; the roll has none), Escape, keypad 0, Delete and the secondary click to the cancel test (slot 0x7c) | 0x486e10; 0x429090; 0x4290a0 |
| Calendar (`Game.39`): handler; constructor; init; screen loop; clean up | 0x4729e0; 0x4398b0; 0x439c20; 0x486d40; 0x439a50 |
| Calendar: cut-out of the date cells; key builder; start; stop for skip; per-frame state function (jump table 0x43b36c) | 0x43a1d0; 0x43a620; 0x43ace0; 0x43ac30; 0x43ae10 |
| Calendar: date table (12-byte rows: month, day, weekday); picture name `InterludeBG.akb` | 0x52db40; 0x503148 |
| Ending overlay (`Game.50`) | 0x4731d0 |
| Mode loop of the three modes (`Game.30` to `32`) | 0x472ad0 |
| Music mode (`Game.32`): start, per frame, press, volume, stop, draw | 0x45a020, 0x45a310, 0x45a910, 0x45aab0, 0x45ad70, 0x45b1e0, 0x45b400, 0x45b750, 0x45b860, 0x45bac0, 0x45bc70 |
| Frame of the three modes (tabs, buttons, banner, bar): layers, slide in and out | 0x45f120 to 0x45fa10 |
| Music mode: flag table (3050 to 3084 by row); wav table | 0x5078d0; 0x5077b8 |
| CG and scene modes: completion counter | 0x43cde0 |
| Settings defaults read at start (music volume 200, effect 267, master 267 of 267); the music screen's knob range 0 to 267 | 0x475a70; 0x45b860 |
| Frame of the three modes: slide in (12 steps, fading in) and slide out (12 steps, fading out) timelines | 0x45f400; 0x45f780 |
| Page fades of the three modes (16 steps in, 16 out, in the slide's timeline): music, CG, scene | 0x45a571, 0x45a711; 0x43d127, 0x43d2e7; 0x4506ac, 0x450824 |
| Mode loop: the -1 added after the music screen | 0x472eb7 |
| Volumes in 1/100 dB: music, effect, `HEffect`, voice | 0x474340, 0x4743e0, 0x474480, 0x474500 |
| Voice file to speaker; chorus name; speaker volumes' defaults | 0x474f80; 0x474d50, 0x474e30; 0x475810 |
| Settings screen (`CConfig`) and sound screen (`CSoundConfig`) vtables; sound screen's constructor and press handler | 0x506e0c, 0x5088f4; 0x467100, 0x467810 |
| Settings screens: common buttons, which tabs are enabled; press, sliders and sample (`CConfig`, `CSoundConfig`); defaults | 0x46c550, 0x46c590, 0x46bf30; 0x445dd0, 0x447c10, 0x4477e0, 0x467810, 0x468ba0, 0x469040, 0x468920; 0x475920, 0x475a70 |
| CG registry: fade in of the composed picture (`14.5` 16 frames, `14.7` given) | 0x46f3a0, 0x45fd60, 0x460120 |
| Held Ctrl: message window loop (input 0x103 from VK 0xa2 and 0xa3), its handler; text drawn at once; voice not started | 0x429290, 0x457ee0; 0x490950; 0x453b02, 0x4575c6 |
| Timeline: start, key start (first step on the start frame), per-frame step; the task tick that runs it | 0x49da10, 0x49fad0, 0x49df60; 0x4767e0 |
| Frame of the three modes: the four layers are made once (planes 5, 3, 5, 3 in the order made) | 0x45f170 to 0x45f24a |
| Scene mode (`Game.31`): constructor, init, click, right click, hover, page draw, filmstrip hover | 0x44f1d0, 0x44f370, 0x44f5d0, 0x44f760, 0x44fd30, 0x44fec0, 0x450490, 0x450940 |
| Scene mode: flag table (3100 + scene); frame count table | 0x53f7e0; 0x5026d8 |
| CG mode (`Game.30`): constructor, init, press, right click, hover, page draw, picker draw | 0x43b5e0, 0x43b6d0, 0x43ba70, 0x43bf00, 0x43c250, 0x43c470 |
| CG mode: viewer (constructor, step, close, draw) | 0x43e8d0, 0x43ebc0, 0x43ede0, 0x43f570 |
| CG mode: page table; row table | 0x52dcc0; 0x52e230 |
| CG mode: thumbnail sheet parts (`IOmakeParts`) | 0x45f170 to 0x45f780 |
| `Game.1001` to `1006` handlers (the last is a thin wrapper that calls the animator's dispatcher) | 0x46fd50, 0x470750, 0x471370, 0x471b20, 0x471e80, 0x472570 |
| Animation sequencer: tick, step, key finish, key start, wait or register (first argument 1 blocks) | 0x49f8a0, 0x49f950, 0x49fa70, 0x49fad0, 0x49da10 |
| Animation key flags: 0x1 wait, 0x2 show, 0x4 position, 0x8 alpha, 0x100 rule wipe, 0x100000 turn, 0x200000 scale, 0x1000000 wrapped scroll, 0x10000000 jump; keys are 0xac bytes (flags at +0, frames at +4); tick `k` of `n` shows `k/n`, linear with truncation towards zero | 0x49fb2e to 0x49fc4c |
| Key handlers of the animated layer (slot 0x8c scroll start, 0x90 rule wipe start); scroll step (copy rows up or down by the step through the scratch layer, wrapping) | 0x49e960, 0x49e890; 0x49f450 |
| Figure motions: update with the 16 ms gate (a step when the last is over 15 ms old); slide builder (`13.8`) | 0x444eb0; 0x444f40 |
| Glow: builder (24 step fades, darkening and release, rule picture for kind 0); fade objects | 0x4422e0; 0x442cb0 |
| `Game.1001` subs: 0 ghost zoom (alpha 0x80, 1.2 to 1.0 about 640, 360, 16 frame key after one waiting 2; held 4 steps, ends at 1.0125), 1 effect in (24 frames), 2 effect out (24 frames), 3 clean up | 0x46fd50 (branches at 0x4701a3, 0x470546, 0x4706b9) |
| `Game.1005` subs: 0 picture and layer 6 in over 64 frames (then layer 6 baked into layer 0 and hidden; picture scrolls on), 1 cross (picture 255 to 0 over 96, layer 6 0 to 255 over 80), 2 take away, 3 recreate with an endless scroll | 0x471e80 |
| Event animator subs 0 and 10; 1 and 11 (the same function; size 0.25 and turning point 640, 360 set through the picture's vtable slots 0xf0 and 0xf4; pans of 100 sideways and 20 vertical); sub to function table | 0x44a6b0, 0x44ae50; 0x44b4d0; 0x44a370, 0x44a3b8 |
| Key end routine (sets only the wait, place, showing and opacity; scale and turn stay at the last step); its vtable slot | 0x49fa70; 0x49ea20 |
| Timer list that steps the sequencers (app object +0xc8): object, update, thread procedure (sleeps 0 or 1 ms) | 0x5580e0, 0x4767e0, 0x4a8690 |
| Sequencer: constructor (interval 15: a step once the last ended more than 15 ms ago), step (steps shown layers that have keys; none left ends a blocking run), draw and present at the end of each step | 0x49d760, 0x49df60, 0x49ae30 |
| Present interval: immediate unless `/Direct3D/VSyncWait` is 1 | 0x479835 |
| Animated layer: set plane; made hidden | 0x49f690; 0x49f580 |
| Event animator subs 5 (fade, never shown) and 6 (rule 18 wipe): copy of sprite 2 in plane 10 over 16 frames, then into the screen and everything deleted | 0x44df50, 0x44e250 |
| Scene movie end of stream (message 0x8001): empty script, only the playing mark cleared; `1002.1` fade out, stop and delete | 0x42bb00, 0x42c0f0; 0x470ca9 |
| Movie frame copy into the layer at the frame's size (rows bottom up); first mode, green into opacity | 0x42c8a0; 0x42cd70 |
| Window menu: loaded (`LoadMenuA`); key table loaded (`LoadAcceleratorsA`) | 0x499378, 0x4ad879; 0x49998c |
| Window menu: command handler; greying and checking of quit, back to the title, the three display modes, window settings, skip, auto, fixed window and settings | 0x498d30; 0x4989d0, 0x498af0, 0x498b30, 0x498b70, 0x498bb0, 0x498c10, 0x498c50, 0x498c90, 0x498cd0 |
| Display modes 3, 2 and 1; window settings | 0x4997a0, 0x4997e0, 0x499810; 0x499730 |
| Balloons: show or hide by button; build; place and draw; button state (shows the balloon); `/Config/MesHelp/Enable` | 0x453cd0, 0x454050, 0x453f60, 0x453510, 0x475470 |
| Balloon frame picture | 0x4513c8 |
| Moving the message window: the drag; the window's layers moved with it | 0x457309 to 0x457477; 0x453c70 |
| Typing interval | 0x456da0, 0x445bf0 |
| Figure growth (`13.9`) | 0x444a70, 0x445430 |
| Settings screens: text sample, help lines (drawn at y 0x2b0 on the scratch layer, shown at y 0x54) | 0x448dc0; 0x449150, 0x469ec0 |
| Settings screens: slide out, tabs and buttons in, effect speed | 0x447060, 0x4473c0, 0x46c150, 0x49fcc0 |
| Settings screens: arrow keys (up, down, left, right) | 0x446380, 0x4465a0, 0x4467a0, 0x4469e0; 0x467b70, 0x467db0, 0x467f50, 0x4680e0 |
