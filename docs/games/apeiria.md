# 景の海のアペイリア

English | [简体中文](apeiria.zh-CN.md)

Japanese build (SILKY'S PLUS WASABI, 2017) with the official update. The runtime knows it by `apeiria.exe`: version 1.0.3.0, linked 2017-11-09, SHA-256 `dba4857ac6adb02b453a73694737124725bd4c91a9a7ecd60816fa7266e6317e`. Engine profile: [engine-2017](../builds/README.md#engine-2017). `Game` commands: [game-commands.md](../game-commands.md#景の海のアペイリア), and below.

All 171 scripts decode; the story text is in the scripts (no MAP tables). Headless, `silky-run snap` runs the whole story to its end with every engine and `Game` call carried out.

## What works

- Text, ruby and message window (name plate, portrait, click-wait mark): text layout compared letter by letter, the rest read from the program.
- Window buttons and their ring; the jump stops on the same line as the original (compared). The window's fade out and in on `MesWnd.2` compared.
- Choices (`Select.2`, four to a page) and title menu with its extras page: read from the program.
- Standing characters, their slides and white flashes: read.
- Picture changes timed to the voice (`.vo`): compared.
- Movies, including cutting them short: clothes-change movies compared; other movies and moving backgrounds read.
- Screen effects, attacks, spells and pictures over the scene: read.
- αMAIL, the hologram, deduction board, explanation slides, DNA PC, HP gauges and mail screens: read; slides and hologram face changes compared.
- Extras (CG, scene, music): read.

### Settings, sound, save, load and backlog

Drawn from the game's own layout (`games/apeiria/system/`, shared with [言の葉舞い散る夏の風鈴](kotonatsu.md)). Compared by screenshots [in that game](kotonatsu.md#compared-with-the-original), not in this one.

- Long scrolling settings and sound pages; 100 manual, 10 quick and 10 auto saves in one list with thumbnails and delete mode; a note of up to 32 Shift-JIS bytes on manual saves.
- Backlog full screen (three messages) or in a window (one), with voice replay, loop and play in a row.

## Notes

### Messages and window

- Message cell size and line distance are in globals 30 and 31; a four-line message uses 26 and 37.
- One message in S0501 passes its text to `BackLog.2` instead of `BackLog.3`; it is shown all the same.
- Window parts are placed from `/Config/MesWnd/Pos`, which the program only reads.
- Window fade and ring fold take 12 ticks here; the original draws 12 steps about 33 ms apart. With no window up, or with scene skip on, they happen at once.
- Window buttons are `mes_o.area` ids 1 to 11: save, load, quick save, quick load, loop voice, jump, backlog, auto, skip, skip-all, settings.
- `Game.961` is a voice the next message does not cut; `Game.14` auto saves.
- `Game.13` sub 6 sets cheeks, 8 moves at once, 13 lets a character vanish.

### Voice-timed picture changes (`Game.1007`)

- `.vo`: three u32 (count, what changes, milliseconds), then 792-byte records (slot, size, flag, three 260-byte names). The time counts from the message window starting the line, not from the voice.
- Kinds: 0 window portrait, 1 standing character, 2 event picture, 3 hologram. 0 and 1 change at once; 2 and 3 cross-fade.
- The code sets up kind 1 like kind 3 (a 12-frame cross-fade), yet the original under Wine swaps kind 1 in one step. Why is not known; the runtime copies the swap.
- The next message ends a running fade and makes pending changes at once, except the portrait's, which is dropped. Sub 1 cancels; no script calls it.

### Movies

- `.vsd`: `VSD1`, a u32 padding length (0x4b400), zeros, then an MPEG-1 system stream. Clothes-change movies are 1280 x 720, 30 pictures a second, no sound. FFmpeg's r_frame_rate of 60 counts fields.
- `Game.999` sub 0 starts a movie on a layer (not with scene skip on), `Movie.3` waits, sub 1 fades it out over 32 frames. The layer lies over the scene and characters, under the message window.
- `Movie.3` is cut by Escape, Delete, secondary click or Ctrl while global 55 bit 11 is set (bit 14 disables Ctrl), and answers 1. A clothes-change movie cut short keeps playing under the fade. Global 55 bit 13 is set while a movie plays.
- `Movie.1` plays a film under the characters; its `.mov` file says whether it loops. The original cross-fades a new film over a running one in 4 or 8 pictures; the runtime cuts.
- The original plays through DirectShow. Under Wine it needs 32-bit GStreamer with mpegpsdemux, mpegvideoparse, an MPEG-1 video decoder, mpegaudioparse and mpg123audiodec.

### Screen effects and pictures

- `Game.993` shakes a half-transparent copy of the background and its difference pictures, not the screen.
- `Game.998` attacks, `1000` specks, `1001` screen effects, `1002` spells, `1005` zoom flash (nothing with scene skip on).
- The scripts cover the screen with sprite 7 around each attack; where they do not copy it back, the background stays black until a new one. What effects draw into the background stays with the scene and is saved.
- Sprite rule wipes have a soft edge 255 levels wide, opacity `min(own, level - r)`, level stepping by `512 / (frames - 1)` from one step up, so they are whole slightly before the last frame.

### αMAIL (`Game.1012`)

- Sub 0 draws the list (A or B), 1 opens, 2 closes, 3 and 4 open mail, 5 and 6 new-mail notice, 7 Apeiria's system window, 8 and 9 selected row, 10 scrolls 381 pixels, 11 newest row (byte 1200 or 1400), 14 puts a mail in the first free byte of 1400 to 1499.
- The program leaves out half-width colons in mail text.

### Apeiria on the hologram (`Game.1013`)

- Sub 2 shows her (top half: rule 47 wipe with light specks; otherwise a fade), 12 frames; sub 3 fades her out. The script waits.

### Pictures over the scene

- `Game.995`, copies of one picture: subs 1 and 2 fade in and out, 4 smoke, 5 swell, 6 hop, 7 enlarge, 8 burst.
- `Game.994`, deduction board: 0 set up, 1 drop, 2 open, 3 close, 4 new picture, 5 new picture with a marker. Scene skip skips all but 1.
- `Game.996`, notes panel and explanation screen: 13 and 14 fade in, 15 blink, 19 repeated fade, 16 stop, 17 fade out, 18 draw into the background.
- `Game.997`, item panel.

### Explanation slides (`Game.991`)

- A 1280 x 3880 layer over `tbg.akb` or `wbg.akb`, seen through a 720-line window. Subs: 0 make, 1 drop, 2 copy a picture, 3 and 4 fade in, 5 and 9 blinking and repeating pictures (rebuild after load only, from Save key 65), 6 finish animations, 7 fade out, 8 keep in the background, 10 to 12 scroll.
- Sub 3 ignores its rule. The original fades a sprite that is never drawn (priority -1), so the picture appears at the end; the runtime copies this.
- Sub 4 blends alpha too, so what shows grows about with the square of the time where the old line is transparent (compared).
- Subs 3, 4, 7 and 10 take no click. A sub 12 during another sub 12 replays the first scroll from its start, then runs the second; the runtime copies this (only S0509 does it).
- The slides sit under the characters; the scripts never show both.

### DNA PC and HP gauges

- `Game.1014`: 1 and 2 open and close the window, 3 removes it, 4 and 5 bring the DNA strand in and out.
- `Game.1015`: 1 and 2 slide a gauge in and out, 3 moves HP, 4 queues a step, 6 and 7 start and stop HP drain, 9 ends all steps, 11 queues empty and full 50 times. The original also writes HP to word variables 100 to 104, which no script reads.

### Conclusions list and mail forward screen

- `Game.992` draws the list from bytes 1300 on (count in byte 1320) into the background: cell column v / 100, row v % 100; a value under 100 gets 100 added once drawn. Sub 1 draws one mail.
- `Game.1016` sub 0 is a modal choice of mail; rows are the set bytes 1001 to 1003, 1100 (twice), 1101 (twice) and 1102 (four times), only the first three in mode 1. A row outside bytes 1 and 2 ends the screen at once in other modes. No close button; frontends answer it as a selection. Sub 1 draws the list into the background.

### Extras (`Game.30` to `Game.32`)

- Kept across games in byte variables from 3000: CG bits from byte 3300 (set by `Game.12` when a picture matching the executable's table is shown, or sub 13), music from 3050, scenes from 3101; bytes 3002 to 3004 open the modes.
- While a scene replays, right click, Escape or Delete at a message or a selection (variable H 69 is 1), or at a message with H 55 at 1, asks whether to return to the scene list.

## Not done yet

- System screens were not compared in this game. Arrow keys, Escape and the decide and cancel sounds on them are not checked or not done. The screen effect speed is stored but changes no transition. The look of the disabled auto-save box and the meaning of the stored right-click value are assumed.
- Engine calls are traced against the original only in part.
- Not known: what `Game.1007` sub 1 does to a running fade; whether `Game.999` sub 1 waits under scene skip (here it does not).

## Where things are in the executable

Addresses in `apeiria.exe` of the build above. The code itself does not name them.

| What | Address |
| --- | --- |
| `Game` command dispatch | 0x48bf50 |
| Title menu (`Game.110`) | 0x490250 |
| Message window: sheets, ring button places (0x529b08) | 0x45eac0 |
| Ring button states; tooltip lines and balloon | 0x45ffd0; 0x45f4b0, 0x460570 |
| Jump: start; end at a scene start, elsewhere | 0x45ef10; 0x45f170, 0x45f120 |
| Click-wait hourglass: sprite, frame step | 0x463720, 0x46fc80 |
| Message window: band and window colour | 0x4639c0 |
| Message window: one button drawn | 0x460350 |
| Message window: button states | 0x45ffd0 |
| Message window: close (`MesWnd.2(0)`): 12-frame fade of the band layers, hide button, name plate and portrait with the ring folding, waited with no click; ring fold | 0x4641f0; 0x460f90 |
| Message window: show (12-frame fade-in with the ring unfolding, waited with no click; at once when asked); ring unfold; the message start that shows it; `MesWnd.2(1)` | 0x463d20, 0x463df0; 0x460a60; 0x464850; 0x4b5fc0 |
| Name plate | 0x465e00 |
| Standing characters sliding in and out | 0x44a430, 0x44a560 |
| Settings pages: reset to defaults | 0x494d50, 0x494e30, 0x494c30 |
| Save rows: date and time figures; top boxes: figures, drawn | 0x472ea0, 0x472f60; 0x472d40, 0x472df0, 0x4726f0, 0x472a10 |
| Backlog: full screen, window | 0x43f350, 0x43b170 |
| αMAIL (`Game.1012`) handler | 0x4912d0 |
| αMAIL object: sheets loaded | 0x477ba0 |
| αMAIL subs 0, 1, 2, 3, 4, 5, 6, 8/9 | 0x4783b0, 0x477db0, 0x478060, 0x4788a0, 0x478bf0, 0x478e60, 0x479200, 0x479480 |
| Hologram (`Game.1013`) handler; her place, the panel's place | 0x491550; 0x468410, 0x468480 |
| Hologram: show (sub 2), fade out (sub 3), take away | 0x467eb0, 0x4681c0, 0x467720 |
| Light specks (`CMiniLightAnime`): set up, first specks, step, start again | 0x468660, 0x4689b0, 0x4688a0, 0x468c90 |
| Window portrait: face windows | 0x4625b0 |
| `Game.12`, `Game.13`, `Game.14` handlers | 0x48c710, 0x48ca40, 0x48d0e0 |
| Copies of a picture (`Game.995`): handler, set up, show, hide, subs 4 to 8; spot tables | 0x48dad0, 0x487700, 0x487950, 0x487ce0, 0x488070, 0x4885a0, 0x488930, 0x4890f0, 0x488cf0; 0x574c60 (by count through 0x4891b0) |
| Deduction board (`Game.994`): handler, open (sub 2), close (sub 3), new picture (sub 4), marker (sub 5) | 0x48ddf0, 0x453fd0, 0x454250, 0x4544e0, 0x454790 |
| Notes and explanation screen (`Game.996`) | 0x48e060, 0x46d990, 0x46e000, 0x46e170 |
| Explanation screen: fade in (subs 13, 14), blink (15), pulse (19), fade out (17), into a layer (18) | 0x46e4c0, 0x46e6a0, 0x46e880, 0x46eba0, 0x46e260, 0x46e430 |
| Wavering picture (`CRasterAnime`): step, draw | 0x46fd50, 0x46ffa0 |
| Item panel (`Game.997`): handler, open, close | 0x48e4f0, 0x45a770, 0x45ab90 |
| Explanation slides (`Game.991`): handler, make (sub 0), drop, copy a picture (2), fade in (3, 4), blink (5), fade out (7), into the scene (8), repeat (9), scroll (10, 12) | 0x48d5d0, 0x484c60, 0x46e100, 0x484d50, 0x484fc0, 0x485200, 0x485410, 0x46e260, 0x484e10, 0x485a50, 0x485790, 0x485910 |
| Sprite key lists: append a key; start an animation (key index 0 of every sprite in it; wait and click flags); wait with no click; step a move or fade; overlay cross-fade blend | 0x4c29e0; 0x4c0460; 0x4c0440; 0x4c2470, 0x4c14c0; 0x4bb8e0, 0x4bda80 |
| Sprite animation: flush (run every key to its end), sprite lookup by priority | 0x4c0670, 0x4b8030 |
| Sprites: set priority (-1 takes the sprite off the screen's list), draw the list on the screen; picture copy into a layer (mode 1: plain copy of every pixel) | 0x4c2170, 0x4c31a0; 0x4bb360, 0x4bd670 |
| Clothes-change movie (`Game.999`): handler, play (also `Movie.0`), wait (`Movie.3`), stop the players | 0x48e9c0, 0x4abdc0 and 0x42c220, 0x4abf20, 0x42c500 |
| Movie: DirectShow graph built (filters, merits); input ids for the wait (0x101 Escape, Delete, secondary button; 0x103 Ctrl held) | 0x42bd60; 0x4964e0 |
| Sprite layers (`Sprite.0`); standing character priority (5 + depth) | 0x4af2f0; 0x44a040 |
| Standing character face: new picture made, second picture loaded | 0x44a0d0, 0x44a270 |
| DNA PC (`Game.1014`) | 0x4917e0, 0x452130, 0x451ff0 |
| DNA PC system window: open, close | 0x452400, 0x452ae0 |
| DNA strand: set up, fade in, fade out, frame, rows | 0x452d40, 0x452630, 0x452800, 0x4530d0, 0x453410 |
| αMAIL light specks: set up, step, first specks, start again | 0x47a0a0, 0x47a2a0, 0x47a3b0, 0x47a5a0 |
| Sprite wipe: start, set up of the steps (level 0 to 512), step of the rule mask (opacity `min(own, level - r)`) | 0x4c2200, 0x4c1370, 0x4c1a60 |
| Sprite animation: start (waits when asked), wait task | 0x4c0460, vtable 0x532a60 |
| HP gauges (`Game.1015`): handler, set up, colours and bar, queue | 0x4918b0, 0x457600, 0x458920, 0x457c80 |
| HP gauges: slide in, slide out, HP move, step of a slide and of an HP move | 0x457890, 0x4579f0, 0x458290, 0x458390, 0x458420 |
| HP gauges: shake step, its offset tables | 0x458480, 0x534770, 0x534b50 |
| Long voice (`Game.961`) | 0x491d70 |
| Voice-timed picture changes (`Game.1007`): start, timer, the four kinds (set up, step, end) | 0x48fde0, 0x454bc0, 0x454dd0, 0x454eb0..0x4569c0 |
| Voice-timed picture changes: set up of kinds 0 to 3; step of kinds 0 to 3 | 0x454eb0, 0x455540, 0x4560a0, 0x4567e0; 0x454f40, 0x455640, 0x456330, 0x456860 |
| Voice-timed picture changes: flush and end (with the saved keys) of kinds 0 to 3; the next message's two entries | 0x455100, 0x455790, 0x456400, 0x456970; 0x455150, 0x455820, 0x4564a0, 0x4569c0; 0x454cd0, 0x454d40 |
| Voice-timed picture changes: kind 0 builds its cross-fade on a temporary animation and flushes it (0x4c0670); kinds 1 and 3 queue a 12-frame keyframe at set up | 0x454f40, 0x4c0670; 0x44a6a0, 0x4677b0 |
| Standing characters: set a body, set a face (cross-fade of 12 frames), set cheeks | 0x449cd0, 0x44b430 (0x44a6a0), 0x44b760 |
| Apeiria on the hologram: set a picture (cross-fade), add an expression | 0x4677b0, 0x467c90 |
| Window portrait: set a picture (cross-fade, shown with a fade when not up) | 0x462290 |
| Cross-fade of two surfaces (per channel `T[old][255 - a] + T[new][a]`), its product table | 0x4bb8e0 (0x4bda80), 0x57d9f0 |
| Extras (`Game.30` to `Game.32`) | 0x490990 |
| CG mode: open, page, buttons, click | 0x444640, 0x445370, 0x445000, 0x444780 |
| CG entries, pictures (and the copy the seen check reads) | 0x55cc70, 0x55d1e0 (0x562d00) |
| CG seen check, set by number (`Game.12.13`) | 0x446150, 0x4465a0 |
| CG entry grid: page, picture, next, previous | 0x448420, 0x448c00, 0x448ea0, 0x4491a0 |
| Completions; mode buttons open | 0x46eea0, 0x46f050, 0x46f110; 0x46ee30 |
| Scene mode: open, page, buttons, click, slide show | 0x4593a0, 0x459dc0, 0x459ae0, 0x459470, 0x45a410 |
| Yes/no dialog: made, drawn, item drawn; question rows | 0x4513d0, 0x451a00; 0x5299d0 |
| Back to the title or the scene list (dialog, then the scene list's end or the title) | 0x4b5260 |
| Scene bytes, slide show lengths | 0x56e8b0, 0x5299f0 |
| Music mode: open, list, scroll bar, play, volume | 0x469740, 0x46ad60, 0x46b1d0, 0x46a490, 0x46aa70 |
| Extras arrow keys (up, down, left, right): CG mode, CG entry grid, scene mode, music mode | 0x444ca0.., 0x447d00.., 0x459770.., 0x469f10.. (+0x50..+0x5c of each screen's vtable) |
| Extras fade in, fade out; key loop | 0x4a2bc0, 0x4a2d90; 0x4a6e60 |
| Standing characters: centre shift by slot, top edge by character | 0x44c690, 0x44c710 |
| Window portrait: place and size | 0x461ca0 |
| αMAIL subs 7, 10, 14 | 0x478700, 0x479790, 0x4786b0 |
| Game object (DNA PC at +0x50, HP gauges at +0x54) | 0x4b4210 |
| HP gauges: place on screen | 0x458140 |
| Timers (`Game.1006`) | 0x48f840 |
| Conclusions list (`Game.992`) | 0x491ea0, 0x453950 |
| HP over time (`Game.1015` subs 6 and 7) | 0x457b80, 0x458310, 0x458690 |
| αMAIL system window, body page, sent mail (`Game.1012` subs 7, 10, 14) | 0x478700, 0x479790, 0x4786b0 |
| Mail forward screen (`Game.1016`): handler, set up, show rows, click handling, row available check | 0x491c50, 0x45d210, 0x45e690, 0x45d7f0..0x45d9a7, 0x4a7600 |
| Mail forward screen: open and fade-in, draw one row, pointer update, right click | 0x45d470, 0x45e460, 0x45d600, 0x45db10 |
| Screen shake (`Game.993`), its step and offset tables | 0x48d380, 0x4779b0, 0x5346c0..0x534b6f |
| Zoom flash (`Game.1005`) | 0x48fa30 |
| Effect handlers: specks (1000), attacks (998), screen effects (1001), spells (1002) | 0x48ecd0, 0x48e610, 0x48f150, 0x48ee60 |
| Attacks: dispatch by kind; kind builders | 0x435130; 0x435400..0x438cc0 |
| Attacks: bullet streaks (set up, step, draw); fireball (set up, step) | 0x439fc0, 0x43a390, 0x43a530; 0x439940, 0x439a00 |
| Attacks: random slashes; sword rain | 0x43bbc0, 0x43c1c0; 0x43a7e0, 0x43aaa0 |
| Specks (`Game.1000`): set up, step, draw, end | 0x45c800, 0x45cab0, 0x45cd50, 0x45ce70 |
| Random slashes (`Game.1001` sub 6): object, step, draw; builder | 0x43b330, 0x43b0c0, 0x43afe0; 0x4822d0 |
| Spells (`Game.1002`): builders for subs 0..6, 9, 10; glitch bars | 0x489250, 0x4898d0, 0x48a000, 0x48a1c0, 0x48a4d0, 0x48a720, 0x48a920, 0x48acc0, 0x48b0f0; 0x489550 |
| αMAIL open: start of its wipe (rule 46, 64 frames) | 0x477f2c to 0x477f34 |
| Sprite wipe: constants 512.0 and 255.0 | 0x534654, 0x53460c |
| Sprite wipe: vtables with the rule-mask step | 0x5317e0, 0x532c48, 0x532f4c |
| Rule wipes of the hologram, of rule 35 and of the black wipe (rule 60) | 0x467fba, 0x45b854, 0x48217e |
