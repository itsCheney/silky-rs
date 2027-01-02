# 言の葉舞い散る夏の風鈴

English | [简体中文](kotonatsu.zh-CN.md)

Japanese build, 2018 (シルキーズプラス), known by `kotonatsu.exe`. Its program is nearly the same code as [景の海のアペイリア](apeiria.md)'s, so it runs on the Apeiria module; this page lists what differs. Engine profile: [engine-2017](../builds/README.md#engine-2017). `Game` commands: [game-commands.md](../game-commands.md#言の葉舞い散る夏の風鈴). The whole game plays.

| Copy | Version | Linked (UTC) | Size | SHA-256 |
| --- | --- | --- | --- | --- |
| Package disc | 1.0.0.0 | 2018-12-09 23:04:52 | 1,913,344 | `f573c3ad5ac4e9424b7cd993e40f67b7ad7346acaa5f7bd8b22cba352e749247` |
| Official update 1.0.1.0 | 1.0.1.0 | 2018-12-11 04:48:07 | 1,912,320 | `16ceb65bcb5e04f63d9d9f83a79234a25c4aab7c6f15b6394db7f2670c7a4cfc` |

Both use linker 12.0 (Visual Studio 2013). Addresses and comparisons are those of 1.0.1.0.

## What works

- Message window, name plate, portrait, choices and title menu (おまけ list, 夏の卒業式 entry, falling leaves): compared by screenshots.
- Settings, sound, save, load and backlog, by [Apeiria's code](apeiria.md#settings-sound-save-load-and-backlog): compared. BGM starts at 75 %.
- Extras (83 CG entries, 13 scenes, 30 tracks): lists compared, mostly locked.
- Speed lines, character moves, vertical-text pages, glows, petals and the timed sequence: compared. Mosaic, pulses and flash: read from the program.
- Staff roll, 102 s, can be cut by right click or Escape while global 55 bit 11 is set: first ending's compared.

## Notes

- Files: `Script.arc`, `data.arc`, `layer.arc`, `effect.arc`, `movie.arc`, `music.arc`, `voice.arc`; the update adds `script02.arc`, `voice02.arc` and a new program. To play it updated, unpack the disc with `silky-tool disc` and copy the update over ([running.md](../running.md#disc-images)).
- The pages of vertical text and the timed sequence take their text from `kotonatsu.exe` at run time (it is not run); none of it is kept in silky-rs.
- One voice slider (詰草 愛) shows only when byte 1001 is 1.
- With `/Config/Movie/Play` 1 the scripts play `ed00.vsd` to `ed03.vsd` instead of the staff roll.
- With scene skip on, the shake and `Game.1001`, `1002` and `2010` to `2014` do nothing.
- Under Wine the roll's last title card did not come up: the program moves on only if it draws within a few milliseconds of a fade's end. silky-rs always goes on.

### Routes

The only choice is in `K0202`:

| Option | Goes on with | Staff roll in | Sets at its end |
| --- | --- | --- | --- |
| 千歳と竜一郎 | `k0301.mes` | `K0320` | byte 3010 |
| 一花、行きます | `k0401.mes` | `K0426` | byte 3011 |
| 夢への一歩 | `k0501.mes` | `K0529` | byte 3012 |

With all three set (kept across saves), the title menu adds 夏の卒業式 (`k0601.mes`).
- While a scene replays, right click or Escape at a message or a selection (`h[69]` = 1), or at a message with `h[55]` = 1, asks whether to return to the scene list. Read from the program.

## Compared with the original

The original (1.0.1.0) played the whole game under Wine with movies off (three routes, then 夏の卒業式). 276,859 engine calls of silky-rs's replay ([trace.md](../trace.md)) agree except three at start-up (`Ui.1(256)`, `Ui.1(257)`, `Ui.1(259)`), which also differ in Apeiria. Message text, only in the runtime's trace, was left out.

## Not done yet

- Not compared on screen: mosaic, pulsing characters, the flash in detail, full CG pictures. Voices, samples and volumes not checked by ear.
- Extras: no fade between a CG grid and a full picture; Ctrl and Backspace do nothing on a full picture; the CG page is not restored after a resume; music mode stops the music without a fade.
- Vertical punctuation is imitated by turning and shifting glyphs.
- A character left enlarged by a pulse is not enlarged again after a load.
- `Game.961` sub 2 (queue a voice; unused) is not done; sub 4's fade time is a guess.
- Assumed: the staff roll's songs loop; where a leaf's position is measured from and the unit of its turning.
- The BGM sample on the sound page is silent: its file is not in the game data.

## Where things are in the executable

Addresses in `kotonatsu.exe` 1.0.1.0 as linked (image base 0x400000).

| What | Address |
| --- | --- |
| `Game.10`, portrait; place; cut table | 0x476620; 0x457dd0; 0x4586e0 |
| `Game.11`, name plate; drawn | 0x476890, 0x475ea0; 0x45bfe0 |
| Message window: layers, band | 0x459800, 0x459ad0 |
| Message window: show and hide, ring fold | 0x459fb0, 0x45a350, 0x456b90, 0x4570c0 |
| Ring buttons; tooltip | 0x454b80; 0x455590, 0x4566a0 |
| Click-wait mark | 0x463a70, 0x463b00 |
| Choice screen | 0x4618f0, 0x461a80, 0x462110 |
| Yes/no dialog; dialog with a memo field | 0x44d7d0, 0x44ddf0; 0x469fc0 |
| `Game.40`, pages of vertical text: handler; open, layout, page turn, advance | 0x47a2a0; 0x453580, 0x453d80, 0x453ac0, 0x453c60 |
| `Game.961`, `Game.993` | 0x47a3b0; 0x4776d0 (steps 0x46b290, 0x46b320) |
| `Game.1001`, `Game.1002` (mosaic) | 0x477aa0; 0x477920, 0x473550 |
| `Game.2010` to `2013`; petals | 0x479470, 0x4797b0, 0x479a40, 0x479ce0; 0x448730 |
| `Game.2014`: handler, update, text, actions | 0x47a170; 0x43e2f0, 0x43e5a0, 0x43e9d0 |
| Standing characters sliding in and out | 0x445da0, 0x445ed0 |
| `Game.110`, title menu; `CTitle` | 0x477580; 0x471f30, 0x472070, 0x472dd0, 0x473030 |
| Title leaves | 0x452d10, 0x452e30, 0x4530b0 |
| `Game.30` to `Game.32`, extras | 0x478b10 |
| CG mode, scene mode, music mode | 0x43f100; 0x450f40, 0x4510d0; 0x45da40, 0x45e0a0 |
| CG seen check | 0x4414b0 to 0x441970 |
| `Game.990`, staff roll | 0x4789f0; 0x470110, 0x470450, 0x470610, 0x470720, 0x4707c0 |
| Right-click setting handlers | 0x45cd2a, 0x460f21 |
| Reset to defaults (settings pages) | 0x47c5f0, 0x47c6d0, 0x47c4d0 |
| Save rows: date and time figures; top boxes | 0x466920, 0x4669d0; 0x4667c0, 0x466870 |
| Save memo field | 0x465910 |
| Backlog: full screen, window | 0x4387c0, 0x43b170 |
