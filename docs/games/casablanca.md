# 景の海のアペイリア ～カサブランカの騎士～

English | [简体中文](casablanca.zh-CN.md)

The fan disc of 景の海のアペイリア, Japanese build (SILKY'S PLUS WASABI, 2017). The runtime knows it by `casablanca.exe`: version 1.0.0.0, linked 2017-12-10, SHA-256 `4865b23597087c03a4dd7017ced9e5c48e8d4479c923705cd41bd91b4246d716`. Engine profile: [engine-2017](../builds/README.md#engine-2017). `Game` commands: [game-commands.md](../game-commands.md#景の海のアペイリア).

It runs on the Apeiria module: 4049 of its 4643 functions match `apeiria.exe`, 3959 identically. The [Apeiria page](apeiria.md) applies; this page lists what differs. Headless, `silky-run snap --path 0,1` plays both routes and the last chapter to the ending and back to the title, with every engine and `Game` call carried out.

## What works

- Whole story: engine calls compared with the original (15,103 lines to the title) and the first line's frame compared.
- Effects, mostly wipes through rule pictures where Apeiria fades: compared frame by frame at eight places.
- αMAIL opening: compared frame by frame.
- Choices, screen shake and character slides: as in Apeiria (read from `apeiria.exe`, assumed the same here).
- Extras, with this disc's pages and tables: read from the program.
- `HEffect` channels and volume: read.
- Staff roll, 105 s, and cutting it short: read; cutting compared.
- Settings, sound, save, load, backlog and their dialogs, with this disc's characters: read from the program, run headless, not compared on screen.

## Notes

### Scripts and tracing

- Scripts: `FD0101` to `FD4102`, `FD_SCENE_01` to `FD_SCENE_14`, `MAIN`, `START`, `OMAKE`, `SCMODE`, `FLAGINI`. They carry debug line markers, and a message's text is pushed before the marker preceding its call; the VM keeps it for the next engine call.
- The story returns to a mail choice after each route; once both are read it goes to the last chapter.
- To compare traces, run `silky-run snap --path 0,1 --xml /Config/Movie/Play=0` (the Wine configuration had movies off). Expected differences: the title's random first sound, and name and voice calls repeated after `MesWnd.3`. The original reruns the backlog record to measure the line, unless scene skip is on and the line was read; the runtime runs the calls once.
- `/Config/Movie/Play` defaults to 1. The original needs its configuration file (a copy of `FileInfo.xml` with `<Config>` added, under `Save/`): without it, it crashes before the title. That the installer puts it there is inferred from the files.

### Differences from Apeiria

- `Game.1005` does nothing with scene skip on.
- Wipes instead of fade-ins: attack kinds 1 to 5, 13 and 15; spell subs 4 and 9; `Game.1001` subs 1, 3, 14, 15 and 20.
- Sprite wipes have a soft edge 255 rule levels wide; the runtime's other wipes keep 32.
- `Game.998`: kind 18 is a pillar of fire; kind 14 takes 0 (all ten pictures), 1 (first five) or 2 (last five); subs above 4 do nothing.
- `Game.13` sub 12 gives an opacity only to a new character; the same character in the slot keeps its own. "Same" means the number from the name's first four characters (`ch01` to `ch07`, `ch09`, `ch10`; all other names count as one).
- `Game.10` sub 14: start-up, nothing to do.
- `Game.994` sub 4 wipes the new picture in through rule 1 over 24 frames. The story scripts only close and drop the board at start-up.
- `Game.991` is never shown: the disc has no slide pictures and only calls sub 1.
- `Game.992` counts cells from 1: column (v - 1) / 100, row (v - 1) % 100.
- CG mode: the entries are in table order and a picture's seen bit is not always its row (two inserted pictures of the `cg_ev1209.akb` entry use bits 241 and 242). Backgrounds named `cg...` are tracked too.
- Scene mode: scenes play `FD_SCENE_NN.MES`, seen bytes 3101 to 3114. Music mode's heard bytes are not in row order.
- Up from the next arrow of the CG screen goes nowhere, as in the original.

### System screens

- The program draws them with the same code as `apeiria.exe`, and the area files lay them out the same way. The [Apeiria page](apeiria.md#settings-sound-save-load-and-backlog) applies.
- The sound page has ten characters: アペイリア, 桐島　三羽, 東　ましろ, 一　久遠, 竜宮沙羅, 正円七海, 桐原　零一, ドクター, then other men and other women.
- Voice files are `apf_...`, so the speaker's letter is the fifth: `a b c d h k z f`, `r` or `t` for other men, `s` or `p` for other women. The slider samples are `ap_...` files, which that letter puts under no character's volume.

### Sound

- `HEffect` (class 17) is a second set of effect channels with the sub commands of `Effect`, and its own volume (`/Config/HEffect/Volume`, default 90), which nothing sets.
- Every bus: attenuation `-5000 + 5000 * (bus / 100) * (master / 100)` in 1/100 dB, silent when the bus or `/Config/Sound/Enable` is off. The runtime uses this for `casablanca.exe` and `apeiria.exe`; other games map volume linearly. No movie volume with this formula was found.

### Staff roll (`Game.990`)

- Order: `ending.akb`, pages `staff00` and `staff05`, the `staff.akb` strip rising, `staff03`, `bcg99`. Timed in milliseconds; the runtime rounds each time to 16 ms frames.
- Escape, Delete, keypad 0 or secondary click cut it only while global 55 bit 11 is set; primary click, Enter, Space and skip do nothing. It answers 0 when it ran out, 1 when cut; on 1 the script draws the last screen itself (compared).
- While a scene replays, right click or Escape at a message or a selection (`h[69]` = 1), or at a message with `h[55]` = 1, asks whether to return to the scene list. Read from the program.

## Not done yet

- The system screens were not compared on screen with the original, and what the [Apeiria page](apeiria.md#not-done-yet) lists for its screens holds here too.

## Where things are in the executable

Addresses in `casablanca.exe` of the build above (image base 0x400000). The code itself does not name them.

| What | Address |
| --- | --- |
| `Game` command dispatch | 0x48d7d0 |
| `Game.13` sub 12: handler, put up a character, assign into the slot (skips the alpha for the same character), character number from the name | 0x48e2e0 (case at 0x48e7fe), 0x44c7e0, 0x44b4e0, 0x44e0a0 |
| Attacks: dispatch by kind; kind 18 builder | 0x435d50; 0x43a0c0 |
| Spells (`Game.1002`) builders for subs 0, 1, 3, 9 | 0x48aa90, 0x48b100, 0x48b9e0, 0x48c4f0 |
| Zoom flash (`Game.1005`) | 0x4912e0 |
| Conclusions list (`Game.992`) | 0x455170 |
| Deduction board (`Game.994`): handler, open (sub 2), close (sub 3), new picture (sub 4), marker (sub 5) | 0x48f6a0, 0x4557d0, 0x455a50, 0x455ce0, 0x455fa0 |
| `Game.991`: handler, wipe in (sub 3) | 0x48ee70, 0x486740 |
| Message window line set-up; replay of the backlog record; character count while measuring | 0x466120; 0x4b9410; 0x4b9560 |
| Notes and explanation screen (`Game.996`) | 0x48f910 |
| Screen effects (`Game.1001`) subs 1, 3, 14, 15, 20 | 0x482b10, 0x4831b0, 0x4852d0, 0x4854e0, 0x485f80 |
| Ending picture preload (`ending.akb`, `staff*.akb`, `bcg99.akb`) | 0x480c50 |
| Message window: close (`MesWnd.2(0)`), ring fold | 0x465a40; 0x4627e0 |
| Message window: show, ring unfold, the message start that shows it, `MesWnd.2(1)` | 0x465570, 0x465640; 0x4622b0; 0x466120; 0x4b7970 |
| Movie: DirectShow graph built, the `Movie.3` wait, the input ids that cut it | 0x42bdb0; 0x4ad8b0, 0x497e00 |
| Staff roll (`Game.990`): case in the dispatch, handler | 0x48d8f4, 0x492160 |
| Staff roll panel: constructor, vtable, start, stop and tear-down | 0x480a80, 0x530100, 0x480f10, 0x480e80, 0x480e20 |
| Staff roll: timer thread, update (105,000 ms limit at 0x481114), pages for the time, ending picture for the time, cancel test (bit 11 of global 55) | 0x481040, 0x4810f0, 0x481190, 0x4812f0, 0x480ff0 |
| Staff roll: page times, ending picture times, strip times | 0x561518, 0x561468, 0x561510 |
| Panel loop: input ids to cancel (1, 0x52, 0xd3, 0x201) | 0x4a8780 (slots 0x24, 0x28, 0x64 of the vtable at 0x530100) |
| Panel result record: copy, push | 0x4722f0, 0x4589c0 |
| Configuration: get by path (missing node gives the default), set by path (faults on an empty tree at 0x4cb1be), load of the file, load and save of the configuration object | 0x4ca8e0, 0x4caea0, 0x4ca3d0, 0x496800, 0x496c30 |
| Panel loop (shared with the extras) | 0x4a8780 |
| αMAIL (`Game.1012`): handler (jump table 0x492df8), subs 0, 1, 2, 3, 4 | 0x492bc0, 0x479d20, 0x479720, 0x4799d0, 0x47a210, 0x47a560 |
| αMAIL light specks: set up, step, first specks, start again | 0x47ba10, 0x47bc10, 0x47bd20, 0x47bf10 |
| Sprite wipe: start (flag 0x100), set up of the steps, step of the rule mask (vtable 0x5332d8) | 0x4c4020, 0x4c3190, 0x4c3880 |
| `HEffect` (class 17): build at 0x49fcdc, methods, channel list; `Effect`: build, methods, channel list | 0x49fcdc, 0x52b758, 0x4ae9c0; 0x49fca3, 0x52ea14, 0x4ae700 |
| Sound object: sub command switch (jump table 0x4add34) | 0x4adc70 |
| Effect volume; `HEffect` volume | 0x495050; 0x4950f0 |
| Character number from a name | 0x44e0a0 |
| Settings page, sound page, its toggle and bar places | 0x450960, 0x47f000, 0x535000.. |
| Sound page samples | 0x47cc50 |
| Speaker's letter of a voice file to character; default voice volumes | 0x495be0; 0x496560 |
| Chorus voice lines | 0x495ac0 |
| Extras (`Game.30` to `Game.32`) | 0x492280 |
| Mode open test (bytes 3002 to 3004) | 0x4706f0 |
| CG mode: page, buttons | 0x4469c0, 0x446650 |
| CG mode: open (first page) | 0x445cb0 |
| CG tracker (`Game.12` background), seen check, set by number | 0x447a40, 0x447820, 0x447cd0 |
| CG entries, pictures (and the copy the seen check reads) | 0x55cc70, 0x55cf30 (0x55f180) |
| CG entry grid: page, picture, next, previous | 0x449bb0, 0x44a3b0, 0x44a690, 0x44a9a0 |
| CG, scene and music completion | 0x470760, 0x470910, 0x4709e0 |
| Scene mode: open, buttons, page, slide show | 0x45a920, 0x45abe0, 0x45b310, 0x45b5e0, 0x45bc60 |
| Scene page table, slide show lengths | 0x5613d0, 0x52b9f0 |
| Music mode: play, list, scroll bar, volume, open | 0x46bcf0, 0x46c560, 0x46ca70, 0x46c270, 0x46b024 |
| Music track names, extras music name | 0x52ec74.., 0x52edf0 |
| Extras arrow keys: CG mode, CG entry grid, scene mode, music mode | 0x4462f0.., 0x449490.., 0x45afb0.., 0x46b770.. |
| Extras fade in, fade out; key loop | 0x4a44e0, 0x4a46b0; 0x4a8780 |
| `/Config/Movie/Play` readers (movie object) and the configuration object's load and save of it | 0x42c1e3, 0x42c306, 0x42c509, 0x496b02, 0x496eb4 |
| First-run configuration defaults (window colour and alpha onwards) | 0x496a0b |
| Line set-up reads `/Config/SceneSkip` (string at 0x5308f8) | 0x466164 |
| Volumes: Music, Effect, HEffect, Voice; extra Voice check | 0x494fb0, 0x495050, 0x4950f0, 0x495190; 0x495270 |
| Volume constants 100.0 and -5000.0 | 0x534d58, 0x534e1c |
| `/Config/Sound/Enable`; `/Config/HEffect/Error`, `Enable`, `Volume` strings | 0x530690; 0x53074c, 0x530764, 0x53077c |
| Method stubs for the volume: `HEffect`, `Effect` | 0x4aec50, 0x4ae990 |
| Staff roll: strip end time, 105,000 ms check, cancel slot of the vtable | 0x561514, 0x481114, 0x530180 |
| Deduction board new picture: rule wipe | 0x455e47 |
