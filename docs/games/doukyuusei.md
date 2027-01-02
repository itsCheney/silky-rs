# 同級生 Remake

English | [简体中文](doukyuusei.zh-CN.md)

Steam release (Shiravune, 2022) in English, Simplified Chinese and Traditional Chinese; there is no Japanese text. Build: `doukyuusei.exe` 1.0.4.0, SHA-256 `9c9841fbca3a422a36f7ddef696f6164b4206ff622ecdb5cc1b4f45c8b231451`, linked 2022-03-15. The runtime knows the game by that file name. Screen 1920 x 1080. Engine profile: [engine-2022](../builds/README.md#engine-2022). The game numbers its `Game` commands its own way ([game-commands.md](../game-commands.md#同級生-remake)).

It is an adventure in a town: the hero spends a summer break going from place to place, and scenes start from what he looks at and whom he meets. Headless, `silky-run snap` plays the opening, the hero's room and more than two hundred visits over several days.

## What works

"Compared" means checked against the original; the rest was read from the program.

- Text in English and Chinese: the message window and its buttons, name plate, speaker icons, backlog. Chinese message text compared.
- Title menu, first-start petal intro, movies.
- Name entry: the grid, typing, input method, paste, focus moves. Keys and focus moves on the grid compared, paste not.
- The room screen with look mode, menu, hints, mouse pointers and keys. Look mode, the plate after a look, the hint bar after a language change and arrows from no focus compared.
- Selections with marks, paging and keys. Badges of marks 2 and 3 compared, except in replay.
- Walking maps: walking with keys and mouse, places, the map jump page, place labels.
- Status plate, menu button, easy and classic mode, the hours dial, character picker, notices, the "comment unlocked" pop-up.
- Flag list and calendar with its jumps. The jump's transition compared.
- Faces that change in the middle of a voice line.
- Faces and standing characters in conversations, the pan over tall pictures, the train in Misa's scenes.
- Save and load (also on walking maps) with comments. The clear button, dialog keys, comment text and caret compared.
- Both settings pages and the sound page.
- Extras: album, memory reel, music mode, comments page.

## Notes

### Text and messages

- Each script `X.MES` has `X_EN.MAP`, `X_CN.MAP`, `X_TW.MAP`. `Game.24(id, 0)` takes line `id` for the next `MesWnd.3`, `(id, 1)` names the speaker from `NAMES_<lang>.MAP`, `(name, 2)` loads a table. The program appends `_EN.MAP` etc. to that name and keeps the table until the next call, whatever script runs.
- So the table is not tied to the script's file name. The update archive's `*_Z_R18.MES` scripts pass the plain name and have no tables of their own: `MISA_Z_EN.MAP` has 334 lines, the message count of `MISA_Z_R18.MES`, and `MISA_Z.MES` uses the first 205.
- In lines, `\n` breaks, `\i` toggles italics, `:myname:` is the hero's name (Takurou, 拓郎). `Game.22` makes the hero the speaker.
- A system screen opened over a message fades the whole window out first (twelve linear passes, fewer at faster screen speed, input waits) and back in afterwards. Switching between system screens keeps it away. A window the player hid does not fade.
- English words wrap at 74 half-width cells; Chinese takes 37 characters a line.
- The click-wait mark's frame time is a guess.
- A full-width character missing from `font_zen` (e.g. 拓) is drawn from the `--font` face. The original has no fallback and reads outside the sheet.
- GDI text (the hero's name when it has a wide character, hint bars, flag list, save card and comment, name entry) never uses the bitmap font. The original asks for SimHei (name entry: MS Gothic); here the `--font` face stands in, and weights 700 and 900 are made by widening glyphs 1 and 2 pixels. Without a face this text is not drawn. The name plate's test is East Asian Width, not a missing glyph.
- `Game.25`: the executable writes a year from byte 18000, 32 bytes a month, a byte a day: weekday (1 Monday to 7 Sunday), plus 8 on a holiday, 0 past the month's end.
- `Game.23(name)` returns `x_en.akb`, `x_ch.akb` or `x_tw.akb` for `x.akb`, or the name itself if that file is missing.
- `Game.10`: 10 wipes the window's text (library function 47 calls it), 11 brings the window back and takes the plate down unless byte 4084 is set, `(n, 15)` shows speaker icon n, 16 removes it, 28 to 30 put the plate up, down, redraw. Values below 10 do nothing.

### Pan, faces and train

- `Game.33` (`E09.MES`, `KAORI_X.MES`; `pan.rs`) pushes step in pixels, step delay (ms), end y, end x, start y, start x, and pans a 1920 x 2160 picture on layer 1. A screen speed other than the first makes the step four times larger. The argument order of E09's `Sprite.3` call before it is inferred from the script's values, not the engine's sprite code.
- "Skip scenes" (`/Config/SceneSkip`) would drop the pan and the voice faces, but nothing in this build turns it on: there is no control for it, and `MAIN.MES` sets it to 0.
- `Game.35(file, 0)` reads a `.vo` file (a count, then entries of time in ms, `Anime` group, index, -1): faces that change while the line is spoken. Closing the message, or the voice ending, applies the last one at once. Sub 1 drops them.
- Faces run through the engine's `Anime` class from `.ax` files: 10 groups of 32 programs, then from byte 1280 cells of seven numbers (kind, source x, y, width, height, screen x, y), then the programs. Cells come from sprite 5 and stay until the background is reloaded; kind 3 restores the background first. While a `Game.13` picture object is up, cells draw onto it.
- `Game.34(index, group, name)` starts the program unless it already runs; the name is unused. `Anime.10` and `Anime.12` do not wait here. Object fades are a cross-fade of the screen here; the original fades while the script goes on.
- `Game.39` (subs 0 to 5): make, remove, bring in, send off, park, draw background. The moves wait and a click does not cut them. The message window stays over the train. Code in `train.rs`, `unlocked.rs`.

### Title, intro and name entry

- "Continue" and "Quick Load" are gray without a save.
- The main script calls the intro (`Game.31`) once while byte 8014 is 0. Input does not skip it. It takes 386 passes; a pass is a tick of the original's timer (over 15 ms), here 1/60 s.
- The name is NUL-terminated UTF-8 at raw byte 18500 (100 bytes); the default stands when empty. `Flag.5(count, start, file)` reads raw bytes from a flag file and `Flag.9` writes them; memory scenes start with `Flag.5(100, 18500, 0)`.
- `Flag.3`, `5`, `7`, `9`, `11` and `14` are carried out here; `Flag.11` keeps all bytes, as the engine's does. The kept ranges below are not changed by these calls.
- The name holds 10 columns (English) or 5 characters (Chinese). A name equal to one of 142 cast names is refused.
- Typed and pasted text arrive through `Session::text_input`, `preedit` and `paste`. English typing takes only `0-9A-Za-z`, at the end. English paste is filtered to the program's character table, Chinese paste is not. Paste overwrites in place with the original's mixed limits of 5 and 10 in both languages.
- One focus is shared by mouse and arrows. Tabs, kana kinds, scrolls and bar areas have no picture here but take focus and do nothing, as in the original (e.g. Down from the grid's left columns).
- The pointer warps and focus moves follow the program's tables (`keys.rs`, `name.rs`).

### Room, selections and dialogs

- `areasel_0N.carea` (a byte per pixel, 255 none) says which room button a pixel belongs to. Hot spots come from the `.area` file named by `Game.17(file, 0)` (`42.area` for the hero's room); an id's high byte is the verb (0 look, 4 open, ...), the low byte the object.
- `Game.16(set)` returns (verb + 1) × 256 + object, or 255 × 256 + button id. Cancel returns 0xffff (the hero's room then asks whether to leave), leaves look mode, or returns 0 on the plain selection `Game.17(1)`.
- Byte 8000 stays set after a click on a thing, so the place's next room opens in look mode.
- In look mode and the plain selection the hint bar jumps up 100 pixels while the pointer is over it, and arrows move the pointer (15 pixels, 45 with Shift). Hot spots take no key focus.
- A quick save holds the message before the room, so loading shows that message first; the original returns to the room itself.
- Selections: each option body leaves its line id in `h[40 + N]`, and the answer is N + 1, so a gated option leaves a gap. Over four options page. Mark `b[1900 + N]`: while `h[69]` is not 0 only marks of 1 can be picked; text is gray only when `h[69]` is 1 and the mark 0. Marks 2 and 3 show badges in easy mode.
- `Game.29(kind)`: hours to sleep, wind back or skip (0, 1, 2); returns the hours, 0 for back.
- `Game.36(sub)` (fortune teller, confession): byte variable i enables card i. Returns the card from 1, or 15 for back (sub 0 only).
- `Game.30(kind)`: 0 name not available, 1 flag list, 2 easy mode hint, 3 flag list first-open; others do nothing.
- `Game.37(n)`: n is the picture `comment0n.akb`. It writes no variable; SECRET, GENBA and BABA set bytes 3479, 3482 and 3481 themselves.

### Walking maps (`Game.20`)

- The program reads a call's values from the last back; the sub command is last.
- `.mpx`: width and height (u16), then 5 bytes per 48-pixel tile by row; byte 4 is the wall flag.
- `.ccd`: header words for walker, program, start and tile pattern tables. There are (word 1 − 9) / 14 walkers of 14 bytes: flags (1 shown, 0x10 stopped by walls, 0x20 camera follows, 0x40 hero), look, width, height, x, y (u16), facing × 16 + frame, program, command, count, program counter.
- `.eve`: 12-byte records (id, left, top, right, bottom, allowed facings: up 1, down 2, left 4, right 8), up to 0xffff.
- Camera is saved at raw bytes 7097 and 7098, walker i at 7091 + 3i.
- A step takes 66, 33 or 16 ms by `/Config/MapSpeed`. The path walk is not the shortest way; script bytes 1691, 1693, 1694 and 4068 change the search order. With byte 4067 set, a click, Escape or Delete ends the walk at its next step.
- Place labels show in easy mode while byte 7088 is clear; `TOWN1.MES` sets it for the walk with Kazuya.
- Map jump: byte 7089 is the page (0 town, 1 Yabuki, 2 to 5 school floors, 6 DEN, none). Town places need their bytes (`b[1697..1713]`; Reiko's house 1702 or 1692), Yabuki's last five `b[1715..1719]`. The school leaves out the 2F stairs (ids 1, 14, 15, 22) in mode 3 by number, though the floor scripts handle them. A press ends the walk with `0xff00 | place` and the script walks the hero there.
- Who is where is in `who.rs`, with decision graphs in generated `who_data.rs` (do not edit). The clock is taken 15 minutes ahead (school: 10, plus 10 per floor of distance).

### Status plate, game mode, flag list

- The plate reads globals 4 (weekday, 0 Sunday), 7 (month × 100 + day), 12 (money in hundreds of yen) and 19 (hours × 100 + minutes). Walking maps leave it up.
- `/Config/GameMode` (1 easy, the default; 0 classic) is `classic_mode` in `system.json`. It is read at each draw and scripts never see it. Easy adds the E diamond, selection badges, jump page faces, map labels and the flag list button.
- The flag list needs byte 8013 and is off on 31 August. Byte 8019 marks the first-open notice seen.
- Events are built per girl as the program's 14 builders do (`flag_build/`, checked against the builders run on random story states), then fitted to the time, place (bytes 8004, 8005) and cash. Once one waiting event is locked, later ones are too.
- A jump sets date and time, takes the fare, sets bytes 8004, 8005, 4069 (stage 1), the event's byte, 8001 and bit 0x80 of the flag word, then throws away the interpreter's frames and runs the event's script. Variables are kept.
- Girl 4's extra event is added when byte 235 is set, after her first; byte 480 marks it done, words 330 and 331 hold its day and time.

### Saves and dialogs

- Twenty auto saves (slots 140 to 159) and ten quick saves (slots 160 to 169), both newest first.
- A save on a walking map stores the interpreter's snapshot plus a log of the map setup (`TownLog`, file names only); loading rebuilds the map, so walker programs, follow state and held keys start fresh. The original replays its own store and jumps back to the message before the walk (112 in `town1.mes`).
- Comments wrap at 20 columns and keep 41; the card shows two lines. Characters outside ASCII count as two columns here; the original uses an East Asian Width table.
- Comment typing takes `0-9`, `@`, `A-Z`, `a-z` up to 20 columns; input method text and paste (unfiltered) are cut to 40. The caret is always at the end.
- Shipped data quirk, copied: the fourth rectangle of `SAVENOTE.AREA` (the clear button) has id 0, not 0x200, so clicking it confirms like yes and arrows cannot reach it.
- Backlog hint lines step 25 pixels here: measured, though the executable's step is 26.

### Settings and extras

- A new install starts music at 55 %, effects at 70 %. A voice file belongs to a character by its first letter.
- Ending flags (bytes 1720 to 1899), picture, scene and music flags (4000 to 6999) and comment flags (3479 to 3485) are kept across games, as soon as they are set.
- With `update.arc` present the program sets `/R18` to 1, which picks the picture tables, page counts and `_r18` sheets. The script variants are chosen by the scripts (`OMAKE.MES`), not the program.
- Extras tabs answer 100 with the page in global 12. Album and reel picks answer with girl, place and page in globals 10, 13 and 17. Back answers -1.
- Music: four discs, 58 tracks, flags from byte 4100; any album ending opens all. The record label does not spin here.
- Comments page: eight messages, the first always open, the others by bytes 3475 to 3482.
- The original writes bytes 3479 to 3485 to its system file when the hero's computer is opened. 3475 to 3477 are never written there, so those three messages last one game, there and here.
- A right click or Escape in a memory scene (`h[69]` = 1) asks to go back to the scene list; yes ends the message with 1, a selection with -1. Read from the program.

## Not done yet

- Not compared: the message window's fade over system screens (its interpolation, whether the menu buttons go with it, whether it returns at once after a key-opened screen).
- Not compared: input method composition (comment field and name entry), paste in name entry. East Asian widths are approximated.
- Name entry: the Japanese kana and kanji pages (not in this build).
- Chinese text not compared: the real faces and 700/900 weights (the settings sample line looks bolder in the original), the width table (common wide and ambiguous ranges only), a missing half-width character, hint bar wrapping, the English grid of name entry.
- Calls that change nothing here: `Game.10` subs 12 to 14 and 17 to 27, `Select.0(-1)`, `Game.20(24)` with a `.pal` file (not a sub command in this build), `Game.27(0)`.
- Not carried out: `Flag.0`, `1`, `2` and `6`. The scripts around the hero's computer call `1` and `2` with file 999.
- The plain selection (`Game.17(1)`) is not compared; it runs the same code as look mode.
- Selection badges in replay are not seen in the original (memory replays have no selections).

## Where things are in the executable

Addresses in the program as it runs (the Steam wrapper unpacks it at its own image base). The code itself does not name them.

| What | Address |
| --- | --- |
| Image base (program unpacked by the Steam wrapper) | 0x400000 |
| `Game` command dispatch (`CFuncExec`) | 0x4e2020 |
| `Game.24` text lines and table name (sub 2 case) | 0x4e4a20 (sub 2 at 0x4e4a89, call 0x4e4af2; line case call 0x4e4c6a) |
| Text table load: adds the language part and `.map` to the name (`_en.map`, `_cn.map`, `_tw.map`); loaded once per name; opens the file | 0x4a7450 (strings 0x5956cc, 0x5956d4, 0x5956dc), 0x4a52b0, 0x4a7810 |
| `/R18` setting: key string, get, set; set after opening the update archive (key `/GameFile/UpdateArchive/File`, default `update.arc`) | 0x59037c, 0x433ec0, 0x433f40; 0x4ebd00 to 0x4ebdb8 (strings 0x59cba4, 0x59cbb0) |
| `/R18` setting read (picture tables, pages, layouts of the extras and the album) | 0x4732f9, 0x4739d6, 0x473a9d, 0x474775, 0x48d6ba, 0x48d705, 0x48db52, 0x4bc08f, 0x4bc12b, 0x4bc92b, 0x4d16fb, 0x4d1818, 0x4d1b09 |
| `Game.22` hero speaks | 0x4e31e0 |
| `Game.28` title menu | 0x4e5820 |
| `Game.16` room screen (`CAreaBase`, run) | 0x4a3500 |
| Room keys: arrow target table, pointer warp points | 0x4a3830 |
| Room look: look button clicked (pressed, sound), look run (hide, nested look mode, show) | 0x46c408, 0x46cba0 |
| Room sprites: hide, show (buttons, quick buttons, hint bar; menu button and plate when the argument is 1; skipped when already so) | 0x4a2fe0, 0x4a2ac0 |
| Room: entry (shows, or goes on in look mode by byte 8000), exit (hides); look mode's entry (back arrow, hint 259), exit (hides the arrow) | 0x46bf50, 0x46bf40; 0x46d960, 0x46d8f0 |
| Byte 8000: cleared, set by a look at a thing, read at the entry | 0x46cc16, 0x46cc44, 0x46bfea |
| Sprite effects: command queued, step, wait loop (12 passes; speed setting halves or cuts them) | 0x4f93f0, 0x4f9710, 0x4fa300 with 0x4fa320 |
| Room menu buttons: click handler (settings, save, load, backlog, schedule: hide, system screen, show), Backspace and wheel backlog | 0x46c200 (cases 0x46c2bf to 0x46c403), 0x46c650, 0x46c6f0; screens 0x4e8ea0, 0x4e8e50, 0x4e8e00, 0x4e8c80, 0x4e8f40 over 0x4e9150 |
| Message window: hide (fade out) and show (fade in) before and after a system screen; the bottom buttons' click handler, Backspace and wheel handlers that wrap the screen manager | 0x4b5540 (hide), 0x4b4e10 and 0x4b50d0 (show), 0x4b73e0 (buttons), 0x4b8e80 (Backspace), 0x4b8f40 (wheel); screen manager 0x4e9150 hides and shows it too |
| System screens fade in and out: window frame pieces and the cross-fade of the screen behind (twelve passes, waited for); settings and the first page, save and load, schedule list | 0x48e6b0, 0x48ead0 (settings, first page); 0x49c800, 0x49caf0 (save, load, schedule list); 0x4dbf50 (cross-fade in), 0x4dc390 (fade out); screen manager 0x4e9150 |
| Hint bar dodges the pointer (look mode, plain selection); home place and rectangle kept | 0x46da00; 0x46d2e0 |
| Menu button hidden, shown (slides 265 pixels right); plate hidden, shown (fade) | 0x4c8340, 0x4c8100; 0x4d87e0, 0x4d8610 |
| Key dispatcher (arrows, Enter, cancel keys to slots) | 0x451070 |
| Mouse pointer object, hover sets its picture | 0x5d1c60, 0x46e490 |
| Room buttons placed | 0x4a2720 |
| Room button drawn by state | 0x4a39b0 |
| Room hint for a hot spot (verb) | 0x46e490 |
| Room hint for a button | 0x46cc90 |
| `Game.17` area file, plain area selection (`CAreaSelect`: set up, result) | 0x4e2238, 0x46d960, 0x46dd20 |
| `Game.29` hours dial (`CTimeSelect`): call, set up, drawn | 0x4e250c, 0x4dd5d0, 0x4ddc70 |
| Hours dial: button drawn, clicked | 0x4ddae0, 0x4dd750 |
| Selection bars built, placed (`CNormalSelect`) | 0x4c5f50, 0x4c62a0 |
| Selection object: created (vtable user), bar sheet loaded, destroyed (`CNormalSelect`) | 0x4e6ff0, 0x4c3c40, 0x4c3b00 |
| Selection class vtable | 0x59992c |
| Selection opened: page 0 and page count | 0x4c45f0 |
| Selection bar drawn; previous and next arrow drawn | 0x4c6950; 0x4c6ae0, 0x4c6b60 |
| Selection hover redraw, hover per frame, click | 0x4c5d30, 0x4c4c20, 0x4c4ec0 |
| Selection: auto button toggles auto mode | 0x4c54d8 |
| Selection keys (up, down, left, right), secondary click, wheel, cancel | 0x4c5820, 0x4c59c0, 0x4c5b70, 0x4c5c30; 0x4c5670, 0x4c5750, 0x4c5330 |
| Selection keys: menu button points | 0x4c8d20 |
| Input loop shared by the selection classes | 0x44b340 |
| `Game.25` calendar written | 0x4e4ca0 |
| Bitmap fonts loaded | 0x4a4340 |
| Name with full-width characters drawn per character with a GDI font (`SimHei`, 3 weights from `lfHeight` 40): font class made, face chosen, text drawn | 0x448b30 and 0x449d50, 0x449210, 0x448c30 (in 0x4a6a00) |
| One glyph drawn with its outline | 0x4a44e0 |
| Message text laid out (words, `\n`, `\i`) | 0x4a6a00 |
| GDI text: font set made (three fonts: weight 400 at the cell height, 700 at 2 less, 900 at 4 less), one font made | 0x448b30 (flag choice at 0x448c7f), 0x449210 |
| GDI text: one glyph (`GetGlyphOutlineW` gray 8 levels, alpha = level x 255 / 64, placed by the ascent), outline, shadow and plain passes | 0x449900, 0x4492f0, 0x448c30 |
| GDI text: face chosen by the mode (SimHei for modes 0 to 2, else Arial Unicode MS; MS Gothic in the name entry) | 0x4489f0, 0x502c70, 0x4be2f1 |
| Wide test of a character (East Asian Width table) | 0x4ff790, 0x500dd0, table 0x5c8230 |
| Hint text drawer (wraps at the rectangle, centred in its height): room, flag list, search, save, calendar (size 20), extras (size 25) | 0x4dc970; callers 0x49366a, 0x4a0657, 0x4a2507, 0x4ce9c3, 0x4d822d, 0x472699 |
| Comment text drawer (wraps at the layer's edge, stops at its height): flag list body, save card comment (size 26) | 0x4dceb0; callers 0x4a0032, 0x4cb14c |
| Backlog hint (size 24, steps 26 and 13) | 0x4b4260 (call 0x4b3c26) |
| Name entry text (MS Gothic 40, flags 3), name field and grid rows | 0x45f720 via 0x4c02b0; 0x4c0120, 0x4c01a0; 0x4c0a24 to 0x4c0a79 |
| Save dialog comment field (size 20, flags 0, clipped to 440 x 24) | 0x4d1160 (call 0x4d1298) |
| Name plate: the hero's name drawn with GDI when a character is wide | 0x4a6a00 (call 0x4a6d59) |
| Line breaks before closing punctuation | 0x4a7150 |
| `Game.20` walking maps (`CCps`): sub commands | 0x493c20 |
| Walking maps: walker programs, hero steps, wall slides | 0x495c20, 0x496250, 0x4973f0 |
| Walking maps: input, way to the pointer, places reached | 0x496eb0, 0x4978f0, 0x4960a0 |
| Walking maps: drawn, path search | 0x497e20, 0x4983e0 |
| Walking maps: trail from the search, steps along it, end of a walk, frame wait | 0x498c50, 0x496c10, 0x4961f0, 0x499630 |
| Walking maps: the tick (sub 9) | 0x495d90 |
| Status plate (`CStatusPlate`): made, drawn, time text | 0x4d8410, 0x4d8a90, 0x4d9120 |
| Status plate shown, hidden (`Game.10` subs) | 0x4d8610, 0x4d87e0, 0x4e2bb0 |
| Menu button: made, opened, closed, hit, drawn | 0x4c7f40, 0x4c85a0, 0x4c8790, 0x4c8980, 0x4c89d0 |
| Menu buttons available, clicked on the maps | 0x4c8b70, 0x499ce0 |
| Game mode (`/Config/GameMode`): the getter (only the flag list button asks it), loaded into and saved from the settings object | 0x436140; 0x436330, 0x436e70 |
| Game mode read when drawn: status plate diamond, selection bar badges, walking view's label layer, jump page faces | 0x4d8a90, 0x4c6950, 0x497cb0, 0x4db560 |
| Game mode change noticed: room (menu buttons refreshed), walking panel (view and menu redrawn), jump page (hover reset, page set up again); their set-up reads it too | 0x46c030, 0x499840, 0x4d99a0; 0x46bf50, 0x499b10, 0x4d9890 |
| Settings page: click that sets the game mode, the reset to defaults (game mode 1) | 0x48fb40 |
| Flag list: button state, clicked, mode dispatch, manager run | 0x4c8b70, 0x499ce0, 0x4e8f40 and 0x4e9150, 0x4a0f30 |
| Flag list: class vtable; hover, click, drawn, plate, hint | 0x5953c8; 0x4a1080, 0x4a1180, 0x4a1950, 0x4a1cd0, 0x4a1ec0 |
| Flag calendar: class vtable; entry, run, hover, click | 0x595284; 0x49ce30, 0x49cf50, 0x49d1d0, 0x49d3b0 |
| Flag calendar: drawn, cell, wheel, scroll drag, balloon, hint | 0x49e2a0, 0x49e8f0, 0x49db20, 0x49ef90, 0x49f3b0, 0x4a00a0 |
| Flag list: event records built (all, then the 14 girls), jump | 0x475bb0; 0x475f60, 0x4772d0, 0x477e20, 0x478910, 0x479a10, 0x47b5d0, 0x47cb80, 0x47df70, 0x47e5f0, 0x47f3d0, 0x4805a0, 0x4816a0, 0x482a90, 0x483af0; 0x475db0 |
| Flag list: first-time notice (dialog 3), jump question (dialog 9) | 0x4ba070, 0x49af00 |
| Flag list jump: message window closed, script made current and queued (the new script object, then made the current one), main loop that catches the unwind (value 4 ends the pass and the next one runs the new script) | 0x459d70; 0x45c070 with 0x4ed420 and 0x4ed210; 0x4ed000 |
| Flag list: girl 4's conditional extra event (inside her builder) | 0x479a10 |
| Flag list: group sort and its comparator (girls 4, 10, 11); parts with a lock of their own (girl 4, girl 10) | 0x4849c0, 0x484f60; 0x47ab60, 0x47aee0, 0x481340 |
| Flag list: waiting event fitted to now, the walk there, minutes added | 0x484710, 0x4841b0, 0x484940 |
| `Game.50` to `Game.53` extras screens | 0x4e5ff0 |
| `Game.50` album: opened, drawn (grid, pictures), clicked | 0x473750, 0x474a50, 0x474530, 0x4738d0 |
| Album percentage, ending check | 0x475310, 0x4759c0 |
| Album picture tables (with the update archive, without), page counts | 0x58e900, 0x58ee28, 0x58edec, 0x58f314 |
| `Game.51` memory reel: tables read, opened, drawn, clicked, percentage | 0x4d1630, 0x4d1d50, 0x4d2df0 and 0x4d2950, 0x4d1ed0, 0x4d3770 |
| `Game.52` music mode: init, drawn, element drawn, clicked, cancelled | 0x4bb0e0, 0x4bb6d0, 0x4bc7b0, 0x4bbfc0, 0x4bc3f0 |
| `Game.53` comments page: class vtable, open, draw page, button draw, show message, click, cancel, flag table | 0x594aa0, 0x48d200, 0x48dca0, 0x48daa0, 0x48dde0, 0x48d550, 0x48d870, 0x59dc60 |
| Music mode: open, frame, play, stop, track list | 0x4bbc70, 0x4bbdf0, 0x4bcb40, 0x4bd1a0, 0x4bda00 |
| Music mode: volume drawn, dragged, disc buttons | 0x4bd580, 0x4bd2f0, 0x4bd8e0 and 0x4bddf0 |
| Music mode tables (discs, track names), track flags | 0x58f38c and 0x58f39c, 0x59dc70 to 0x59dd4c |
| Memory reel scene tables (with the update archive, without; 14 per girl), page counts | 0x58f770, 0x58f3b0, 0x58f734, 0x58f6f8 |
| `Anime` class calls (`CFuncAnime`), frame step, update | 0x454b00, 0x427180, 0x4270f0 |
| `Anime` cell drawn over the background (kind 3) | 0x426a00 |
| Speaker icon shown, taken away (`Game.10` 15, 16) | 0x4e2d11, 0x4e2e41 |
| `Game.23` file name in the game's language, `Game.10` 11 and 14 (message window back, put away) | 0x4e2020 (case 23), 0x4e2c7d with 0x4b5540, 0x4e2c89 |
| `Game.10` sub table (subs 10 to 30) | 0x4e2f18 with 0x4e2f3c |
| `Game.10` 10 (text on the message window wiped): sub table entry, routine it calls | 0x4e2c71, 0x4b4dd0 |
| `Game.33` pan over a tall picture: dispatcher case, handler | 0x4e26e9, 0x4e5350 |
| `Game.39` train object: dispatch, sub table, subs 0 (make) and 1 (take away), 2 and 3 (moves), 4 (park), 5 (background) | 0x4e6840, 0x4e6d08, 0x4e68ae and 0x4e691f, 0x4e693b and 0x4e6a4a, 0x4e6b4f, 0x4e6b73 |
| `Game.39` train moves: listener vtable, start, end, per-frame position steps; move record added, wait-to-the-end loop; picture object made | 0x595b4c, 0x4ba790, 0x4ba7e0, 0x4ba830; 0x4f93f0, 0x4fa300 with 0x4fa320; 0x453d60 |
| `Game.37` comment pop-up: dispatch case, made (layers 91 and 92, dimming, picture, button), class vtable | 0x4e2020 (case 37), 0x48ca70, 0x59497c |
| `Game.37` pop-up: button drawn by state, hover per frame, click, cancel; `comment.area` | 0x48cfd0, 0x48cde0, 0x48ce30, 0x48ceb0; data file |
| `Game.37` pop-up: modal loop and key ladder, click and cancel sounds | 0x451070, 0x451f60 and 0x452070 |
| `Game.31` petal intro: made and run, class vtable, run, start, per-frame steps, path spline; the two waits and the wipe/fade records (start, step, end, rule load); sprite draw; timer thread, its run of the sets (15 ms interval) and the draw and present; wait-to-the-end call with its skip flags, input flag test | 0x4e5c70, 0x59b0c0, 0x4df290, 0x4df730, 0x4df7d0, 0x4e0250; 0x4fa320, 0x4fa660, 0x4f9710, 0x4f9690; 0x4faec0, 0x4fb0f0, 0x4fb800, 0x4fb4d0, 0x4fb650; 0x4fd670; 0x4e9f60, 0x4296a0, 0x43a4d0; 0x4fa300, 0x4ee270 |
| `Game.30` notice dialog | 0x4ba070 |
| `Game.34` face, `Game.13` pictures, a picture laid in | 0x4e26f5, 0x4e3ae0, 0x48a510 |
| `Game.13` object made, faded out | 0x48a340, 0x4899b0 |
| `Game.27` mouse pointer, `Game.35` voice faces, `Game.36` character picker | 0x4ba9c0, 0x4e5df0, 0x48b610 |
| Voice faces (`CFaceVoice`): class vtable, per-frame update, finish, called from the message window | 0x595178; 0x49bc50; 0x49bc00, 0x49bd30; 0x4b71d2, 0x4b78ed |
| `Flag` class (`CFuncFlag`): vtable; subs 3, 7, 11 | 0x591e78; 0x456470, 0x456af0, 0x457170 |
| Map jump page: yabuki and school place tables (7 ints a row) | 0x58fdf0, 0x58fac0 |
| Map jump page: mode switch and its jump table, shared draw, set-up of the town, yabuki and the school (1F, 2F, 3F and 4F) | 0x4d9890, 0x4d997c, 0x4d9ce0, 0x4da4a0, 0x4da990, 0x4dacd0, 0x4daf90, 0x4db2a0 |
| Map jump face pin tables: town, yabuki and school | 0x5c7e18, 0x5c7ea8, 0x5c7ee8 |
| Name entry (`Game.18`): dispatch case, page class vtable and listener vtable | 0x4e5160, 0x599804, 0x5997f8 |
| Name page: made, open, per frame, cancel, pre-open (input method), destructor | 0x4be210, 0x4be620, 0x4be7d0, 0x4bf460, 0x4be510, 0x4bdfe0 |
| Name page: click handler, element drawn, all drawn, name text, caret, text placed | 0x4bed40, 0x4bfbc0, 0x4bffb0, 0x4c01a0, 0x4c0410, 0x4c02b0 |
| Name page: focus moves (up, down, left, right), next focus in a grid column | 0x4bf4c0, 0x4bf730, 0x4bf840, 0x4bfa60, 0x4c3420 |
| Name page: grid built (other mode), kana grid, kanji grid (unused) | 0x4c1ff0, 0x4c0550, 0x4c0ac0 |
| Name page: reserved-name check, typed character, paste | 0x4c25a0, 0x4c39a0, 0x4c3640 |
| Name string tables: default names, grid rows, reserved names, paste charset | 0x5960cc to 0x5960e4, 0x598cd8 to 0x598ef8, 0x598f0c to 0x59977c, 0x599790 |
| Notice dialog (`dialog2`) made | 0x4ba070 |
| `Game.30` notice: dispatch case, made (kind picks sheet, box, text line, button), button redraw by state, hover per frame, click | 0x4e2020 (case 30), 0x4ba070, 0x4ba460, 0x4ba3b0, 0x4ba3f0 |
| `Game.30` notice: class vtable, close (sound, state reset), modal loop and its key ladder, sound by id | 0x595a3c, 0x49b4d0, 0x450f30 and 0x451070, 0x451f60 |
| `:myname:` turned to a marker, marker replaced by the raw name | 0x4a52b0, 0x4a6a00 |
| `Game.5` name to the name plate | 0x4e20c8 |
| `Flag.5` (raw from file), `Flag.9` (raw to file) | 0x456800, 0x456e50 |
| Name field in the raw area | byte 18500 (0x4844), 100 bytes |
| Character picker: laid out, a card or button drawn, clicked, side button gray | 0x48c370, 0x48c020, 0x48b980, 0x48c790 |
| Save screen: set up, a card drawn, the newest quick and auto saves drawn | 0x4c8ea0, 0x4ca7e0, 0x4cb2c0 |
| Auto save writer, quick save writer | 0x4c45f0, 0x4ceb50 |
| Save card comment: wrapped (at 20 columns), drawn (size 26 font), part in the card draw | 0x4cb075, 0x4dceb0, 0x4cafbe to 0x4cb18a |
| Save comment dialog: class vtable, made, on open (loads `SAVENOTE.AREA`), redraw, per frame (caret, composition) | 0x599fb0, 0x4d0060, 0x4d0510, 0x4d1160, 0x4d05c0 |
| Save comment dialog: Enter, Backspace, arrows (up, down, left, right), typed character, paste | 0x4d0870, 0x4d0a00, 0x4d0ab0, 0x4d0b10, 0x4d0b70, 0x4d0bd0, 0x4d1470, 0x4d1380 |
| Modal page loop and its key ladder, wait for a key's release, cancel (sound, result -1), click and cancel sounds | 0x450f30 and 0x451070 (also 0x44b340), 0x451c20, 0x49b4d0, 0x451f60 and 0x452070 |
| Focus by area id (moves the pointer to the area), area entries of 20 bytes | 0x429b90 |
| Yes/no dialog: class vtable, Enter, arrows (up, down, right; left is 0x48cf70) | 0x595068, 0x49b3e0, 0x49b530, 0x49b570, 0x49b5c0 |
| One-button dialogs: arrows (up, down, left, right) | 0x48cf10, 0x48cf40, 0x48cf70, 0x48cfa0 |
| Input method composition drawn into a field, per character; text fonts | 0x449fe0, 0x44a990; 0x448b30, 0x449210 |
| Column width: truncate to columns, wide test, East Asian width table | 0x500230, 0x500dd0, 0x5c8230 |
| Save card digits: number, date made, day, time, money | 0x4cc1c0, 0x4cc3f0, 0x4cc670, 0x4cc800, 0x4cca40 |
| System menu side buttons and strip (`SystemParts`) | 0x4dbb30 |
| Yes/no dialog drawn | 0x49af00 |
| Backlog entry drawn (name and text layers, buttons) | 0x4711c0 |
| Backlog scroll thumb sized and placed | 0x471700, 0x471850 |
| Who is where: town, yabuki, school (rules block) | 0x4a8030, 0x4a85b0, 0x4a89a0 (block 0x4a7fa0 to 0x4b1220) |
| Map jump page drawn (town, yabuki, school) | 0x4db560 |
| Walking map place labels: label layer filled (sub 27, sub 32) | 0x4b12f0 |
| Walking view drawn, labels last when shown (called from 0x495ea0) | 0x497cb0 |
| Save a slot, load a slot, quick load | 0x4cf120, 0x4cfab0, 0x4cfa00 |
| Variable file (`FLAG<nnn>`) written, read | 0x455fe0, 0x454050 |
| Save store (`SaveData<nnn>`) written, read; `Save` class handler | 0x45ac60, 0x45ad80; 0x45a980 |
| Restart after a load: pages rebuilt | 0x4eded0 |
| Question that leaves a replayed scene | 0x4e85c0 |
