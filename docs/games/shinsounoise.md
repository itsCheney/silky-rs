# シンソウノイズ ～受信探偵の事件簿～

English | [简体中文](shinsounoise.zh-CN.md)

Azurite, 2016, Japanese. The runtime knows the game by `shinsounoise.exe` (or the no-DVD patch `shinsounoise_boot.exe`) in its folder: 1,869,824 bytes, version 1.0.0.0, linked 2016-12-27 03:42:07 UTC with Visual Studio 2013, SHA-256 `0f2abc62352f2121704b0386b29acb968be1b6221eea4c3732a21bed327f0276` (`shinsounoise_boot.exe`: `1aacb2730833e0bd0ce60a86b45565c9b8bfcbb020f3dc9cb3002211fdaf4c5d`). Engine profile: [engine-2017](../builds/engine-2017.md). Its own `Game` commands: [game-commands.md](../game-commands.md#シンソウノイズ-受信探偵の事件簿).

Support covers the title menu, story, the game's own settings screen, all four extras screens (with scene/ending replays and Cast Comment), all ten `Game.111` reasoning boards (including Chapters 6–7 with IME/word-slot input and keyboard arrow-key focus navigation), the phone call-log picker (`Game.113`), the title logo card (`Game.114`), the ending staff rolls (`Game.991`), modal screens (`Game.990`, `994`, `996`), BGM volume adjustment (`Game.15`), and stage effects (`Game.13.9`, `989`, `992`, `993`, `995`, `997`–`1002.0`, `1004`–`1009`). Full start-to-ending playthroughs across all routes, comparison against an original trace, and a few minor visual details remain.

## What works

- All scripts, images and archives decode.
- Title menu, drawn from `title__p.akb` (or `title_sinsou_p.akb` once all eight endings are marked in bytes 1002 to 1009): the logo, the six buttons along the bottom (start, continue, quick start, extras, settings, quit) and the extras page (CG, scene, music, ending list, back), with click areas from `title.area` and `title_omake.area`. The screen lies on white, as the script's `Sprite.3` fill makes it; the pictures over it (`TitleTrial_base.akb`, `title_sinsou_a/b.akb`) are transparent overlays.
- Story text, backgrounds, standing characters (`Game.13`), voice and music.
- Message window from `message_p.akb` (or `message_sinsou_p.akb` for inner voices, switched by `Game.10.6` and `10.7`): the window art at (0, 467) drawn at half opacity (the `/Config/MesWnd/Alpha` default of 50), with blue (0, 0, 127, from `/Config/MesWnd/Blue` 50) added to its pixels in the normal window and nothing added in the inner-voice window; the twelve bar buttons at (945 - 60 n, 669) with four states, the close cross at (1237, 506) and the animated click-wait mark at (1069, 606) (three frames waiting, four speaker frames while a voice plays). Button states and the click areas come from the executable and `mes_open.area`; the tooltip strings of the executable give each button's job (0 menu open/close, 1 settings, 2 skip all, 3 skip read, 4 auto, 5 backlog, 6 jump, 7 loop voice, 8 quick load, 9 quick save, 10 load screen, 11 save screen).
- Text and speaker name on 30-pixel cells (`Font.0(30, 30)`): the text box at (205, 537), lines 30 pixels apart; the name 47 pixels above the first line's baseline, on the same cells. Compared with a screenshot of the original: the name's ink rows 500 to 524 and the text's 547 to 569 agree to one pixel.
- The game's own settings screen (from the title menu's settings button or the window bar's gear button): two pages over `system_base.akb`, the config page from `config_cover.akb` and `config_p.akb` with the click areas of `config00.area`, and the sound page from `sound_cover.akb` and `sound_p.akb` with `config01.area`. The config page has the eight toggles, the three speed sliders, the message window colour and transparency bars (with the sample window), the effect speed, the eight confirmations and the six right-click choices; the sound page has the master, BGM, effects and voice rows, the ten characters, the inner voice and the click-stops-voice toggle. Along the bottom runs the system button bar of `system_button.akb` (gear, speaker, log, save, load, home, back, power) and the reset button of `config_p.akb`, with the "Information" plate and the help line of the control under the pointer. The settings are the runtime's own (`Settings`), whose defaults for this game are the program's: window colour 0, 0, 50 and transparency 50 of 100, text speed 50 of 100, skip speed 100 of 100, skip and auto off, auto save at choices, help balloons and a fixed window on, effects 90 of 100, voices at 100 and a click not cutting the voice. The message window draws with the chosen colour and opacity; the voice volumes go by character (`sn_a` to `sn_h`, `sn_v`, `sn_w` and `sn_i` for the inner voice).
- The runtime's save, load and backlog screens, and the auto save point (`Game.14`).
- `Game.12` picture calls, the CG and layer forms, and the seen bits of `12.13`.
- The four extras screens (`Game.30` to `Game.33`, `games/shinsounoise/omake.rs`), drawn from `cgmode_b/p`, `scenemode_b`, `scenemode_p`, `musicmode_*`, `ending_list_b/p` and the click areas of their `.AREA` files: CG mode (7 pages of 12 groups from the executable's group table at `0x5a4490`, the `CCGView` variation grid, the full-size viewer stacking event difference layers with pure green keyed out, and the seen/total count and completion-rate digits), scene mode (3 pages of 4 scenes, unlock bytes `3101..3112`, animated `scene_thumb*.akb` previews on hover), music mode (39 tracks in `SOUNDMODE.AREA`, heard bytes `3050 + track`, previewing a selected track once with the headphones button and adjusting the music volume), and the ending list (8 cards gated by bytes `1003, 1002, 1004..1009`). Tab switches stay inside the screen (unlocked by bytes `3002 + tab`) and keep `g[19]` up to date; leaving answers `-1`, a scene or ending cell answers its index so `OMAKE.MES` runs `scmode.mes`/`endmode.mes` into `S_scene_*.mes`, and the script returns to the same mode afterwards. Compared with screenshots of the original taken on Windows; scripts, screen return and replay round-trips covered by tests.
- Cast Comment (`CCastComment`, `omake.rs`) opens from the ending list once all eight endings are unlocked: drawn from `cast_comment_b.akb` / `cast_comment_p.akb` with click areas from `CASTCOMMENT.AREA`, clicking a card plays its voice line (`sn_bz.ogg`, `sn_az.ogg`, etc.), drags adjust voice volume, Escape stops playback first then closes back to the ending list, the header plate closes back to the ending list, and the back arrow leaves extras.
- `Game.111` (`CReasoning01` to `CReasoning10`): All ten chapters (`reasoning.rs` and `reasoning_data.rs`) are implemented from the executable, including node grids (`GRID_A`, `GRID_B`, `GRID_C`), unlock/solved flags, single-choice / two-group radio / multi-select / suspect-and-reason panels, right-side floor-plan and scrollable reference card views, Chapters 6 and 7 (`CReasoning06` and `CReasoning07`) question-collection boards with word-slot ordering, `winit` IME / keyboard free-text input (20 Shift-JIS byte limit), keyboard arrow-key focus navigation and Enter activation, diagram flip, phone/hint cards, and VM global outputs (`g[13]`, `g[15]`, `g[16]`, `g[17]`, `g[21]`). `Game.113` (the `CPhoneSelect` phone call-log picker) and `Game.114` (the `CLogo` title logo card after the OP movie) are implemented (`phone.rs`, `logo.rs`).
- Character calls `13.5` and `13.6` (main face and second overlay layer, composited in that order), motions `13.7`, `13.8`, `13.10`, `13.11`, depth/layer priority `13.9`, and alpha creation `13.12`.
- Stage and visual effects (`commands.rs`, `effects.rs`, all skipped when `/Config/SceneSkip` is 1): BGM volume adjustment/restore `Game.15`, full-screen colour tint/dim `Game.989`, masked layer-3 crossfade `Game.992`, vertical screen shake `Game.993`, 2× zoom horizontal pan and fade-out `Game.995`, movement table cut-in panel `Game.997`, 2× zoom horizontal pan with fade `Game.998`, tall CG scroll `Game.999`, item cut-in panel `Game.1000`, sketch-in sequence lifecycle `Game.1001`, 180-frame whiteout `Game.1002.0`, layer-6 slide/rule-19 wipe with 1.2× impact flash `Game.1004`, 1.2× zoom white flash `Game.1005`, looping breath sprite animations `Game.1006`, voice-synced `.vo` pictures `Game.1007`, background/screen effect slots `0..=7` `Game.1008`, and skip-state query `Game.1009`.
- Ending staff rolls and modal overlays: all 8 ending staff rolls `Game.991` (`staff.rs`, including ending 6 extra scroll layers, outro logo fade, `g[55]` skip lock, and cut flag return), chapter eyecatch `Game.990` (`eyecatch.rs`), tabbed ability list `Game.994` (`ability.rs`, mode 0: 14 tabs/15 pages, mode 1: 15 tabs/16 pages), and key-hit wait prompt `Game.996` (`eyecatch.rs`).
- Message window bottom shadow strip (`message_p.akb` `(0, 551, 50, 45)` tiled at `y = 675..720`), 9-slice tooltip balloons with downward pointer tail when `tooltips` is enabled, and vertical dragging within `0..=467` when `fixed_window` is off (the close cross and wait mark move with the window; the bottom bar stays fixed).
- Sound page 清川ひかり row unlock (`byte 1000`) and volume bar preview playback (`sinsou_01.wav`, `seg_001.ogg`, `sn_*9999.ogg`).
- No engine call is left undone across the first 21 scripts (`s01-01` to `s01-21` via `silky-run snap`), all reasoning chapter scripts (`S01-21`, `S02-17`, `S03-25`, `S04-19`, `S05-29`, `S06-10`, `S06-13`, `S06-20`), or the ending scripts (`S07-22`, `S_SCENE_E01`) in the automated end-to-end test.

## Not done yet

- Full start-to-ending playthroughs of every route (beyond the individual chapter and ending script runs above) and comparison against a trace of the original.
- Engine-internal / init / unused helpers accepted as no-ops: `Game.1003`, `Game.1010` (writes zero-filled init file), `Game.1011` (`CFuncSelect`, unused in scripts).
- `Game.1001` (`CSketchIn01`–`06`) tracks its lifecycle cleanly without drawing the intermediate panel artwork.
- On the settings screen the sample window's ground is a flat light blue (measured 151, 238, 241 in the original; the picture it comes from was not found) and the help line is lettered with the runtime's font (the original's is a pixel smaller).

## Where things are in the executable

Addresses in `shinsounoise_boot.exe` (image base 0x400000). The code does not name them.

| What | Address |
| --- | --- |
| `Game` command dispatch | 0x4b4b70 |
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
| `Game.1002.0` whiteout | 0x4b7660, 0x4b3330 |
| `Game.1004` layer-6 slide/wipe + 1.2× impact flash | 0x4b7710, 0x4568a0, 0x456c50 |
| `Game.1005` 1.2× zoom white flash | 0x4b79c0 |
| `Game.1006` `.brt` breath animations | 0x4b77d0, 0x445cd0..0x446490 |
| `Game.1007` voice-synced `.vo` pictures | 0x4b7d40, 0x459dc0 |
| `Game.1008` background/screen effects (`CBG9300`, `CWhiteNoize`, `CBlackOut`, `CEV1301`, `CBG9500`, `CMoveImage`) | 0x4b7e30 |
| `Game.1009` skip-state query | 0x4b8b60 |
| `Game.1010` zero-filled init file, `Game.1011` `CFuncSelect` | 0x4b8c50, 0x4b8e10 |
