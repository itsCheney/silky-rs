# 先輩が私の妄想にドージンする

English | [简体中文](doujin.zh-CN.md)

Japanese release. Program `doujin.exe` 1.0.1.0, linked 2024-08-30 07:40:15 UTC with Visual Studio 2019 (linker 14.29); size and SHA-256 are not recorded. The runtime knows the game by that file name (`Title::Doujin`). The program sits inside a disc-check wrapper; addresses here are those of the inner program as linked. Engine profile: [engine-2024-08](../builds/README.md#engine-2024-08). Game commands: [game-commands.md](../game-commands.md#先輩が私の妄想にドージンする).

All scripts decode. Headless, `silky-run snap --path 0` plays from the start to an ending, about 6160 message lines through ten chapter scripts.

## What works

"Compared" means checked against the original; the rest was read from the program.

- The story to its ending, with selections. Engine calls compared.
- Title menu, speaker name, message window with its button bar, both portrait windows. Compared, except the first portrait window.
- Breath animation, voice-linked pictures, zoom and white flash, rule wipe, auto save point.
- Doujinshi screen: vertical text in bubbles, page buttons, hot spots, auto and skip. Not compared.
- CG, scene and music modes. Not compared.
- Most movies, when built with the `ffmpeg` feature. Not compared.

## Notes

- Trace comparison ([trace.md](../trace.md), probe spec in [engine-2024-08](../builds/README.md#engine-2024-08)): first option at every selection from start to ending, about 50,600 engine calls agree; a second order of choices agrees too. There is one ending; selections only reorder the three first-chapter scenes and the two later ones.
- Expected trace differences: a random pick between two start-up sounds and the original's fade-wait polls (`Effect.7`, `Ui.1` 256 to 259). Two messages in 01_3_1 pass text straight to `MesWnd.3`, which the probe cannot read.
- `Sprite.5`, used once after the help picture loads, lays it over the screen copy the next `Game.12.3` fades away, so help shows at once and that crossfade is cut.
- Typing waits (1 - text speed) × 150 ms a character (75 ms by default), plus 300 ms after 。 、 ・ and the wide space when the pause setting is on.
- Doujinshi screen (`comic.rs`): the words come from the lettered `do0Na.akb` page when there is one. When typing is finished or a bubble ends by itself, the whole lettered page is copied, so unspoken bubbles show too, as in the original. The page layer is the one variable 53 names.
- Doujinshi auto mode holds a bubble 500 ms plus (1 - auto speed) × 250 ms for every two bytes of its text after the first, counted from the start of the wait.
- With skip on and text already read, the original's wait returns 1 (leave); the runtime returns 0. Scripts only read it during a scene replay (H 69 is 1). `silky-run snap --title 257` plays the screen headless.
- Extras: seen pictures are bits from byte 3300 (set when the screen matches an entry of the game's picture table), seen scenes bytes 3101 to 3119, heard tracks 3051 to 3063; bytes 0xbba to 0xbbc open the tabs. The original shows no help lines there (the `*.HLG` files are not read).
- Movies (`do-jin*.dat`, beside the program) are ASF (VC-1, WMA Pro, 1280 x 720, 60 fps): see [running.md](../running.md#movies-in-asf-files-optional). Without the feature, or with `/Config/Movie/Play` 0, they are skipped. `Movie.0(0, file)` sets one up, `Movie.2` plays it (1 if skipped, else 0), `Movie.1` closes it; scenes use `do-jin2` to `do-jin7`, the ending `do-jin10`.
- The original ends a movie on the confirm and cancel inputs only while a window flag is set (what sets it was not traced); the runtime ends it on any click or Escape.
- While a scene replays, right click or Escape at a message or a selection (`h[69]` = 1), or at a message with `h[55]` = 1, asks whether to return to the scene list. On the doujinshi screen the question is the one of the return to the title. Read from the program.

## Not done yet

- The opening scene's movie (`do-jin.dat`, `Movie.0(1, file)`, named as the first layer's picture) is not drawn; the original plays it inside the scene.
- Movies not compared (they were off in the trace): the `Movie.2` answer, skipping, sound volume and fade, scaling (here fitted to the screen), when the sound starts.
- The first portrait window (`Game.10`, x = -80) is not compared with a shot.

## Where things are in the executable

Addresses in `doujin.exe` of the build above, as linked. The code itself does not name them.

| What | Address |
| --- | --- |
| Image base | 0x400000 |
| `Sprite` dispatcher, jump table, `Sprite.5` | 0x444190, 0x445544, 0x445a70 |
| `Sprite.3` (plain copy), `Sprite` layer blits: plain copy, keep destination alpha (slots 0x48, 0x4c) | 0x4456d0; 0x4a6eb0, 0x4a6fd0 |
| `Game.12.3`, crossfade (fades the layer 6 copy out) | 0x496196, 0x4839f0 |
| Doujinshi wait: skip leave check, right click handler with the replay state (field 0x1480) | 0x466b6f, 0x467d40 |
| CG mode: the only reads and the clear of the flag at system object offset 0x4c4 | 0x456f10, 0x456fbd, 0x4571e3, 0x45726a |
| `Game` dispatcher (`CFuncExec` slot 0) | 0x494ac0 |
| `CFuncExec` vtable | 0x50b158 |
| Command 10 to 110: byte table, jump table | 0x495564, 0x495520 |
| Command above 910: byte table, jump table | 0x4955fc, 0x4955cc |
| `Game.10`, portrait set (subs 4 to 16) | 0x495640 |
| `Game.11`, name plate | 0x494b58 |
| Jump button (bar button 5): the full-screen `skip.akb` picture and the jump | 0x473bb8, 0x470f60 |
| `Game.12`, background and difference pictures | 0x495f60 |
| `Game.13`, standing characters | 0x4967b0 |
| `Game.14` | 0x494c72 |
| `Game.16`, second portrait set (subs 6 to 12) | 0x495b90 |
| `Game.20`, selection (result from 0x480750) | 0x494d7c |
| Selection screen: event handler, pick (option number + 1 stored as the result), result -1 on unwinding | 0x481490, 0x481158, 0x48154a |
| Title menu: result loop, click handler (new game result 1 at 0x492f46; extras buttons store place + 1 at 0x492e5b, 0x492eb3, 0x492f0b, 0x492f63) | 0x4929c0, 0x492b80 |
| `Game.30` to `Game.32`, CG, scene and music modes | 0x498580 |
| CG mode screen: build, click, cell state, page fill | 0x456ed0, 0x457040, 0x457a70, 0x457e90 |
| CG mode variant grid: page, cell state, click, picture on screen, next picture | 0x45a640, 0x45a400, 0x459d50, 0x45aeb0, 0x45b170 |
| CG mode: cell table (29 entries), picture table (279 pictures, background and layers) | 0x535ce0, 0x535ec0 |
| CG seen bits: name registration, commit | 0x458e40, 0x458c30 |
| Scene mode screen: build, click, cell state, page fill, hover animation | 0x46c710, 0x46cb60, 0x46d210, 0x46d580, 0x46db80 |
| Scene mode: scene byte per cell, thumbnail frame counts | 0x53c520, 0x5030b0 |
| Music mode screen (vtable 0x509df8): code | 0x47dfc0, 0x47e730, 0x47f1c0 |
| Extras screens: confirm sound (`ses_001.wav`), cancel sound (`ses_002.wav`), shared vtable slots 0x88 and 0x8c; music mode right click, track end check | 0x439800, 0x439950, 0x47eff0, 0x47e730 |
| Completion percent of the CG, scene and music modes, and its drawing | 0x483090, 0x483270, 0x483310, 0x483380 |
| `Game.35` | 0x499650 |
| `Game.40`, doujinshi screen | 0x49a140 |
| Doujinshi object: vtable, start, step (`Game.40.5`), wait (`Game.40.0`) | 0x508eb8, 0x466370, 0x466630, 0x466790 |
| Doujinshi object: frame update, per-frame update, button draw, click | 0x4669b0, 0x466e90, 0x467130, 0x467330 |
| Doujinshi object: text typing, finish typing, hot spot animation | 0x467880, 0x467cc0, 0x468430 |
| Doujinshi object: slot 0x84 handler (result 1), per-bubble set-up | 0x467d40, 0x4685f0 |
| Doujinshi hot spot animation object: vtable, final blit, partial blit | 0x508ea0, 0x468df0, 0x468e40 |
| Doujinshi bubble table (x, y, text; stride 0x2a0 per bubble) | 0x538620, 0x538624, 0x53862c |
| Doujinshi stop-mark strings | 0x508e8c to 0x508e98 |
| Message settings readers: text speed, show speed, punctuation pause, auto speed, one-message speed | 0x424a20, 0x424950, 0x424b00, 0x423d30, 0x423ad0 |
| Click sound set-up (`ses_001.wav`), sound channel getter | 0x439800, 0x4409c0 |
| `Game.16` jump table; body, show and delete-all helpers | 0x495f44; 0x474c90, 0x474ec0, 0x474c30 |
| Layer blits: full alpha (16.7), keep destination alpha (16.8), plain copy | 0x4a9910, 0x4a6fd0, 0x4a6eb0 |
| Doujinshi bubble texts (strings from `db0001.ogg` to `comic.akb`) | 0x507a50 |
| Doujinshi: lettered page layer (variable 53, at system object offset 0xfc0), whole-page copy in finish typing | 0x467cc0 |
| Doujinshi: button click (pressed row, waits for the click sound), button draw | 0x467330, 0x467130 |
| Doujinshi: sound wait (slot 0xc8, playing check 0x439530) | 0x439550, 0x439530 |
| Doujinshi: auto-mode deadline (field 0xb4, set at the wait start), its check | 0x466cfe, 0x46704c |
| Leave question (`0x49b850`, argument 0 is the title): question strip table, strip blit (sheet `dialog_p.akb`) | 0x50307c, 0x4658ec |
| `Game.110`, title menu (built by 0x492780) | 0x494e64 |
| `Game.961` | 0x499820 |
| `Game.990`, staff roll | 0x495047 |
| `Game.993` | 0x497780 |
| `Game.1003` | 0x495142 |
| `Game.1005`, zoom and white flash | 0x497f20 |
| `Game.1006`, animation layers (byte table 0x497f08, jump table 0x497ef4) | 0x497ad0 |
| `Game.1007`, voice-linked pictures (`.vo` loader 0x469970) | 0x49516d |
| `Game.1006` breath animation: list slot, entry, key builder, `.brt` loader | 0x456180, 0x455b30, 0x455e20, 0x456360 |
| `Game.1006` breath fade step (user step), clear all | 0x455aa0, 0x455d90 |
| Keyframe stepper, key constructor, add key, start and stop, timeline | 0x4ac3e0, 0x4acc00, 0x4abfc0, 0x4ad490, 0x4ad060 |
| `Game.1003` object (sub switch) | 0x475de0 |
| `Game.12.8`, rule wipe of the shown picture | 0x483e50 |
| `Game.12.7`, reset of globals | 0x484270 |
| `Game.1009` | 0x495228 |
| `Game.1010` | 0x4983b0 |
| Title menu object: build, page switch, click, hover, cell state | 0x492780, 0x4938e0, 0x492b80, 0x492b30, 0x4931d0 |
| Title cell tables: places, sheet cells, sizes (11 cells) | 0x53c6c0, 0x53c668, 0x53c718 |
| Message window layers and button cells | 0x470aa0 |
| Message window button tooltip lines | 0x471310 |
| Message window button states (hide 0xd, padlock 0xe); source column of each button (home and power cells swapped, table at 0x50f320) | 0x4725b0 |
| Message window click-wait mark | 0x476f00 |
| Message window text: start (wait set from the text speed), one-character step with the stop-mark pause | 0x4783a0, 0x479c20 |
| Portrait windows: second (`Game.16`), first (`Game.10`) | 0x474c90, 0x475340 |
| Message window settings (`/Config/MesWnd/*`): position, move flag | 0x424130, 0x424200 |
| Padlock setting (`/Config/MenuLock/Enable`, 1 when not set) | 0x425830 |
| Config flag test used by 10, 12, 16, 993, 1006 and 1007 | 0x423ee0 |
| Message window list (singleton) | 0x49d600 |
| Game object holder (singleton) | 0x49a5f0 |
