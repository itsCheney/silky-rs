# Engine builds

English | [简体中文](README.zh-CN.md)

Each game carries its own copy of the engine, linked into its program file, and the engine classes (1 to 28) changed between these copies. The runtime reads the program's link time stamp and size and picks the build's profile (`crates/silky-format/src/engine.rs`). A program not listed gets the profile of the listed build with the same file name linked nearest in time, and an unknown game gets `engine-2026`.

| Profile | Program | Version | Linked (UTC) | Toolset | SHA-256 |
| --- | --- | --- | --- | --- | --- |
| [engine-2017](#engine-2017) | `nanairo.exe` (なないろリンカネーション) | 1.0.0.2 | 2014-09-09 19:27:20 | Visual Studio 2013 (linker 12.0) | not recorded yet |
| [engine-2017](#engine-2017) | `apeiria.exe` (景の海のアペイリア) | 1.0.3.0 | 2017-11-09 07:06:49 | Visual Studio 2013 (linker 12.0) | `dba4857ac6adb02b453a73694737124725bd4c91a9a7ecd60816fa7266e6317e` |
| [engine-2017](#engine-2017) | `casablanca.exe` (景の海のアペイリア ～カサブランカの騎士～) | 1.0.0.0 | 2017-12-10 14:52:07 | Visual Studio 2013 (linker 12.0) | `4865b23597087c03a4dd7017ced9e5c48e8d4479c923705cd41bd91b4246d716` |
| [engine-2017](#engine-2017) | `kimaten.exe` (きまぐれテンプテーション, with update 1.04) | 1.0.4.0 | 2019-12-16 04:48:49 | Visual Studio 2013 (linker 12.0) | `36148a0286bd9d31ceaec4323f4be987319bd759e68b5961c59c992b07b54700` |
| [engine-2017](#engine-2017) | `ButterflySeeker.exe` (バタフライシーカー, update 1.0.1.0) | 1.0.1.0 | 2018-03-27 03:54:10 | Visual Studio 2013 (linker 12.0) | `4eb6b44c84917f37e7e50bf1892ff71b5d91213d8a108bc1851e49929786790a` |
| [engine-2017](#engine-2017) | `ButterflySeeker.exe` (purchaser bonus scenario patch) | 1.0.2.0 | 2018-04-23 10:30:16 | Visual Studio 2013 (linker 12.0) | `455c7ae5f9e335d1e7b27ccba1f55c05f701fc7fe6cfb8919c8d0c048e080956` |
| [engine-2017](#engine-2017) | `ChaosNightmare.exe` (バタフライシーカー ～カオスナイトメア～) | 1.0.0.0 | 2018-08-19 22:52:54 | Visual Studio 2013 (linker 12.0) | `89f911d627195c7d9a395adfb786cac439c4861c7fa03cdb7f7cdc08a15a600a` |
| [engine-2017](#engine-2017) | `kotonatsu.exe` (言の葉舞い散る夏の風鈴, package disc) | 1.0.0.0 | 2018-12-09 23:04:52 | Visual Studio 2013 (linker 12.0) | `f573c3ad5ac4e9424b7cd993e40f67b7ad7346acaa5f7bd8b22cba352e749247` |
| [engine-2017](#engine-2017) | `kotonatsu.exe` (言の葉舞い散る夏の風鈴, update 1.0.1.0) | 1.0.1.0 | 2018-12-11 04:48:07 | Visual Studio 2013 (linker 12.0) | `16ceb65bcb5e04f63d9d9f83a79234a25c4aab7c6f15b6394db7f2670c7a4cfc` |
| [engine-2017](#engine-2017) | `kanoseka.exe` (缶詰少女ノ終末世界) | 1.0.0.0 | 2019-04-14 20:41:37 | Visual Studio 2013 (linker 12.0) | `326974a0ae9d52dc1ff624d0ffeb36f6dccd7ee34932b1c306fb9007bd5b41ff` |
| [engine-2021](#engine-2021) | `fuyukuru.exe` (ふゆから、くるる。 package) | 1.0.0.0 | 2021-09-06 20:52:27 | Visual Studio 2019 (linker 14.29) | `9797a7cb71955c0ddb4b4865e0e592166f82386a5e642bd25072922cf9d6d9fa` |
| [engine-2021](#engine-2021) | `fuyukuru.exe` (package, update 1.01) | 1.0.1.0 | 2021-09-29 05:47:46 | Visual Studio 2019 (linker 14.29) | `b5b163ceb979d9825c6586401da005d51a57f4005a93cf227ca304bf9e831988` |
| [engine-2022](#engine-2022) | `doukyuusei.exe` (同級生 Remake, Steam) | 1.0.4.0 | 2022-03-15 07:54:45 | Visual Studio 2017 (linker 14.16) | `9c9841fbca3a422a36f7ddef696f6164b4206ff622ecdb5cc1b4f45c8b231451` |
| [engine-2024-08](#engine-2024-08) | `doujin.exe` (先輩が私の妄想にドージンする) | 1.0.1.0 | 2024-08-30 07:40:15 | Visual Studio 2019 (linker 14.29) | not recorded |
| [engine-2024](#engine-2024) | `kimaten2.exe` (きまぐれテンプテーション2) | 1.0.0.0 | 2024-10-15 01:13:11 | Visual Studio 2019 (linker 14.29) | `5cbd99107b94befe4935bbb7b8fdd7015d715a795945b434788657dee0a50d29` |
| [engine-2026](#engine-2026) | `fuyukuru.exe` (ふゆから、くるる。 download, Japanese, English and Chinese) | 1.0.1.0 | 2026-03-18 14:12:42 | Visual Studio 2022 (linker 14.44) | `eeaf1f25cfcc8105c0d0720a46266815c2bb3ee28696cc1374f863f8cdfdb707` |
| [engine-2026](#engine-2026) | `riruka.exe` (リルカは幾重に夜を彩る, engine program inside the launcher) | 1.0.1.0 | 2026-03-05 | Visual Studio 2022 (linker 14.44) | `23a8831930f03b38817b363229664af5deb4385cc072ce353c04a0e1dce86de3` |

The version is the program's version resource; the engine has no version number of its own, so the profiles are named by the year the program was linked. The same game can come in builds of different years: the ふゆから、くるる。 download was linked again in 2026 with a newer engine than its 2021 package.

## What a profile holds

Only what differs between the builds checked:

| Field | Meaning |
| --- | --- |
| `sprites_and_flags` | `Sprite.1`, the other `Sprite` calls, `Flag`, `Mouse.4` and `Mouse.5` work as read on the 2026 build |
| `sheet_store` | A layer `Sprite.1` creates hidden as a store of button sheets |
| `backlog_voice_end` | `BackLog.3` without arguments ends the voice mark of the entry |
| `movie_2_closes` | `Movie.0` takes the file alone, `Movie.3` plays, `Movie.2` closes and returns nothing |
| `heffect_sounds` | `HEffect` (class 17) plays sounds like `Effect` |
| `results` | Engine calls that return a value, or not, unlike the common list |

The `Game` commands (class 29) are not part of a profile: they belong to each game (`crates/silky-runtime/src/games/`).

## engine-2017

The engine of nine programs, all linked with Visual Studio 2013. Read from the executable unless marked.

| Program | Version | Linked (UTC) | SHA-256 |
| --- | --- | --- | --- |
| `apeiria.exe` (景の海のアペイリア) | 1.0.3.0 | 2017-11-09 07:06:49 | `dba4857ac6adb02b453a73694737124725bd4c91a9a7ecd60816fa7266e6317e` |
| `casablanca.exe` (景の海のアペイリア ～カサブランカの騎士～) | 1.0.0.0 | 2017-12-10 14:52:07 | `4865b23597087c03a4dd7017ced9e5c48e8d4479c923705cd41bd91b4246d716` |
| `kimaten.exe` (きまぐれテンプテーション, with update 1.04) | 1.0.4.0 | 2019-12-16 04:48:49 | `36148a0286bd9d31ceaec4323f4be987319bd759e68b5961c59c992b07b54700` |
| `nanairo.exe` (なないろリンカネーション) | 1.0.0.2 | 2014-09-09 19:27:20 | not recorded yet |
| `ButterflySeeker.exe` (バタフライシーカー, update 1.0.1.0) | 1.0.1.0 | 2018-03-27 03:54:10 | `4eb6b44c84917f37e7e50bf1892ff71b5d91213d8a108bc1851e49929786790a` |
| `ButterflySeeker.exe` (purchaser bonus scenario patch) | 1.0.2.0 | 2018-04-23 10:30:16 | `455c7ae5f9e335d1e7b27ccba1f55c05f701fc7fe6cfb8919c8d0c048e080956` |
| `ChaosNightmare.exe` (バタフライシーカー ～カオスナイトメア～) | 1.0.0.0 | 2018-08-19 22:52:54 | `89f911d627195c7d9a395adfb786cac439c4861c7fa03cdb7f7cdc08a15a600a` |
| `kotonatsu.exe` (言の葉舞い散る夏の風鈴, package disc) | 1.0.0.0 | 2018-12-09 23:04:52 | `f573c3ad5ac4e9424b7cd993e40f67b7ad7346acaa5f7bd8b22cba352e749247` |
| `kotonatsu.exe` (update 1.0.1.0) | 1.0.1.0 | 2018-12-11 04:48:07 | `16ceb65bcb5e04f63d9d9f83a79234a25c4aab7c6f15b6394db7f2670c7a4cfc` |
| `kanoseka.exe` (缶詰少女ノ終末世界) | 1.0.0.0 | 2019-04-14 20:41:37 | `326974a0ae9d52dc1ff624d0ffeb36f6dccd7ee34932b1c306fb9007bd5b41ff` |
| `shinsounoise.exe` (シンソウノイズ ～受信探偵の事件簿～) | 1.0.0.0 | 2016-12-27 03:42:07 | `0f2abc62352f2121704b0386b29acb968be1b6221eea4c3732a21bed327f0276` |
| `haitoku.exe` (背徳と欲望の間で ～罪悪に濡れるオンナ～) | 1.0.0.0 | 2020-01-30 08:46:58 | `cf99b72a0cf35eaabc9eddb1b7f2a21d75af21320722bca7dda14ca02318f986` |

`casablanca.exe` is 1,559,040 bytes. Its engine code is the same as that of `apeiria.exe`, so the differences below hold for both. The trace probe addresses are given for `apeiria.exe`, `casablanca.exe`, `nanairo.exe`, `kimaten.exe` `ButterflySeeker.exe` 1.0.1.0, `ChaosNightmare.exe`, `kotonatsu.exe` 1.0.1.0 and `kanoseka.exe`.

`kimaten.exe` is 2,039,808 bytes. Its engine calls match the table below at the points checked (`Sprite.1` on layer 5, `BackLog`, `Movie.3`, `HEffect`); its `Game` commands are described in [kimaten1.md](../games/kimaten1.md).

The size of `nanairo.exe` is not recorded yet. Its engine calls that return a value match the table below; its `Game` commands are described in [nanairo.md](../games/nanairo.md).

`ButterflySeeker.exe` is 2,535,424 bytes in 1.0.1.0 and 2,954,240 in 1.0.2.0 (the latter not read). Its engine calls match the table below call by call: `Sprite.1` on layer 5 as the button-sheet store, `BackLog.3`, `BackLog.4` to `BackLog.7`, `Movie.0` to `Movie.3` as in 2017, `OneMes.5`, `Save.3` and `HEffect` as `Effect`. Four differences, read from 1.0.1.0:

- `Save.2`, `Save.4`, `Save.5` and `Save.6` keep records of the script's string variables (`H`) by table and key, not one number (`Save.4(table, key, count, from)` stores `count` values of `H`, `Save.2(table, key, to)` copies them back and returns whether there was a record, `Save.5(table, key)` and `Save.6(key)` delete). `BackLog.0` to `BackLog.2`, `MesWnd.1`, `Font.0`, `Font.1`, `OneMes.0`, `OneMes.2` and `Ui.2` to `Ui.4` do nothing.
- `Save.8` returns nothing here (no script of the game uses it).
- `Sprite.12` (layer) returns a value here (its scripts do not use it).
- `START.MES` creates layer 5 with `Sprite.0(4048, 2048, 5)`, so the store is 2048 wide and 4048 tall, not square.

Its `Game` commands are described in [butterflyseeker.md](../games/butterflyseeker.md).

`ChaosNightmare.exe`, its fan disc, is 3,503,104 bytes and has the same engine calls with the same four differences. What its `Game` commands add is in [chaosnightmare.md](../games/chaosnightmare.md).

`kotonatsu.exe` (言の葉舞い散る夏の風鈴) is built from nearly the same code as `apeiria.exe`. It is 1,913,344 bytes on the disc and 1,912,320 in 1.0.1.0. Over the whole game its engine calls agree with those of silky-rs under this profile; its `Game` commands are described in [kotonatsu.md](../games/kotonatsu.md).

`shinsounoise.exe` (シンソウノイズ ～受信探偵の事件簿～; its no-DVD patch `shinsounoise_boot.exe` has the same size and link time stamp, SHA-256 `1aacb2730833e0bd0ce60a86b45565c9b8bfcbb020f3dc9cb3002211fdaf4c5d`) is 1,869,824 bytes, built before the other programs of this table. Its `Game` commands are described in [shinsounoise.md](../games/shinsounoise.md); the title menu is its own code (see that page), the rest of the engine calls follow this profile as far as the scripts read so far go.

`kanoseka.exe` (缶詰少女ノ終末世界) is 1,885,184 bytes, and about 83 % of its functions match those of `kotonatsu.exe`. Over the whole story its engine calls agree with those of silky-rs under this profile, but for the few listed in [kanoseka.md](../games/kanoseka.md#compared-with-the-original); its `Game` commands are described there too.

### Differences from engine-2026

| Call | This build | engine-2026 |
| --- | --- | --- |
| `Sprite.1` on layer 5 | Creates the layer hidden, 2048 pixels square: a store for button sheets (`title_p.akb`) that the game's screens draw in cells | Shows the picture |
| `BackLog.3` without arguments | Ends the voice mark of the entry | Not called so |
| `Movie.2` | Closes the movie, returns nothing (the scripts call it after each scene change) | Plays the movie, returns whether it played |
| `Movie.3` | Returns a value | Returns nothing |
| `Movie.1` | (_, file): a moving background, when movies are on. The `.mov` file names the stream and says whether it repeats | Not called |
| `BackLog.4` to `BackLog.7` | Return a value | Return nothing |
| `OneMes.5` | Returns a value | Returns nothing |
| `Save.3`, `Save.8` | Return a value | Return nothing |
| `HEffect` (class 17) | Plays sounds on a second set of effect channels, with the same sub commands as `Effect` (scripts) | The same |

### Trace probe

Addresses in `apeiria.exe` as linked (image base 0x400000), for `tools/trace/probe.py` ([trace.md](../trace.md)). Checked under Wine in the first chapters.

| What | Where |
| --- | --- |
| Script opcode switch (opcode 0x18 goes to the `native` handler, 0x19 to `message`) | 0x4b2a95 (byte table 0x4b2e34, jump table 0x4b2d74) |
| `native` handler; pops the class, then a switch on class − 1 | 0x49e0a0 |
| Breakpoint: class popped, statement still on the stack | 0x49e103 (`eax` = class, `esi` = the script object, its value stack a vector at its start) |
| Return address of the script's own loop, read at `[[ebp]+4]` at the breakpoint. After a line the engine runs its `Voice.5` and `Game.11` again from elsewhere (return address 0x4b78dd), which the script did not ask for | 0x4b741a |
| Right after the `native` handler returns, for results: the return address of the same loop is at `[ebp+4]` here | 0x4b2bfb (`edi` = the value stack) |
| Value pop: copies the top value, 0x20 bytes; kind at +0 (0 number, 1 string), number at +4, `std::string` at +8 | 0x4b2e90 |
| `message` handler (a breakpoint here marks each message) | 0x4b2c00 |

The spec for this build: [`tools/trace/specs/apeiria.json`](../../tools/trace/specs/apeiria.json)

Breakpoints at the start and end of a routine time it: with `--clock`, the hologram's show (0x467eb0, ending at 0x4681ab) was timed this way ([apeiria.md](../games/apeiria.md)).

#### casablanca.exe

Addresses in `casablanca.exe` as linked (image base 0x400000). The functions are those above, at other addresses; the stack layout is the same.

| What | Where |
| --- | --- |
| Script opcode switch | 0x4b4445 (byte table 0x4b47e4, jump table 0x4b4724) |
| `native` handler | 0x49f9c0 |
| Breakpoint at the `native` handler: class popped, statement still on the stack | 0x49fa23 (`eax` = class) |
| Value pop | 0x4b4840 |
| `message` handler (a breakpoint here marks each message) | 0x4b45b0 |
| Class 16 `Effect`, 17 `HEffect`, 18 `Voice`: build (cases of the class switch), shared sub command switch | 0x49fca3, 0x49fcdc, 0x49fd15; 0x4adc70 (jump table 0x4add34) |
| `Effect` and `HEffect`: method tables, channel list builders; volume readers (`HEffect`: `/Config/HEffect/Volume`, default 90, times `/Config/Master/Volume`, as -5000..0 in 1/100 dB; stubs 0x4ae990, 0x4aec50; Music 0x494fb0 and Voice 0x495190 use the same formula; the runtime applies it as a gain of 10^(att/2000) for `casablanca.exe` and `apeiria.exe`) | 0x52ea14, 0x52b758; 0x4ae700, 0x4ae9c0; 0x495050, 0x4950f0 |

The spec for this build: [`tools/trace/specs/casablanca.json`](../../tools/trace/specs/casablanca.json)

#### nanairo.exe

Addresses in `nanairo.exe` as linked (image base 0x400000, version 1.0.0.2). The functions are those above, at other addresses; the stack layout is the same (a value is 0x20 bytes, kind at +0, number at +4, `std::string` at +8, the value stack a vector at the start of the script object). Not yet run under Wine.

| What | Where |
| --- | --- |
| Script opcode switch (opcode 0x18 goes to the `native` handler, 0x19 to `message`) | 0x492815 (byte table 0x492ba4, jump table 0x492ae4; the range check and byte lookup start at 0x492805) |
| `native` handler; pops the class, then a switch on class − 1 (jump table 0x47eab4, no byte table) | 0x47e3d0 |
| Breakpoint: class popped, statement still on the stack | 0x47e43c (`eax` = class, `esi` = the script object, its value stack a vector at its start) |
| Value pop: copies the top value into the caller's buffer and returns it; 0x20 bytes, kind at +0, number at +4, `std::string` at +8 | 0x492c00 |
| `message` handler (a breakpoint here marks each message) | 0x480410 |

Here the class is read just before the breakpoint (`dec eax` at 0x47e43c is the first instruction of the switch), and the pop routine takes the script object in `ecx` and an output buffer on the stack. The spec for this build: [`tools/trace/specs/nanairo.json`](../../tools/trace/specs/nanairo.json)

#### kimaten.exe

Addresses in `kimaten.exe` 1.0.4.0 as linked (image base 0x400000). The functions are those above, at other addresses; the stack layout is the same. Checked in the disassembly.

| What | Where |
| --- | --- |
| Script opcode switch (opcode 0x18 goes to the `native` handler, 0x19 to `message`, 0x1a to `smessage`) | 0x4bd145 (byte table 0x4bd4d4, jump table 0x4bd414), in the routine at 0x4bcfe0 |
| `native` handler; pops the class, then a switch on class − 1 (jump table 0x4a8c8c) | 0x4a8610 |
| Breakpoint at the `native` handler: class popped, statement still on the stack | 0x4a8673 (`eax` = class, `esi` = the script object, its value stack a vector at its start) |
| Value pop (the vector is `ecx`, begin and end at +0 and +4): copies the top value, 0x20 bytes; kind at +0 (0 number, 1 string), number at +4, `std::string` at +8 (text inline while the capacity at +0x1c is 15 or less, length at +0x18) | 0x4bd530 |
| `message` handler (a breakpoint here marks each message) | 0x4aa7b0 |

The spec for this build: [`tools/trace/specs/kimaten1.json`](../../tools/trace/specs/kimaten1.json)

#### ButterflySeeker.exe

Addresses in `ButterflySeeker.exe` 1.0.1.0 as linked (image base 0x400000). The functions are those above, at other addresses. The value stack is a vector in the exec object (begin at +0, end at +4); a value is 0x20 bytes, kind at +0, number at +4, `std::string` at +8. Not run under Wine yet.

| What | Where |
| --- | --- |
| Script opcode switch | 0x4afa25 (byte table 0x4afdc4, jump table 0x4afd04) |
| `native` handler | 0x49b010 |
| Breakpoint: class popped, statement still on the stack | 0x49b073 (`eax` = class, `esi` = the exec object) |
| `message` handler (a breakpoint here marks each message) | 0x49d1d0 |
| `Game` (class 29) dispatcher; the command is in `edi` at 0x48b29d | 0x48b270 |

The spec for this build: [`tools/trace/specs/butterflyseeker.json`](../../tools/trace/specs/butterflyseeker.json)

#### ChaosNightmare.exe

Addresses in `ChaosNightmare.exe` 1.0.0.0 as linked (image base 0x400000), checked under Wine over the whole story. The value stack is that of `ButterflySeeker.exe`.

| What | Where |
| --- | --- |
| Script opcode switch | 0x4b8035 (byte table 0x4b83d4) |
| `native` handler | 0x4a3620 |
| Breakpoint: class popped, statement still on the stack | 0x4a3683 (`eax` = class, `esi` = the exec object) |
| Return address of the script's own loop, read at `[[ebp]+4]` at the breakpoint; the engine's own repeats come from 0x4bcf1d | 0x4bca5a |
| Right after the `native` handler returns, for results | 0x4b819b (`edi` = the value stack) |
| `message` handler (a breakpoint here marks each message) | 0x4a57e0 |

The spec for this build: [`tools/trace/specs/chaosnightmare.json`](../../tools/trace/specs/chaosnightmare.json)

#### kotonatsu.exe

Addresses in `kotonatsu.exe` 1.0.1.0 as linked (image base 0x400000), checked under Wine over one whole route. The value stack is that of `ButterflySeeker.exe`.

| What | Where |
| --- | --- |
| Breakpoint in the `native` handler: class popped, statement still on the stack | 0x485973 (`eax` = class, `esi` = the exec object) |
| Return address of the script's own loop, read at `[[ebp]+4]` at the breakpoint | 0x49f2da |
| Right after the `native` handler returns, for results | 0x49aafb (`edi` = the value stack) |
| `message` handler (a breakpoint here marks each message) | 0x487ad0 |

The spec for this build: [`tools/trace/specs/kotonatsu.json`](../../tools/trace/specs/kotonatsu.json)

#### kanoseka.exe

Addresses in `kanoseka.exe` 1.0.0.0 as linked (image base 0x400000), checked under Wine over the whole story. The value stack is that of `ButterflySeeker.exe`.

| What | Where |
| --- | --- |
| Breakpoint in the `native` handler: class popped, statement still on the stack | 0x482e13 (`eax` = class, `esi` = the exec object) |
| Return address of the script's own loop, read at `[[ebp]+4]` at the breakpoint | 0x49c90a |
| Right after the `native` handler returns, for results | 0x4980fb (`edi` = the value stack) |
| `message` handler (a breakpoint here marks each message) | 0x484f50 |

The spec for this build: [`tools/trace/specs/kanoseka.json`](../../tools/trace/specs/kanoseka.json)

### Install file and saves

`apeiria.exe` reads `apeiria_inst.xml` from `AppData\Roaming\SilkysPlus\apeiria` and stops at once if `InstallPath` there is not set; its saves and settings go to the `Save` folder next to it. `casablanca.exe` reads `casablanca_inst.xml` from `AppData\Roaming\SilkysPlus\casablanca` in the same way, and its settings and saves are in the `Save` folder next to it too (settings file `Save\casablanca.xml`). `kotonatsu.exe` reads `kotonatsu_inst.xml` from `AppData\Roaming\SilkysPlus\kotonatsu`, with its settings and saves in the `Save` folder next to it, and `kanoseka.exe` does the same with `kanoseka_inst.xml` in `AppData\Roaming\SilkysPlus\kanoseka`. With every bit of `onemes.dat` there set, holding Ctrl skips the story to the place to trace.

## engine-2021

The ふゆから、くるる。 package (Japanese only, 1.0.0.0 and update 1.01). It differs from engine-2026 in the movie calls, which are those of [engine-2017](#engine-2017), and `HEffect` is not switched on for it:

| Call | This build | engine-2026 |
| --- | --- | --- |
| `Movie.0` | (file) sets up a movie | (channel, file) |
| `Movie.3` | Plays the movie, returns whether it played | Not called |
| `Movie.2` | Closes the movie, returns nothing | Plays the movie, returns whether it played |

The package's pictures have no language suffix (`title_p.akb`; the save screen is `saveload_p.akb`); the runtime takes the plain name when the language's file is missing. The message window's buttons sit centred on their click areas, and the wait mark is placed differently too. See the [game page](../games/fuyukuru.md).

## engine-2022

The engine of the 同級生 Remake Steam release (English, Simplified and Traditional Chinese): `doukyuusei.exe` 1.0.4.0, linked 2022-03-15 07:54:45 with Visual Studio 2017 (linker 14.16), 11,159,880 bytes, SHA-256 `9c9841fbca3a422a36f7ddef696f6164b4206ff622ecdb5cc1b4f45c8b231451`. The program carries Steam's DRM wrapper.

Its screen is 1920 x 1080. The engine classes are taken as those of [engine-2026](#engine-2026) without `sprites_and_flags` and `HEffect`; from the start to the title menu they agree with the original call by call (see the trace probe below).

What differs from the other builds so far:

- Text tables: one MAP file per script and language (`X_EN.MAP`, `X_CN.MAP`, `X_TW.MAP`): a u32 count, then that many pairs of u32 line id and u32 offset, then UTF-16 lines ending in a 0 unit. The scripts carry no text; `Game.24` shows a line by its id (see the game page).
- Message text in bitmap fonts: `font_han.akb` (half-width, 20 x 40 cells), `font_han_i.akb` (the same letters in italics) and `font_zen.akb` (full-width, 40 x 40 cells), 20 cells to a row, in the order of `font_han.map` and `font_zen.map` (a u16 count, then that many UTF-16 characters).
- `update.arc` holds newer copies of files of every archive and is read first.
- The movie calls are those of 2017 and 2021: `Movie.0` takes the file alone, `Movie.3` plays and returns whether it was cut short (the scripts keep the result), `Movie.2` closes.
- Simplified Chinese pictures end in `_ch` (`title_bg_ch.akb`), the text tables in `_cn`.

### Trace probe

Addresses in the program as linked (image base 0x400000), for `tools/trace/probe.py` ([trace.md](../trace.md)). Checked under Wine from the start to the first free roam, on a copy of this build without the DRM wrapper (every section other than the code is byte for byte the same).

| What | Where |
| --- | --- |
| Script opcode switch (opcode 0x18 goes to the `native` handler) | 0x461a1f (byte table 0x463434, jump table 0x463374) |
| `native` handler; pops the class | 0x43fa30 |
| Breakpoint: class popped, statement still on the stack | 0x43fa7e (`esi` = class, `[ebp-0xb8]` = the value stack, a vector) |
| Return address of the script's own loop, read at `[[ebp]+4]` at the breakpoint. After a line the engine runs its `Voice.5`, `Game.22` and `Game.24` again from elsewhere (return address 0x4ed70d), which the script did not ask for | 0x4ed04a |
| Right after the `native` handler returns, for results: the return address of the same loop is at `[ebp+4]` here | 0x462547 (`edi` = the value stack) |
| Value pop: the same 0x4c-byte values as [engine-2026](#engine-2026) | 0x463490 |

The spec for this build: [`tools/trace/specs/doukyuusei.json`](../../tools/trace/specs/doukyuusei.json)

`Game.10(1, 18)` does nothing in the program and leaves its 1 on the stack, so the original's next calls carry an extra 1 in front until the script returns. The runtime takes the whole statement.

Leave the movies on for this game's traces. With `/Config/Movie/Play` 0 the script shows `title_s_bg.akb` instead of the opening movie; the files have no such picture (only `title_s_bg_en.akb` and the other languages'), so the program stops with an open error. The runtime goes on without the picture.

## engine-2024

きまぐれテンプテーション2. The movie calls are those of engine-2026; `HEffect` is not switched on for it. See the [game page](../games/kimaten2.md).

| Call | This build | engine-2026 |
| --- | --- | --- |
| `Sprite.1` | Loads the title's button sheet, which the title screen draws in cells | Shows the picture |
| Other `Sprite` calls, `Flag`, `Mouse.4`, `Mouse.5` | Not checked on this build: the 2026 handling is not used | Handled as read on that build |

## engine-2024-08

The engine of `doujin.exe` 1.0.1.0 (先輩が私の妄想にドージンする), linked 2024-08-30 07:40:15 UTC with Visual Studio 2019 (linker 14.29). Size and SHA-256 not recorded yet: the copy read was not the file as shipped. The profile is `ENGINE_2024_08` in `crates/silky-format/src/engine.rs`. Read from the executable, and checked against the use in the scripts.

It takes the results, the voice end and `HEffect` of [engine-2017](#engine-2017), and the movie calls and `Sprite.1` of [engine-2026](#engine-2026). It matches no other profile exactly.

### Differences from engine-2026

| Call | This build | engine-2026 |
| --- | --- | --- |
| `BackLog.3` without arguments | Ends the voice mark of the entry | Not called so |
| `BackLog.4` to `BackLog.7` | Return a value | Return nothing |
| `OneMes.5` | Returns a value | Returns nothing |
| `Save.3` | Returns a value | Returns nothing |
| `HEffect` (class 17) | Plays sounds like `Effect` | The same |
| `Movie` | As engine-2026 | |
| `Sprite.1` | As engine-2026: shows the picture; there is no sheet store | |

The scripts do not use `BackLog.4` to `BackLog.7`, `OneMes.5` or `Save.3`. Those results are known from the executable only. The `Sprite`, `Flag` and `Mouse.4` calls take the same arguments as in engine-2026.

### Trace probe

Addresses in `doujin.exe` as linked (image base 0x400000, version 1.0.1.0), for `tools/trace/probe.py` ([trace.md](../trace.md)). The functions are those of [engine-2026](#engine-2026) at other addresses. A first run under Wine recorded 538 calls up to the first voiced lines; the changes after it are read from the code and not run yet.

| What | Where |
| --- | --- |
| Script opcode switch (opcode 0x18 goes to the `native` handler, 0x19 to `message`, 0x1a to `smessage`) | 0x448322 (byte table 0x44a0a4, jump table 0x449fe4) |
| `native` handler; pops the class, then a switch on class - 1 (jump table 0x42cae4). Its only caller is the script's opcode switch, which the script's own loop and the engine's own runs both go through (see below) | 0x42bc40 |
| Breakpoint: class popped, statement still on the stack (`esi` = class, `[ebp-0x124]` = the script object, its value stack a vector at its start) | 0x42bc94 |
| Value pop: copies the top value into the caller's buffer and returns it; 0x4c bytes, kind at +0 (0 number, 1 string), number at +4, `std::string` at +0xc | 0x44a100 |
| `message` and `smessage`: the number is read from the script and is in `ecx` at these places | 0x448e8f, 0x448f6b |
| The script interpreter (one run of a script until its `ret`), the function that holds the opcode switch | 0x448160 |
| Return address of the script's own loop, read at `[[ebp]+4]` at the breakpoint: the interpreter is called from a method of the application's document object (call at 0x49eca5, method 0x49ec60) | 0x49ecaa |
| Return address of the engine's own runs: the interpreter called from the loop that runs a script until the program ends (call at 0x49f468, loop 0x49f400). That loop runs the scripts attached to windows (0x49f340) and the text blocks nested in a script (call at 0x42dd1a) | 0x49f46d |
| The text sink: the opcodes `push.cs` (0x0a, handler 0x448215 and 0x42cd70) and 0x0b hand the text of a line to this function, which records it in the backlog entry and shows it in the message window. The text is not on the value stack. The value is passed by value: its `std::string` is at `[esp+8]` at entry | 0x42cf20 |

The pop routine takes the script object in `ecx` and an output buffer on the stack.

Three things the spec does for this build:

- **Strings are UTF-8.** The engine turns the script's Shift-JIS text into UTF-8 when it pushes it, so the strings the probe reads from memory (`Voice.5` file names, the `Game.11` name) are UTF-8, and the spec says `"encoding": "utf-8"`. Read as Shift-JIS, `【小桃】` came out as `縲仙ｰ乗｡�縲�`.
- **`BackLog.3` has no arguments on the original side.** In the script its argument is a `push.cs` line of text, and that opcode does not push on the value stack: the text goes to the sink at 0x42cf20 and `BackLog.3` (handler 0x43c5ba) reads nothing. The spec reads the text at the sink (`hold`, a breakpoint that records no call but keeps its values) and gives it to the next `BackLog.3` (`carry`), so the call has the text as its argument, as in the runtime's trace.
- **Calls the engine runs itself are left out.** After the `MesWnd.3` of a line, the original records `Voice.5` and `Game.11` a second time with the same values, between `BackLog.3` and the next line, though the script has no statement there (`Voice.5` once per voiced line, `Game.11` once per line with a speaker). They go through the same `native` handler, run from the loop at 0x49f400, not from the script's own loop; the same happens in [engine-2026](#engine-2026) (see there). `only` keeps the calls whose return address (read at `[[ebp]+4]`) is the script's own loop, 0x49ecaa. A Wine run confirmed this: with `only` taken out and `"pc": "[[ebp]+4]"` added to the breakpoint, the repeated `Voice.5` and `Game.11` after the text wait of a voiced line carry 0x49f46d, and every other call 0x49ecaa.
- **`message` and `smessage` drop the held text.** After a text wait the engine reruns the previous page's statements, and that rerun also hits `text`, so `drop` clears those lines before the next page's text is held.

The spec for this build: [`tools/trace/specs/doujin.json`](../../tools/trace/specs/doujin.json)

### Movie calls

The program plays its movies through its own DirectShow classes, not through a library the runtime could name. `Movie.0(mode, file)` starts playing at once, `Movie.2` waits until the movie ends or an input ends it and returns 1 for the input and 0 for the end (also 0 when nothing plays), `Movie.1` stops it; subs 3 to 7 pause, resume, and set the volume. Addresses in `doujin.exe` as linked:

| What | Address |
| --- | --- |
| `Movie` dispatcher (`CFuncExec` slot 0), jump table of subs 0 to 7 | 0x43f3a0, 0x43f6fc |
| `Movie.0`: reads the file and the mode, starts playback | 0x43f3f7 |
| `Movie.2`: the wait loop, answer 1 on an input (0x43f80a to 0x43f843), answer 0 at the end (0x43f8c8 to 0x43f8dc) | 0x43f720 |
| Input query used by the wait loop (codes 0x100, 0x101, 0x103), and the window flag word it also tests (bit 0x800) | 0x427660, offset 0x1058 |
| Settings read at start-up: `/Config/Movie/Play`, `/Config/Movie/VSync`, `/Config/Movie/MoveMovie` | 0x425da1, 0x425e54, 0x4260c9 |

## engine-2026

The engine of the ふゆから、くるる。 download, `fuyukuru.exe` 1.0.1.0 with Japanese, English and Chinese, linked 2026-03-18 with Visual Studio 2022, SHA-256 `eeaf1f25cfcc8105c0d0720a46266815c2bb3ee28696cc1374f863f8cdfdb707`.

This is the base profile: the engine classes in `crates/silky-runtime/src/host.rs` were first written against this build, and games not known yet get it. [engine.md](../engine.md) lists what the runtime does for each class. Its movie calls are those of [engine-2024](#engine-2024), not those of the 2021 package of the same game ([engine-2021](#engine-2021)).

### Trace probe

Addresses in the program as linked (image base 0x400000), for `tools/trace/probe.py` ([trace.md](../trace.md)). Checked under Wine from the start to the first lines of the story.

| What | Where |
| --- | --- |
| Script opcode switch (opcode 0x18 goes to the `native` handler) | 0x44ae7c (byte table 0x44cac4, jump table 0x44ca04) |
| `native` handler; pops the class, then a switch on class − 1 (table 0x430458) | 0x42f8e0 |
| Breakpoint: class popped, statement still on the stack | 0x42f941 (`esi` = class, `[ebp-0x58]` = the script object, its value stack a vector) |
| Value pop: copies the top value, 0x4c bytes; kind at +0 (0 number, 1 string), number at +4, `std::string` at +0xc | 0x44cb20 |
| Class 25 (`Xml`) and some others are handled inside the switch, not by their `CFunc` object | 0x42ffd9 |
| Return address of the script's own loop, read at `[[ebp]+4]` at the breakpoint. When a new line starts the engine runs the previous line's `Voice.5` and `Game.23` again from elsewhere (return address 0x4a9b80), which the script did not ask for | 0x4a93c0 |
| Right after the `native` handler returns, for results: the return address of the same loop is at `[ebp+4]` here | 0x44b77e (`edi` = the value stack) |

The spec for this build: [`tools/trace/specs/fuyukuru.json`](../../tools/trace/specs/fuyukuru.json)

With the movies off (`/Config/Movie/Play` 0) the scripts show a still in place of a movie, and some of those stills are not in the files: at the first run scene of `fk004a.mes` the script asks for `run00.akb`, there is only `RUN00.VSD`, and the program stops with "File open error". A trace past that point needs the movies on. The runtime goes on without the picture.

## Adding a build

Read the time stamp at offset 8 of the PE header, the size and the version resource, add a `Build` to `BUILDS`, and give it the profile it matches. Where it differs from every profile, add one, with a page or a section here.
