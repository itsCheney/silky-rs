# 背徳と欲望の間で ～罪悪に濡れるオンナ～

English | [简体中文](haitoku.zh-CN.md)

Silky's SAKURA, 2020, Japanese. The runtime knows the game by `haitoku.exe` in its folder: 2,155,008 bytes, version 1.0.0.0, linked 2020-01-30 08:46:58 UTC with Visual Studio 2013, SHA-256 `cf99b72a0cf35eaabc9eddb1b7f2a21d75af21320722bca7dda14ca02318f986`. Engine profile: [engine-2017](../builds/README.md#engine-2017).

## What works

The story is traced against the original for the first seven chapters past the first choice.

What a bullet does not call compared has not been compared with the original.

- All 299 scripts and 1,192 AKB images decode (`silky-tool check` passes cleanly).
- Title menu (`Game.18`, `Title_p.akb` and `title.area`) and extras sub-menu (`Title_select_BG.akb`, `Title_select_p.akb`, `title2.area`), compared pixel by pixel with a Wine screenshot.
- Story text, backgrounds, standing characters (`Game.13`), portraits (`Game.12`, `MesFace` per-character crop at `(0, 440)` 0.5× scale), speaker names (`Game.15`), voice and music.
- Message window (`message_p.akb`, `mes.area`), speaker name, text placement, vertical window dragging when `/Config/MesWnd/IsMove` is enabled, interactive fourteen-button bar with hover/pressed/active states and tooltips, recording indicator, and fresh-install defaults, compared with Wine screenshots.
- Dedicated System and Sound settings (`CONFIG1.AREA`/`CONFIG2.AREA`, `System_BG.akb`/`System_p.akb`, `Sound_BG.akb`/`Sound_p.akb`, including 4 character voice sliders and percentage readouts), Save/Load (`SAVE_LOAD_00.AREA`, `Save_BG/p`, `Load_BG/p`, 13 pages × 10 slots), the history screen (`BACKLOG.AREA`, `LOG_BG/p`, 4 rows over the game picture) and its one-line window (`BACKLOGWND.AREA`, `MESSLOG_P`), confirmation boxes (`DIALOG.AREA`) and the save and load boxes with a slot comment (`SAVENOTE.AREA`, `LOADNOTE.AREA`), plus auto save (`Game.17`) and `Save` script records.
- Extras (`Game.30` to `33`): CG mode (87 groups, 669 pictures with automatic CG unlock in `Game.14`), scene mode (73 scenes), music mode (9 tracks with volume slider), and saved-scene collection (`CRecSceneMode`, 80 slots recorded via the bar button and `Game.24`), with full `*_p.akb` tab/page/lock chrome, tab switching, and full-screen CG viewing.
- Ending staff roll (`Game.34`, `staff_p.akb`, 85 s scroll over cross-fading stage background slideshow, skip with Escape or right click).
- Stage effects read from the executable: flash, double-vision sway, zoom reveals and screen shake (`Game.22`), letter overlays (`Game.50`), `.brt` breath animations (`Game.810`), layer-5 moves (`Game.812`), mosaic transitions (`Game.2011`, `2012`) and CG zoom (`Game.2013`).

## Notes

- Saves: ten quick and twenty auto saves, both newest first; thumbnails are 240 x 135.
- Screen size is 1280 × 720. Fresh-install defaults: window colour/alpha `86 / 239`, text speed `158 / 226`, auto speed `190 / 226`, music `287 / 435`, effects `395 / 435`, voice `100 %`, movable window.
- A right click (message or selection) does the chosen one of seven: hide the window, settings, load, record a scene, auto, skip, save. While skipping it only stops the skip; load without a save and save where saving is closed open the settings.
- The history comes back in the form it was left in, screen or window. A row of the screen plays its voice; the button beside it opens the window at that line.
- Voice sliders follow the fourth character of `hi_*.ogg`: `a` 神谷愛美, `b` 桐生心, `c` 加納涼子, others その他.
- Global byte flags kept across saves (`3000..3400`): extras tab unlocks `3002` (CG), `3003` (scene), `3004` (music); saved-scene count `3006` and page `3007`; music tracks `3050..=3058`; scenes `3101..=3173`; CG seen bitset `3300+` (`Game.42`) and `3200+` (`Game.29`).
- A right click or Escape in a replayed scene asks to leave it: from the scene mode (`h[69]` = 1) to the scene list, from the scene collection (`h[69]` = 2, or `h[72]` while a recorded scene plays) to the collection. Read from the program, not tried with the game's files.

## Not done yet

- The scripts never call `Game.23`, `28`, `29`, `40`, `50`, `812`, `1010`, `2011` or `2012`. `23`, `28`, `40` and `1010` are not carried out and would be reported; the others have not been seen in play.
- The settings screen keeps the auto mode box and the "back to the recorded scene list" confirmation, but nothing acts on them.
- The history window has no hover help and does not recolour a line while its voice plays.
- The dialogs, save boxes and history screens have not been compared with Wine screenshots, nor have all late-game stage effects.

## Where things are in the executable

Addresses in `haitoku.exe` (image base `0x400000`). The code does not name them.

| What | Address |
| --- | --- |
| Native dispatch, call breakpoint, script loop return filter, result breakpoint, message breakpoint | `0x47cbb0`, `0x47cc1c`, `0x495b8a`, `0x49110b`, `0x47daa0` |
| `Game` command dispatch (`CFuncExec`) | `0x46ccc0` |
| `Game.12` portrait (`MesFace`), `Game.13` characters, `Game.14` pictures, `Game.15` speaker | `0x46d0b0`, `0x46d220`, `0x46d710`, `0x46dc00` |
| `Game.18` title menu (`CTitle` init, draw, button blit) | `0x46df40`, `0x46a2a0`, `0x46b080`, `0x46ac80` |
| `Game.22` flash/sway/reveal/shake (`CShake`) | `0x46ddf0`, `0x46bca0`, `0x46c0b0`, `0x46c540`, `0x46c830`, `0x464f20` |
| `Game.23` pan, `Game.24` RecScene end, `Game.29`/`42` CG bits | `0x46f860`, `0x470480`, `0x46e060`, `0x4703f0` |
| `Game.30` to `33` extras loop (`CCGMode`, `CHScMode`, `CMusicMode`, `CRecSceneMode`) | `0x46e870`, `0x43bf80`, `0x449050`, `0x454e50`, `0x45aeb0` |
| `CConfig`, `CSoundConfig`, `CSaveDialog`/`CLoadDialog`, `CBacklogScreen` | `0x443e50`, `0x465350`, `0x4600e0`, `0x4377c0` |
| Right click at a message, at a selection, on the title | `0x452650`, `0x4578b0`, `0x46a9a0` |
| Confirmation box (`CDialog`), its question-to-setting table | `0x447cd0`, `0x503530` |
| Save box, load box | `0x4625c0`, `0x463a60` |
| Quick save writer (slots 120 to 129), auto save writer (slots 100 to 119) | `0x460870`, `0x460a20` |
| History window (`CBacklogWnd`) build, press | `0x439a70`, `0x438770` |
| CG group table (87 entries) and master CG table (669 entries) | `0x532b50`, `0x5330d0` |
| Scene unlock flag table (73 entries) and music track list (9 entries) | `0x5556b0`, `0x508924` |
| `Game.34` staff roll (`CStaff`), `Game.50` letter overlay (`CLetter`) | `0x46e140`, `0x468a80`, `0x46f4a0`, `0x44a900` |
| `Game.810` `.brt` breath animations, `Game.812` layer-5 move | `0x46fc20`, `0x470110` |
| `Game.2011`/`2012` mosaic transitions, `Game.2013` CG zoom | `0x470740`, `0x4704f0`, `0x4711e0` |
| Voice group classifier and default settings | `0x472ff0`, `0x473950`, `0x473be0` |
| Question that leaves a replayed scene | `0x493a50` |
