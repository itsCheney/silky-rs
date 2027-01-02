# シンソウノイズ ～受信探偵の事件簿～

English | [简体中文](shinsounoise.zh-CN.md)

Azurite, 2016, Japanese. The runtime knows the game by `shinsounoise.exe` (or the no-DVD patch `shinsounoise_boot.exe`) in its folder: 1,869,824 bytes, version 1.0.0.0, linked 2016-12-27 03:42:07 UTC with Visual Studio 2013, SHA-256 `0f2abc62352f2121704b0386b29acb968be1b6221eea4c3732a21bed327f0276` (`shinsounoise_boot.exe`: `1aacb2730833e0bd0ce60a86b45565c9b8bfcbb020f3dc9cb3002211fdaf4c5d`). Engine profile: [engine-2017](../builds/README.md#engine-2017). Its own `Game` commands: [game-commands.md](../game-commands.md#シンソウノイズ-受信探偵の事件簿).

The scripts with letter scenes, sketch panels and board animations run headless with no engine call left unreported or undone; full routes from start to ending have not been played through.

## What works

What a bullet does not call compared has not been compared with the original.

- All scripts, images and archives decode.
- Title menu with its waving picture, bubbles and fades, and the extras page.
- Story text, backgrounds, standing characters, voice and music.
- Message window for speech and inner voices, with its twelve buttons, tooltips and dragging. Text and name placement compared with a screenshot (to 1 px).
- The game's own settings screen (config and sound pages), from the title menu or the window's gear button.
- The game's own save and load pages (manual, quick and auto), yes/no boxes with the save memo, backlog (full screen and window view) and choice screen with pages: read from the program.
- Keys, wheel, right click, jump, replay exit and the window menu: read from the program.
- Interface sounds, volume curve, looping sounds, held Ctrl and Shift: read from the program.
- Extras: CG mode, scene mode, music mode, ending list, with scene and ending replays. Compared with screenshots of the original on Windows.
- Cast Comment, opened from the ending list once all eight endings are unlocked.
- All ten reasoning boards (`Game.111`), with IME input in chapters 6 and 7 and arrow-key focus: read from the program.
- Reasoning board animations (`Game.111.10` to `14`), letter scenes (`Game.960`), sketch-in panels (`Game.1001`) and stopping a breath animation (`Game.1006.10`): read from the program.
- Phone call-log picker (`Game.113`) and title logo card (`Game.114`).
- Full-screen narration lines (`Game.1003`), the phone on the message window and the inner-voice window transition (`Game.10.7` to `10.9`): read from the program.
- Ending staff rolls, chapter eyecatch, ability list and key-hit prompt (`Game.990`, `991`, `994`, `996`).
- Music volume (`Game.15`), character motions and stage effects (`Game.13`, `989` to `1009`): read from the program.

## Notes

- The title menu uses `title__p.akb`, or `title_sinsou_p.akb` once all eight endings are marked (bytes 1002 to 1009). It lies on white (the script's `Sprite.3` fill); `TitleTrial_base.akb` and `title_sinsou_a/b.akb` are transparent overlays.
- Message window: `message_p.akb`, or `message_sinsou_p.akb` for inner voices. It is drawn at half opacity (`/Config/MesWnd/Alpha` 50) with blue (`/Config/MesWnd/Blue` 50) added in the normal window only. Click areas are in `mes_open.area`; the executable's tooltips name the buttons.
- Settings are the runtime's `Settings`, with this program's defaults. Voice volume goes by character (`sn_a` to `sn_h`, `sn_v`, `sn_w`, and `sn_i` for the inner voice). The 清川ひかり row of the sound page opens with byte 1000.
- Extras unlocks: tabs by bytes 3002 plus the tab; scenes 3101 to 3112; music 3050 plus the track (39 tracks); ending cards by bytes 1003, 1002, 1004 to 1009. The CG viewer keys pure green out of event difference layers. The current tab is kept in `g[19]`.
- A load starts the effects that stay up again (tint, breath animations, the looping screen effect, the item and table panels) from the notes the scripts keep in the `Save` store, as the library script does in the original. The original slides the two panels in again; the runtime puts them up at once. Read from the scripts, not compared.
- The reasoning boards write `g[13]`, `g[15]`, `g[16]`, `g[17]` and `g[21]`. Free text is limited to 20 Shift-JIS bytes. A board stays up under the messages, behind the characters, as it was when its input ended. The small portrait (`Game.13.9` side 38) goes over the message window's panel and under its text.

## Not done yet

- Full start-to-ending playthroughs of every route, and comparison with a trace of the original.
- Nothing added from reading the program (the screens and effects above) has been looked at beside the original.
- Moving `.mov` backgrounds are shown as stills.
- Window menu: the settings dialogs are greyed. The message bar folds without its animation.
- The effect speed setting does not reach the movie crossfade, and the CG viewer has no scrolling pictures.
- Arrow keys on the boards of chapters 6 and 7 have not been checked against the program.
- `Game.1010` (writes a zero-filled init file) and `Game.1011` (`CFuncSelect`, unused by the scripts) do nothing.
- Settings screen: the sample window's ground is a flat colour (151, 238, 241, measured; its source picture was not found), and the help line uses the runtime's font (the original's is a pixel smaller).
- A few minor visual details.

## Where things are in the executable

Addresses in `shinsounoise_boot.exe` (image base 0x400000). The code does not name them.

| What | Address |
| --- | --- |
| `Game` command dispatch | 0x4b4250 |
| Save and load pages, slot clicks | 0x498cf0 to 0x49af80 |
| Quick save, auto save, auto save point | 0x49cbd0, 0x49cd70, 0x4b51a0 |
| Backlog: full screen, window view | 0x43e640 to 0x43fef0, 0x441030 to 0x442e20 |
| Interface sounds (OK, cancel) | 0x4ce7a0, 0x4ce8a0, 0x4ba9f0, 0x4baa20 |
| Volume attenuation (music, effects, voice) | 0x4baa50, 0x4baaf0, 0x4bac30 |
| Looping sounds | 0x4328f0 |
| Held keys asked by scripts | 0x4bd7e0 |
| Title animation (`CTitleAnm`), logo card | 0x4b1a70, 0x4b1c30, 0x4b1de0, 0x45f780, 0x45faf0 |
| Full-screen narration (`CMesFadeSprite`) | 0x4632f0, 0x463860, 0x4631e0 |
| Phone on the message window | 0x463f50, 0x4676f0, 0x467850 |
| Inner-voice window transition | 0x464d60, 0x467d10, 0x468180 |
| `Game.13.10`, `13.11` moves; character slots | 0x452a10, 0x451a70, 0x451e90 |
| CG viewer clicks, music room right click | 0x44e750, 0x4699d0 |
| `Game.13` characters | 0x4b4b70 |
| `Game.10` window modes | 0x4b4620 |
| `Game.110` title menu: run, construct, click, draw | 0x4b5300, 0x4b0350, 0x4b0ab0, 0x4b0fd0 |
| Title layout: area tables, page switch | 0x4b09f0, 0x4b0a70 |
| `CConfig`: load assets, draw, click, drag a speed slider, drag a colour bar | 0x4531c0, 0x4556c0, 0x454560, 0x454080, 0x453c70 |
| `CSoundConfig`: load assets, draw, click, drag a channel, character or inner-voice bar | 0x4a83c0, 0x4ab670, 0x4aa250, 0x4a8ee0, 0x4a92e0, 0x4a9600 |
| Settings reset: config, sound | 0x4bc130, 0x4bc210 |
| System button icons and states | 0x4afef0, 0x4afdb0 |
| `Game.30` to `Game.33` wrappers (mode 0 to 3) | 0x4b434c to 0x4b4383 |
| Shared extras screen loop (tab switching, back `-1`, tab codes 0x100 to 0x103) | 0x4b9500 |
| CG group table: 80 records of 16 bytes `{first, count, akb, items}`, sentinel `first == -1` | 0x5a4490 |
| Scene unlock byte table (`3101` to `3112`) | 0x5a49a0 |
| Message window tooltips: text, measure/draw balloon, bottom shadow strip | 0x460850, 0x461a30, 0x461b10, 0x4601d0 |
| Message window drag and position save | 0x465820, 0x461270 |
| Sound page preview playback and 清川ひかり unlock (`byte 1000`) | 0x4a8c30, 0x4ab670 |
| `Game.111` reasoning board dispatch (`CReasoning01`..`10`) | 0x4b5430 |
| `Game.111.10` to `14`, marker loop | 0x475410, 0x475a50, 0x475e30, 0x475150, 0x487d00, 0x4745b0 |
| `CReasoning` base: init, click, button draw, panels | 0x46f8c0, 0x471410, 0x471a10, 0x471c80, 0x472130, 0x472700 |
| `CReasoning01`: init, load, draw, click, Q2/Q4, text tables | 0x474980, 0x474a50, 0x474c20, 0x476150, 0x477380, 0x477670, 0x4783b0 |
| `CReasoning02`: load, draw, click, done, text helper/tables | 0x478570, 0x4786a0, 0x478be0, 0x47abb0, 0x47af10, 0x5a4a60 |
| `CReasoning03`: load, draw, click, done, text helper/tables | 0x47b0d0, 0x47b200, 0x47ba20, 0x47d840, 0x47dcb0, 0x5ac770 |
| `CReasoning04`: load, draw, click, done, text helper/tables | 0x47df20, 0x47e050, 0x47e890, 0x482110, 0x482690, 0x5ac890 |
| `CReasoning05`: load, draw, click, done, text helper/tables | 0x482920, 0x482ac0, 0x483090, 0x4859f0, 0x485eb0, 0x5aca10 |
| `CReasoning06`: ctor, load, click, arrow keys, answer check, page, word slots, layout | 0x485f50, 0x486180, 0x4868b0, 0x487260..0x487750, 0x487960, 0x487d00, 0x488390, 0x488fc0 |
| `CReasoning07`: ctor, click, arrow keys, answer check, page, phone/hint cards, layout | 0x48a660, 0x48a910, 0x48b470..0x48bb00, 0x48bd90, 0x48c2f0, 0x48cde0, 0x48d340, 0x48d970 |
| `CReasoning08`: load, draw, click, done, text tables | 0x48f000, 0x48f0a0, 0x48f540, 0x491340, 0x5acbd0 |
| `CReasoning09`: load, draw, click, done, text tables | 0x4917b0, 0x491850, 0x492130, 0x494800, 0x5acc80 |
| `CReasoning10`: load, draw, click, done, text helper/tables | 0x4917b0, 0x494ee0, 0x495510, 0x497b10, 0x498110, 0x5acd60 |
| `Game.15` BGM volume adjustment helper | 0x4b5250, 0x468470 |
| `Game.960` letters: handler, `CLetter` setup, line, update, fade in, fade out, clear; `CLetterWait` start, update | 0x4b8ee0, 0x45e2f0, 0x45e830, 0x45ee00, 0x45e4c0, 0x45e650, 0x45eac0, 0x45f1e0, 0x45f320 |
| `Game.989` full-screen colour tint/dim overlay | 0x4b5b50, 0x445700, 0x4457c0 |
| `Game.990` chapter eyecatch (`CCatch`) | 0x4b5c90, 0x448830..0x449240 |
| `Game.991` ending staff rolls & table (8 entries) | 0x4b5db0, 0x4aca60..0x4ae8a0, 0x5acff0 |
| `Game.992` masked layer-3 crossfade | 0x4b5fa0, 0x458ea0..0x459500 |
| `Game.993` vertical screen shake | 0x4b6010, 0x49fad0 |
| `Game.994` ability list (`CAbilityList`) & page table | 0x4b6260, 0x43c0f0..0x43cfc0, 0x554a08 |
| `Game.995` 2× zoom horizontal pan | 0x4b6380 |
| `Game.996` key-hit wait (`CKeyHit`) | 0x4b66e0, 0x45e070..0x45e4c0 |
| `Game.997` movement table cut-in panel | 0x4b67d0, 0x45d890..0x45dca0 |
| `Game.998` 2× zoom horizontal pan with fade | 0x4b6960 |
| `Game.999` tall CG scroll | 0x4b6d30 |
| `Game.1000` item cut-in panel | 0x4b70c0, 0x45d360..0x45d690 |
| `Game.1001` sketch-in panels (`CSketchIn01`–`06`) | 0x4b7220 |
| `CSketchIn01` to `06` vtables | 0x55dc04, 0x55dc40, 0x55dc7c, 0x55dcb8, 0x55dcf4, 0x55dd30 |
| `Game.1002.0` whiteout | 0x4b7660, 0x4b3330 |
| `Game.1004` layer-6 slide/wipe + 1.2× impact flash | 0x4b7710, 0x4568a0, 0x456c50 |
| `Game.1005` 1.2× zoom white flash | 0x4b79c0 |
| `Game.1006` `.brt` breath animations | 0x4b77d0, 0x445cd0..0x446490 |
| Stop at the next marker (`1006.10`) | 0x4e7800, 0x4e9680 |
| `Game.1007` voice-synced `.vo` pictures | 0x4b7d40, 0x459dc0 |
| `Game.1008` background/screen effects (`CBG9300`, `CWhiteNoize`, `CBlackOut`, `CEV1301`, `CBG9500`, `CMoveImage`) | 0x4b7e30 |
| `Game.1009` skip-state query | 0x4b8b60 |
| `Game.1010` zero-filled init file, `Game.1011` `CFuncSelect` | 0x4b8c50, 0x4b8e10 |
