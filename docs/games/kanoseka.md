# 缶詰少女ノ終末世界

English | [简体中文](kanoseka.zh-CN.md)

Japanese build, 2019 (シルキーズプラス), known by `kanoseka.exe`. It runs on the [景の海のアペイリア](apeiria.md) module, as [言の葉舞い散る夏の風鈴](kotonatsu.md) does (about 83 % of functions match the latter); this page lists what differs from that. Engine profile: [engine-2017](../builds/README.md#engine-2017). `Game` commands: [game-commands.md](../game-commands.md#缶詰少女ノ終末世界). The whole story and all four endings play.

| Copy | Version | Linked (UTC) | Size | SHA-256 |
| --- | --- | --- | --- | --- |
| Package disc | 1.0.0.0 | 2019-04-14 20:41:37 | 1,885,184 | `326974a0ae9d52dc1ff624d0ffeb36f6dccd7ee34932b1c306fb9007bd5b41ff` |

Linker 12.0 (Visual Studio 2013).

## What works

- Its own message window (four lines, plain name, row of twelve buttons), choices and title menu: compared by screenshots.
- Its own settings, sound, save, load and backlog pages (`games/kanoseka/system/`), on the same saves and settings as Apeiria's: compared. BGM starts at 75 %.
- Extras (80 CG entries, 10 scenes, 30 tracks): lists compared.
- Effects (`Game.33`, `989`, `1001`, `1002`, `1005`) and the shake: compared, except the television effect.
- Staff roll, 90 s, can be cut by right click or Escape while global 55 bit 11 is set: compared.

## Notes

- Files: `Script.arc`, `data.arc`, `layer.arc`, `effect.arc`, `movie.arc`, `music.arc`, `voice.arc`. Unpack a disc image with `silky-tool disc` ([running.md](../running.md#disc-images)). Nothing is read from the program at run time.
- With scene skip on, `Game.33`, `989`, `1001` and `1002` do nothing.
- With `/Config/Movie/Play` 1 the scripts play `ed01.vsd` to `ed04.vsd` instead of the staff roll.
- Text differs from the original by anti-aliasing. The original under Wine runs behind the clock, so effect timing follows the program's numbers; its staff roll looks a little softer here.

### Routes

An ending adds nothing to the title menu.

| Choice in | Option | Goes on with | Staff roll in |
| --- | --- | --- | --- |
| `KN0209` | このまま八乙女さんと一緒にいていいんだよな。 | its ending | `KN0209` |
| `KN0209` | 何かが違う気がする。 | `kn0301.mes` | |
| `KN0307` | このまま烏森さんとずっと一緒にいたい。 | its ending | `KN0307` |
| `KN0307` | 烏森さんから離れないと……。 | `kn0401.mes` | |
| `KN0406` | 更紗を見る。 | `kn0501.mes` | `KN0601` |
| `KN0406` | 辻花を見る。 | its ending | `KN0406` |
- While a scene replays, right click or Escape at a message or a selection (`h[69]` = 1), or at a message with `h[55]` = 1, asks whether to return to the scene list. Read from the program.

## Compared with the original

The original played the whole story under Wine with movies off, in three recordings reaching all four endings (choices 2,2,2; 2,2,1; 2,1 and 1). 503,353 engine calls of silky-rs's replay ([trace.md](../trace.md)) are the same, apart from the random voice at the logo, three calls at start-up (`Ui.1(256)`, `Ui.1(257)`, `Ui.1(259)`) and a form of `MesWnd.3` whose text only the runtime's trace shows. Messages were left out.

## Not done yet

- Not compared on screen: full CG pictures, page changes between system screens, the television effect. Voices, samples and volumes not checked by ear.
- Arrow keys do not move the pointer on the settings, sound, save, load and backlog screens.
- Dragging the save list does not show the original's half-row step.
- At the start of `kn0501.mes` the original shows noise under a fade from white; headless silky-rs shows white at once.
- The music the extras ask for, and the BGM sample on the sound page, are not in the game data, so they are silent.

## Where things are in the executable

Addresses in `kanoseka.exe` 1.0.0.0 as linked (image base 0x400000).

| What | Address |
| --- | --- |
| `Game.10`, portrait; cut table | 0x473990; 0x4557c0 |
| `Game.11`, name; drawn | 0x473bd0; 0x458f40 |
| Message window: layers, band | 0x4568e0, 0x456b60 |
| Message window: text | 0x456d30, 0x457970, 0x458a50 |
| Message window: show and hide; fold and unfold the row | 0x456fa0, 0x457320; 0x454250, 0x453ee0 |
| Buttons: made, drawn, greyed | 0x451f30, 0x4537c0, 0x453440 |
| Tooltip | 0x452850, 0x4539e0 |
| Choice screen | 0x45df90, 0x45e120, 0x45e7b0 |
| Yes/no dialog; dialog with a memo field | 0x447dc0, 0x4483f0; 0x467990 |
| `Game.12`, background | 0x473ce0 |
| `Game.13`, standing characters: handler; order, slot, top edge | 0x4740c0; 0x443cc0, 0x4440e0, 0x444160 |
| Arrow keys of the settings, sound, save and backlog pages | 0x445da0, 0x46ae90, 0x462820, 0x437850 |
| `Game.110`, title menu; `CTitle`: setup, click, drop | 0x4748c0; 0x46eef0, 0x46f0a0, 0x46fde0, 0x46fe60 |
| `Game.30` to `Game.32`, extras | 0x476ad0 |
| CG mode; grid of variants; full picture | 0x43b740, 0x43c8e0; 0x43fbd0; 0x4404e0 |
| Scene mode | 0x450210, 0x450d10 |
| Music mode | 0x45a5e0, 0x45af10 |
| `Game.33`, handwriting | 0x477430 |
| `Game.989`, spiral | 0x4766f0 |
| `Game.990`, staff roll | 0x4769b0; 0x46c940, 0x46ccd0, 0x46cf70 |
| `Game.1001`, `Game.1002`, `Game.1005` | 0x474de0, 0x474c20, 0x475ec0 |
| Text written out (`Game.1002` sub 0 and 8) | 0x45f410, 0x45f9c0 |
