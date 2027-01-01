# 引擎版本

[English](README.md) | 简体中文

每个游戏的程序文件里都链接着一份自己的引擎，引擎类（1 到 28）在这些版本之间有变化。运行时读取程序的链接时间戳和文件大小，选出对应版本的配置（`crates/silky-format/src/engine.rs`）。不在表中的程序使用同名、链接时间最接近的已知版本的配置，未知游戏使用 `engine-2026`。

| 配置 | 程序 | 版本 | 链接时间 (UTC) | 工具链 | SHA-256 |
| --- | --- | --- | --- | --- | --- |
| [engine-2017](#engine-2017) | `nanairo.exe`（なないろリンカネーション） | 1.0.0.2 | 2014-09-09 19:27:20 | Visual Studio 2013（链接器 12.0） | 尚未记录 |
| [engine-2017](#engine-2017) | `apeiria.exe`（景の海のアペイリア） | 1.0.3.0 | 2017-11-09 07:06:49 | Visual Studio 2013（链接器 12.0） | `dba4857ac6adb02b453a73694737124725bd4c91a9a7ecd60816fa7266e6317e` |
| [engine-2017](#engine-2017) | `casablanca.exe`（景の海のアペイリア ～カサブランカの騎士～） | 1.0.0.0 | 2017-12-10 14:52:07 | Visual Studio 2013（链接器 12.0） | `4865b23597087c03a4dd7017ced9e5c48e8d4479c923705cd41bd91b4246d716` |
| [engine-2017](#engine-2017) | `kimaten.exe`（きまぐれテンプテーション，带更新 1.04） | 1.0.4.0 | 2019-12-16 04:48:49 | Visual Studio 2013（链接器 12.0） | `36148a0286bd9d31ceaec4323f4be987319bd759e68b5961c59c992b07b54700` |
| [engine-2017](#engine-2017) | `ButterflySeeker.exe`（バタフライシーカー，更新 1.0.1.0） | 1.0.1.0 | 2018-03-27 03:54:10 | Visual Studio 2013（链接器 12.0） | `4eb6b44c84917f37e7e50bf1892ff71b5d91213d8a108bc1851e49929786790a` |
| [engine-2017](#engine-2017) | `ButterflySeeker.exe`（购买者特典剧本补丁） | 1.0.2.0 | 2018-04-23 10:30:16 | Visual Studio 2013（链接器 12.0） | `455c7ae5f9e335d1e7b27ccba1f55c05f701fc7fe6cfb8919c8d0c048e080956` |
| [engine-2017](#engine-2017) | `ChaosNightmare.exe`（バタフライシーカー ～カオスナイトメア～） | 1.0.0.0 | 2018-08-19 22:52:54 | Visual Studio 2013（链接器 12.0） | `89f911d627195c7d9a395adfb786cac439c4861c7fa03cdb7f7cdc08a15a600a` |
| [engine-2017](#engine-2017) | `kotonatsu.exe`（言の葉舞い散る夏の風鈴，盒装版光盘） | 1.0.0.0 | 2018-12-09 23:04:52 | Visual Studio 2013（链接器 12.0） | `f573c3ad5ac4e9424b7cd993e40f67b7ad7346acaa5f7bd8b22cba352e749247` |
| [engine-2017](#engine-2017) | `kotonatsu.exe`（言の葉舞い散る夏の風鈴，更新 1.0.1.0） | 1.0.1.0 | 2018-12-11 04:48:07 | Visual Studio 2013（链接器 12.0） | `16ceb65bcb5e04f63d9d9f83a79234a25c4aab7c6f15b6394db7f2670c7a4cfc` |
| [engine-2017](#engine-2017) | `kanoseka.exe`（缶詰少女ノ終末世界） | 1.0.0.0 | 2019-04-14 20:41:37 | Visual Studio 2013（链接器 12.0） | `326974a0ae9d52dc1ff624d0ffeb36f6dccd7ee34932b1c306fb9007bd5b41ff` |
| [engine-2021](#engine-2021) | `fuyukuru.exe`（ふゆから、くるる。盒装版） | 1.0.0.0 | 2021-09-06 20:52:27 | Visual Studio 2019（链接器 14.29） | `9797a7cb71955c0ddb4b4865e0e592166f82386a5e642bd25072922cf9d6d9fa` |
| [engine-2021](#engine-2021) | `fuyukuru.exe`（盒装版，官方更新 1.01） | 1.0.1.0 | 2021-09-29 05:47:46 | Visual Studio 2019（链接器 14.29） | `b5b163ceb979d9825c6586401da005d51a57f4005a93cf227ca304bf9e831988` |
| [engine-2022](#engine-2022) | `doukyuusei.exe`（同級生 Remake，Steam 版） | 1.0.4.0 | 2022-03-15 07:54:45 | Visual Studio 2017（链接器 14.16） | `9c9841fbca3a422a36f7ddef696f6164b4206ff622ecdb5cc1b4f45c8b231451` |
| [engine-2024-08](#engine-2024-08) | `doujin.exe`（先輩が私の妄想にドージンする） | 1.0.1.0 | 2024-08-30 07:40:15 | Visual Studio 2019（链接器 14.29） | 未记录 |
| [engine-2024](#engine-2024) | `kimaten2.exe`（きまぐれテンプテーション2） | 1.0.0.0 | 2024-10-15 01:13:11 | Visual Studio 2019（链接器 14.29） | `5cbd99107b94befe4935bbb7b8fdd7015d715a795945b434788657dee0a50d29` |
| [engine-2026](#engine-2026) | `fuyukuru.exe`（ふゆから、くるる。下载版，日英中） | 1.0.1.0 | 2026-03-18 14:12:42 | Visual Studio 2022（链接器 14.44） | `eeaf1f25cfcc8105c0d0720a46266815c2bb3ee28696cc1374f863f8cdfdb707` |
| [engine-2026](#engine-2026) | `riruka.exe`（リルカは幾重に夜を彩る，引擎程序在启动器内） | 1.0.1.0 | 2026-03-05 | Visual Studio 2022（链接器 14.44） | `23a8831930f03b38817b363229664af5deb4385cc072ce353c04a0e1dce86de3` |

版本号来自程序的版本资源；引擎本身没有版本号，所以配置按程序的链接年份命名。同一个游戏可能有不同年份的版本：ふゆから、くるる。下载版在 2026 年用比 2021 年盒装版更新的引擎重新链接过。

## 配置的内容

只记录已核对版本之间不同的地方：

| 字段 | 含义 |
| --- | --- |
| `sprites_and_flags` | `Sprite.1`、其他 `Sprite` 调用、`Flag`、`Mouse.4` 和 `Mouse.5` 按 2026 版本的行为处理 |
| `sheet_store` | `Sprite.1` 隐藏创建、用来存放按钮图集的图层 |
| `backlog_voice_end` | 无参数的 `BackLog.3` 结束该条目的语音标记 |
| `movie_2_closes` | `Movie.0` 只接收文件名，`Movie.3` 播放，`Movie.2` 关闭且不返回值 |
| `heffect_sounds` | `HEffect`（类 17）像 `Effect` 一样播放音效 |
| `results` | 返回值与通用列表不同的引擎调用 |

`Game` 命令（类 29）不属于配置：它们属于各个游戏（`crates/silky-runtime/src/games/`）。

## engine-2017

九个程序所用的引擎，都用 Visual Studio 2013 链接。除特别标注外，均从可执行文件读出。

| 程序 | 版本 | 链接时间（UTC） | SHA-256 |
| --- | --- | --- | --- |
| `apeiria.exe`（景の海のアペイリア） | 1.0.3.0 | 2017-11-09 07:06:49 | `dba4857ac6adb02b453a73694737124725bd4c91a9a7ecd60816fa7266e6317e` |
| `casablanca.exe`（景の海のアペイリア ～カサブランカの騎士～） | 1.0.0.0 | 2017-12-10 14:52:07 | `4865b23597087c03a4dd7017ced9e5c48e8d4479c923705cd41bd91b4246d716` |
| `kimaten.exe`（きまぐれテンプテーション，带更新 1.04） | 1.0.4.0 | 2019-12-16 04:48:49 | `36148a0286bd9d31ceaec4323f4be987319bd759e68b5961c59c992b07b54700` |
| `nanairo.exe`（なないろリンカネーション） | 1.0.0.2 | 2014-09-09 19:27:20 | 尚未记录 |
| `ButterflySeeker.exe`（バタフライシーカー，更新 1.0.1.0） | 1.0.1.0 | 2018-03-27 03:54:10 | `4eb6b44c84917f37e7e50bf1892ff71b5d91213d8a108bc1851e49929786790a` |
| `ButterflySeeker.exe`（购买者特典剧本补丁） | 1.0.2.0 | 2018-04-23 10:30:16 | `455c7ae5f9e335d1e7b27ccba1f55c05f701fc7fe6cfb8919c8d0c048e080956` |
| `ChaosNightmare.exe`（バタフライシーカー ～カオスナイトメア～） | 1.0.0.0 | 2018-08-19 22:52:54 | `89f911d627195c7d9a395adfb786cac439c4861c7fa03cdb7f7cdc08a15a600a` |
| `kotonatsu.exe`（言の葉舞い散る夏の風鈴，盒装版光盘） | 1.0.0.0 | 2018-12-09 23:04:52 | `f573c3ad5ac4e9424b7cd993e40f67b7ad7346acaa5f7bd8b22cba352e749247` |
| `kotonatsu.exe`（更新 1.0.1.0） | 1.0.1.0 | 2018-12-11 04:48:07 | `16ceb65bcb5e04f63d9d9f83a79234a25c4aab7c6f15b6394db7f2670c7a4cfc` |
| `kanoseka.exe`（缶詰少女ノ終末世界） | 1.0.0.0 | 2019-04-14 20:41:37 | `326974a0ae9d52dc1ff624d0ffeb36f6dccd7ee34932b1c306fb9007bd5b41ff` |
| `shinsounoise.exe`（シンソウノイズ ～受信探偵の事件簿～） | 1.0.0.0 | 2016-12-27 03:42:07 | `0f2abc62352f2121704b0386b29acb968be1b6221eea4c3732a21bed327f0276` |
| `haitoku.exe`（背徳と欲望の間で ～罪悪に濡れるオンナ～） | 1.0.0.0 | 2020-01-30 08:46:58 | `cf99b72a0cf35eaabc9eddb1b7f2a21d75af21320722bca7dda14ca02318f986` |

`casablanca.exe` 大小为 1,559,040 字节。它的引擎代码和 `apeiria.exe` 相同，所以下面的差异对两者都成立。trace 探针地址只给出 `apeiria.exe`、`casablanca.exe`、`nanairo.exe`、`kimaten.exe`、`ButterflySeeker.exe` 1.0.1.0、`ChaosNightmare.exe`、`kotonatsu.exe` 1.0.1.0 和 `kanoseka.exe` 的。

`kimaten.exe` 大小为 2,039,808 字节。在检查过的几处（图层 5 上的 `Sprite.1`、`BackLog`、`Movie.3`、`HEffect`），它的引擎调用与下表一致；它的 `Game` 命令见 [kimaten1.zh-CN.md](../games/kimaten1.zh-CN.md)。

`nanairo.exe` 的文件大小尚未记录。它有返回值的引擎调用与下表一致；它的 `Game` 命令见 [nanairo.zh-CN.md](../games/nanairo.zh-CN.md)。

`ButterflySeeker.exe` 在 1.0.1.0 中为 2,535,424 字节，1.0.2.0 中为 2,954,240 字节（后者未读取）。它的引擎调用与下表逐个调用一致：图层 5 上的 `Sprite.1` 作为按钮图集的存放处、`BackLog.3`、`BackLog.4` 到 `BackLog.7`、与 2017 相同的 `Movie.0` 到 `Movie.3`、`OneMes.5`、`Save.3`，以及与 `Effect` 相同的 `HEffect`。有四处不同，读自 1.0.1.0：

- `Save.2`、`Save.4`、`Save.5` 和 `Save.6` 按表和键保存脚本字符串变量（`H`）的记录，而不是一个数（`Save.4(表, 键, 个数, 起点)` 保存 `H` 的若干个值，`Save.2(表, 键, 目标)` 把它们复制回来并返回是否有记录，`Save.5(表, 键)` 和 `Save.6(键)` 负责删除）。`BackLog.0` 到 `BackLog.2`、`MesWnd.1`、`Font.0`、`Font.1`、`OneMes.0`、`OneMes.2` 和 `Ui.2` 到 `Ui.4` 无需处理。
- `Save.8` 在这里不返回值（游戏的脚本都不用它）。
- `Sprite.12`（图层）在这里返回值（脚本没有用到）。
- `START.MES` 用 `Sprite.0(4048, 2048, 5)` 创建图层 5，所以存放处宽 2048、高 4048，不是正方形。

它的 `Game` 命令见 [butterflyseeker.zh-CN.md](../games/butterflyseeker.zh-CN.md)。

它的 Fan Disc `ChaosNightmare.exe` 大小为 3,503,104 字节，引擎调用相同，也有同样的四处不同。它的 `Game` 命令新增的部分见 [chaosnightmare.zh-CN.md](../games/chaosnightmare.zh-CN.md)。

`kotonatsu.exe`（言の葉舞い散る夏の風鈴）的程序几乎和 `apeiria.exe` 出自同一份代码。盒装版大小为 1,913,344 字节，1.0.1.0 为 1,912,320 字节。在整个游戏中，它的引擎调用与 silky-rs 按本引擎配置给出的一致；它的 `Game` 命令见 [kotonatsu.zh-CN.md](../games/kotonatsu.zh-CN.md)。

`shinsounoise.exe`（シンソウノイズ ～受信探偵の事件簿～；免 DVD 补丁 `shinsounoise_boot.exe` 与其大小和链接时间戳相同，SHA-256 `1aacb2730833e0bd0ce60a86b45565c9b8bfcbb020f3dc9cb3002211fdaf4c5d`）大小为 1,869,824 字节，比本表其他程序都早。它的 `Game` 命令见 [shinsounoise.zh-CN.md](../games/shinsounoise.zh-CN.md)；标题菜单是它自己的代码（见该页），其余引擎调用就目前读到的脚本来看与本配置一致。

`kanoseka.exe`（缶詰少女ノ終末世界）大小为 1,885,184 字节，约 83 % 的函数与 `kotonatsu.exe` 相同。在全部剧情中，它的引擎调用与 silky-rs 按本引擎配置给出的一致，只有 [kanoseka.zh-CN.md](../games/kanoseka.zh-CN.md#与原版的对照) 列出的几处不同；它的 `Game` 命令也见该页。

### 与 engine-2026 的不同

| 调用 | 本版本 | engine-2026 |
| --- | --- | --- |
| 图层 5 上的 `Sprite.1` | 隐藏创建 2048 像素见方的图层，存放按钮图集（`title_p.akb`），由游戏画面按格子绘制 | 显示图片 |
| 无参数的 `BackLog.3` | 结束该条目的语音标记 | 不这样调用 |
| `Movie.2` | 关闭影片，不返回值（脚本在每次换场后调用） | 播放影片，返回是否播放 |
| `Movie.3` | 返回值 | 不返回值 |
| `Movie.1` | (_, 文件)：开启影片时的动态背景。`.mov` 文件给出流的名字，并说明是否循环 | 不调用 |
| `BackLog.4` 到 `BackLog.7` | 返回值 | 不返回值 |
| `OneMes.5` | 返回值 | 不返回值 |
| `Save.3`、`Save.8` | 返回值 | 不返回值 |
| `HEffect`（类 17） | 在另一组音效通道上播放音效，子命令与 `Effect` 相同（来自脚本） | 相同 |

### 调用记录探针

`apeiria.exe` 的链接地址（映像基址 0x400000），供 `tools/trace/probe.py` 使用（见 [trace.zh-CN.md](../trace.zh-CN.md)）。已在 Wine 下核对前几章。

| 内容 | 地址 |
| --- | --- |
| 脚本操作码分派（操作码 0x18 进入 `native` 处理函数，0x19 进入 `message`） | 0x4b2a95（字节表 0x4b2e34，跳转表 0x4b2d74） |
| `native` 处理函数；弹出类号，再按 类号 − 1 分派 | 0x49e0a0 |
| 断点：类号已弹出，语句的值仍在栈上 | 0x49e103（`eax` = 类号，`esi` = 脚本对象，开头就是它的值栈 vector） |
| 弹出值：复制栈顶的值，每个 0x20 字节；+0 为种类（0 数字，1 字符串），+4 为数字，+8 为 `std::string` | 0x4b2e90 |
| 脚本自身循环的返回地址，在断点处从 `[[ebp]+4]` 读取。一行显示之后，引擎会从别处（返回地址 0x4b78dd）把它的 `Voice.5` 和 `Game.11` 再执行一次，这并不是脚本发出的调用 | 0x4b741a |
| `native` 处理函数刚返回之处，用来读返回值；这里同一循环的返回地址在 `[ebp+4]` | 0x4b2bfb（`edi` = 值栈） |
| `message` 处理函数（在这里下断点可标出每条消息） | 0x4b2c00 |

这个版本的 spec：[`tools/trace/specs/apeiria.json`](../../tools/trace/specs/apeiria.json)。

在一个函数的开头和结尾各下一个断点就能给它计时：用 `--clock` 这样测出了全息面板显示（0x467eb0，结束于 0x4681ab）所用的时间（见 [apeiria.zh-CN.md](../games/apeiria.zh-CN.md)）。

#### casablanca.exe

`casablanca.exe` 的链接地址（映像基址 0x400000）。函数和上面的相同，只是地址不同；栈的布局也相同。

| 内容 | 位置 |
| --- | --- |
| 脚本操作码分派 | 0x4b4445（字节表 0x4b47e4，跳转表 0x4b4724） |
| `native` 处理函数 | 0x49f9c0 |
| `native` 处理函数处的断点：类号已弹出，语句的值仍在栈上 | 0x49fa23（`eax` = 类号） |
| 弹出值 | 0x4b4840 |
| `message` 处理函数（在这里下断点可标出每条消息） | 0x4b45b0 |
| 类 16 `Effect`、17 `HEffect`、18 `Voice`：构造（类分支的 case）、共用的子命令分支 | 0x49fca3, 0x49fcdc, 0x49fd15；0x4adc70（跳转表 0x4add34） |
| `Effect` 和 `HEffect`：方法表、通道列表生成函数；音量读取函数（`HEffect`：`/Config/HEffect/Volume`，默认 90，乘 `/Config/Master/Volume`，换算为 -5000..0（1/100 dB）；小函数 0x4ae990、0x4aec50；音乐 0x494fb0 和语音 0x495190 用同一公式；运行时对 `casablanca.exe` 和 `apeiria.exe` 按增益 10^(att/2000) 处理） | 0x52ea14, 0x52b758；0x4ae700, 0x4ae9c0；0x495050, 0x4950f0 |

这个版本的 spec：[`tools/trace/specs/casablanca.json`](../../tools/trace/specs/casablanca.json)。

#### nanairo.exe

`nanairo.exe` 的链接地址（映像基址 0x400000，版本 1.0.0.2）。函数和上面的相同，只是地址不同；栈的布局也相同（每个值 0x20 字节，+0 为种类，+4 为数字，+8 为 `std::string`，值栈是脚本对象开头的 vector）。尚未在 Wine 下运行过。

| 内容 | 位置 |
| --- | --- |
| 脚本操作码分派（操作码 0x18 进入 `native` 处理函数，0x19 进入 `message`） | 0x492815（字节表 0x492ba4，跳转表 0x492ae4；范围检查和查字节表从 0x492805 开始） |
| `native` 处理函数；弹出类号，再按 类号 − 1 分派（跳转表 0x47eab4，没有字节表） | 0x47e3d0 |
| 断点：类号已弹出，语句的值仍在栈上 | 0x47e43c（`eax` = 类号，`esi` = 脚本对象，开头就是它的值栈 vector） |
| 弹出值：把栈顶的值复制到调用者给的缓冲区并返回它；每个 0x20 字节，+0 为种类，+4 为数字，+8 为 `std::string` | 0x492c00 |
| `message` 处理函数（在这里下断点可标出每条消息） | 0x480410 |

这里类号在断点前一刻读出（0x47e43c 处的 `dec eax` 是分派的第一条指令），弹出函数用 `ecx` 传脚本对象，输出缓冲区放在栈上。这个版本的 spec：[`tools/trace/specs/nanairo.json`](../../tools/trace/specs/nanairo.json)

#### kimaten.exe

`kimaten.exe` 1.0.4.0 的链接地址（映像基址 0x400000）。函数和上面的相同，只是地址不同；栈的布局也相同。已对照反汇编核对。

| 内容 | 位置 |
| --- | --- |
| 脚本操作码分派（操作码 0x18 进入 `native` 处理函数，0x19 进入 `message`，0x1a 进入 `smessage`） | 0x4bd145（字节表 0x4bd4d4，跳转表 0x4bd414），在 0x4bcfe0 这个函数里 |
| `native` 处理函数；弹出类号，再按 类号 − 1 分派（跳转表 0x4a8c8c） | 0x4a8610 |
| `native` 处理函数处的断点：类号已弹出，语句的值仍在栈上 | 0x4a8673（`eax` = 类号，`esi` = 脚本对象，开头就是它的值栈 vector） |
| 弹出值（vector 在 `ecx`，+0 和 +4 为起止指针）：复制栈顶的值，每个 0x20 字节；+0 为种类（0 数字，1 字符串），+4 为数字，+8 为 `std::string`（容量 +0x1c 不超过 15 时文本内联，长度在 +0x18） | 0x4bd530 |
| `message` 处理函数（在这里下断点可标出每条消息） | 0x4aa7b0 |

这个版本的 spec：[`tools/trace/specs/kimaten1.json`](../../tools/trace/specs/kimaten1.json)

#### ButterflySeeker.exe

`ButterflySeeker.exe` 1.0.1.0 链接后的地址（映像基址 0x400000）。函数与上面相同，只是地址不同。值栈是执行对象中的一个 vector（begin 在 +0，end 在 +4）；一个值 0x20 字节，类型在 +0，数字在 +4，`std::string` 在 +8。尚未在 Wine 下运行。

| 内容 | 位置 |
| --- | --- |
| 脚本操作码 switch | 0x4afa25（字节表 0x4afdc4，跳转表 0x4afd04） |
| `native` 处理函数 | 0x49b010 |
| 断点：类已弹出，语句还在栈上 | 0x49b073（`eax` = 类，`esi` = 执行对象） |
| `message` 处理函数（在这里下断点可标出每条消息） | 0x49d1d0 |
| `Game`（类 29）分发函数；命令在 0x48b29d 处的 `edi` 中 | 0x48b270 |

这个版本的 spec：[`tools/trace/specs/butterflyseeker.json`](../../tools/trace/specs/butterflyseeker.json)

#### ChaosNightmare.exe

`ChaosNightmare.exe` 1.0.0.0 链接后的地址（映像基址 0x400000），已在 Wine 下用全部剧情检查。值栈与 `ButterflySeeker.exe` 相同。

| 内容 | 位置 |
| --- | --- |
| 脚本操作码 switch | 0x4b8035（字节表 0x4b83d4） |
| `native` 处理函数 | 0x4a3620 |
| 断点：类号已弹出，语句仍在栈上 | 0x4a3683（`eax` = 类号，`esi` = 执行对象） |
| 脚本自身循环的返回地址，在断点处从 `[[ebp]+4]` 读取；引擎自己的重复调用来自 0x4bcf1d | 0x4bca5a |
| `native` 处理函数刚返回之后，用来读结果 | 0x4b819b（`edi` = 值栈） |
| `message` 处理函数（在此下断点可标记每条消息） | 0x4a57e0 |

这个版本的 spec：[`tools/trace/specs/chaosnightmare.json`](../../tools/trace/specs/chaosnightmare.json)

#### kotonatsu.exe

按链接地址（映像基址 0x400000）给出的 `kotonatsu.exe` 1.0.1.0 中的地址，在 Wine 下用一条完整路线核对过。值栈与 `ButterflySeeker.exe` 相同。

| 内容 | 位置 |
| --- | --- |
| `native` 处理函数中的断点：类别已弹出，语句仍在栈上 | 0x485973（`eax` = 类别，`esi` = 执行对象） |
| 脚本自身循环的返回地址，在断点处从 `[[ebp]+4]` 读取 | 0x49f2da |
| `native` 处理函数刚返回处，用于读取返回值 | 0x49aafb（`edi` = 值栈） |
| `message` 处理函数（在这里下断点可标记每条消息） | 0x487ad0 |

本版本的 spec：[`tools/trace/specs/kotonatsu.json`](../../tools/trace/specs/kotonatsu.json)

#### kanoseka.exe

按链接地址（映像基址 0x400000）给出的 `kanoseka.exe` 1.0.0.0 中的地址，在 Wine 下用全部剧情核对过。值栈与 `ButterflySeeker.exe` 相同。

| 内容 | 位置 |
| --- | --- |
| `native` 处理函数中的断点：类别已弹出，语句仍在栈上 | 0x482e13（`eax` = 类别，`esi` = 执行对象） |
| 脚本自身循环的返回地址，在断点处从 `[[ebp]+4]` 读取 | 0x49c90a |
| `native` 处理函数刚返回处，用于读取返回值 | 0x4980fb（`edi` = 值栈） |
| `message` 处理函数（在这里下断点可标记每条消息） | 0x484f50 |

本版本的 spec：[`tools/trace/specs/kanoseka.json`](../../tools/trace/specs/kanoseka.json)

### 安装文件和存档

`apeiria.exe` 从 `AppData\Roaming\SilkysPlus\apeiria` 读取 `apeiria_inst.xml`，其中 `InstallPath` 没有设置时立即停止；存档和设置在它旁边的 `Save` 文件夹中。`casablanca.exe` 同样从 `AppData\Roaming\SilkysPlus\casablanca` 读取 `casablanca_inst.xml`，它的设置和存档也在旁边的 `Save` 文件夹中（设置文件 `Save\casablanca.xml`）。`kotonatsu.exe` 从 `AppData\Roaming\SilkysPlus\kotonatsu` 读取 `kotonatsu_inst.xml`，存档和设置在旁边的 `Save` 文件夹中；`kanoseka.exe` 同样使用 `AppData\Roaming\SilkysPlus\kanoseka` 中的 `kanoseka_inst.xml`。把那里 `onemes.dat` 的每一位都设为 1 后，按住 Ctrl 就能把剧情快进到要记录的地方。

## engine-2021

ふゆから、くるる。盒装版（仅日文，1.0.0.0 和更新 1.01）。与 engine-2026 的不同在于影片调用（和 [engine-2017](#engine-2017) 相同），另外没有为它启用 `HEffect`：

| 调用 | 本版本 | engine-2026 |
| --- | --- | --- |
| `Movie.0` | (文件) 设置影片 | (通道, 文件) |
| `Movie.3` | 播放影片，返回是否播放 | 不调用 |
| `Movie.2` | 关闭影片，不返回值 | 播放影片，返回是否播放 |

盒装版的图片文件名不带语言后缀（`title_p.akb`，存档画面是 `saveload_p.akb`）；找不到对应语言的文件时，运行时使用不带后缀的文件名。消息窗口的按钮在各自的点击区域内居中，等待标记的位置也不同。见[游戏页面](../games/fuyukuru.zh-CN.md)。

## engine-2022

画面为 1920 x 1080。引擎类暂按 [engine-2026](#engine-2026) 处理（不含 `sprites_and_flags` 和 `HEffect`），从启动到标题菜单，与原版逐个调用一致（见下面的调用记录探针）。

目前看到的与其他版本的不同：

- 文本表：每个脚本每种语言一个 MAP 文件（`X_EN.MAP`、`X_CN.MAP`、`X_TW.MAP`）：u32 条数，然后是这么多对 u32 行号和 u32 偏移，然后是以 0 单元结尾的 UTF-16 行。脚本本身不带文本，`Game.24` 按行号显示一行（见游戏页面）。
- 消息文字用位图字体：`font_han.akb`（半角，20 x 40 格）、`font_han_i.akb`（同样的字母，斜体）和 `font_zen.akb`（全角，40 x 40 格），每行 20 格，顺序与 `font_han.map`、`font_zen.map` 相同（u16 个数，然后是这么多个 UTF-16 字符）。
- `update.arc` 存放各个档案中文件的较新版本，优先读取。
- 动画调用与 2017、2021 版相同：`Movie.0` 只取文件名，`Movie.3` 播放并返回是否被中途跳过（脚本会保存这个结果），`Movie.2` 关闭。
- 简体中文图片以 `_ch` 结尾（`title_bg_ch.akb`），文本表则用 `_cn`。

### 调用记录探针

程序链接地址（映像基址 0x400000），供 `tools/trace/probe.py` 使用（见 [trace.zh-CN.md](../trace.zh-CN.md)）。已在 Wine 下核对从启动到第一次自由行动的部分，用的是这个版本不带 DRM 外壳的副本（除代码外，各节逐字节相同）。

| 内容 | 地址 |
| --- | --- |
| 脚本操作码分派（操作码 0x18 进入 `native` 处理函数） | 0x461a1f（字节表 0x463434，跳转表 0x463374） |
| `native` 处理函数；弹出类号 | 0x43fa30 |
| 断点：类号已弹出，语句的值仍在栈上 | 0x43fa7e（`esi` = 类号，`[ebp-0xb8]` = 值栈，一个 vector） |
| 脚本自身循环的返回地址，在断点处从 `[[ebp]+4]` 读取。一行显示之后，引擎会从别处（返回地址 0x4ed70d）把它的 `Voice.5`、`Game.22` 和 `Game.24` 再执行一次，这并不是脚本发出的调用 | 0x4ed04a |
| `native` 处理函数刚返回之处，用来读返回值；这里同一循环的返回地址在 `[ebp+4]` | 0x462547（`edi` = 值栈） |
| 弹出值：与 [engine-2026](#engine-2026) 相同的 0x4c 字节的值 | 0x463490 |

这个版本的 spec：[`tools/trace/specs/doukyuusei.json`](../../tools/trace/specs/doukyuusei.json)。

`Game.10(1, 18)` 在程序中什么也不做，并把它的 1 留在栈上，所以原版之后的调用前面会多一个 1，直到脚本返回。运行时则取走整条语句。

录这个游戏时要开着影片。`/Config/Movie/Play` 为 0 时，脚本会用 `title_s_bg.akb` 代替片头影片；而文件里没有这张图（只有 `title_s_bg_en.akb` 等各语言版本），程序会报打开文件错误并停住。运行时则没有这张图也会继续。

## engine-2024

きまぐれテンプテーション2。影片调用与 engine-2026 相同；没有为它启用 `HEffect`。见[游戏页面](../games/kimaten2.zh-CN.md)。

| 调用 | 本版本 | engine-2026 |
| --- | --- | --- |
| `Sprite.1` | 载入标题画面的按钮图集，由标题画面按格子绘制 | 显示图片 |
| 其他 `Sprite` 调用、`Flag`、`Mouse.4`、`Mouse.5` | 尚未在这个版本上核对：不套用 2026 版本的处理 | 按该版本读出的行为处理 |

## engine-2024-08

`doujin.exe` 1.0.1.0（先輩が私の妄想にドージンする）中的引擎，2024-08-30 07:40:15 UTC 用 Visual Studio 2019（链接器 14.29）链接。大小和 SHA-256 尚未记录：读取的副本不是原样发行的文件。配置是 `crates/silky-format/src/engine.rs` 中的 `ENGINE_2024_08`。内容读自可执行文件，并与脚本中的用法核对过。

它采用 [engine-2017](#engine-2017) 的返回值、语音结束和 `HEffect`，以及 [engine-2026](#engine-2026) 的影片调用和 `Sprite.1`。它与其他配置都不完全相同。

### 与 engine-2026 的不同

| 调用 | 本版本 | engine-2026 |
| --- | --- | --- |
| 不带参数的 `BackLog.3` | 结束该条目的语音标记 | 不这样调用 |
| `BackLog.4` 到 `BackLog.7` | 返回一个值 | 不返回值 |
| `OneMes.5` | 返回一个值 | 不返回值 |
| `Save.3` | 返回一个值 | 不返回值 |
| `HEffect`（类 17） | 像 `Effect` 一样播放声音 | 相同 |
| `Movie` | 与 engine-2026 相同 | |
| `Sprite.1` | 与 engine-2026 相同：显示图片；没有图集存放层 | |

脚本没有用到 `BackLog.4` 到 `BackLog.7`、`OneMes.5` 和 `Save.3`，这些返回值只是从可执行文件中读出的。`Sprite`、`Flag` 和 `Mouse.4` 的参数个数与 engine-2026 相同。

### 调用记录探针

`doujin.exe` 的链接地址（映像基址 0x400000，版本 1.0.1.0），供 `tools/trace/probe.py` 使用（见 [trace.zh-CN.md](../trace.zh-CN.md)）。函数和 [engine-2026](#engine-2026) 相同，只是地址不同。在 Wine 下第一次运行记录了 538 个调用（到最初几句有配音的台词为止）；之后的改动是从代码里读出的，还没有运行过。

| 内容 | 位置 |
| --- | --- |
| 脚本操作码分派（操作码 0x18 进入 `native` 处理函数，0x19 进入 `message`，0x1a 进入 `smessage`） | 0x448322（字节表 0x44a0a4，跳转表 0x449fe4） |
| `native` 处理函数；弹出类号，再按 类号 - 1 分派（跳转表 0x42cae4）。它只被脚本的操作码分派调用，脚本自己的循环和引擎自己运行脚本时都经过它（见下） | 0x42bc40 |
| 断点：类号已弹出，语句的值仍在栈上（`esi` = 类号，`[ebp-0x124]` = 脚本对象，开头就是它的值栈 vector） | 0x42bc94 |
| 弹出值：把栈顶的值复制到调用者给的缓冲区并返回它；每个 0x4c 字节，+0 为种类（0 数字，1 字符串），+4 为数字，+0xc 为 `std::string` | 0x44a100 |
| `message` 和 `smessage`：编号从脚本读出，在这些位置 `ecx` 里 | 0x448e8f、0x448f6b |
| 脚本解释器（把一个脚本运行到它的 `ret`），含操作码分派的函数 | 0x448160 |
| 脚本自己的循环的返回地址，在断点处读 `[[ebp]+4]`：解释器由应用文档对象的一个方法调用（0x49eca5 处的 call，方法 0x49ec60） | 0x49ecaa |
| 引擎自己运行脚本时的返回地址：解释器由“运行脚本直到程序结束”的循环调用（0x49f468 处的 call，循环 0x49f400）。这个循环运行挂在窗口上的脚本（0x49f340）和嵌在脚本里的文本块（0x42dd1a 处的 call） | 0x49f46d |
| 文本出口：操作码 `push.cs`（0x0a，处理函数 0x448215 和 0x42cd70）和 0x0b 把一行文本交给这个函数，它把文本记入回想条目并显示在消息窗口里。文本不在值栈上。值按值传递：进入时它的 `std::string` 在 `[esp+8]` | 0x42cf20 |

弹出函数用 `ecx` 传脚本对象，输出缓冲区放在栈上。

这个版本的 spec 做了三件事：

- **字符串是 UTF-8。** 引擎压入脚本里的 Shift-JIS 文本时会把它转成 UTF-8，所以探针从内存读到的字符串（`Voice.5` 的文件名、`Game.11` 的名字）是 UTF-8，spec 写了 `"encoding": "utf-8"`。按 Shift-JIS 读，`【小桃】` 会变成 `縲仙ｰ乗｡�縲�`。
- **原版一侧的 `BackLog.3` 没有参数。** 脚本里它的参数是一行 `push.cs` 文本，而这个操作码不往值栈压东西：文本交给 0x42cf20 处的文本出口，`BackLog.3`（处理函数 0x43c5ba）什么也不读。spec 在文本出口读文本（`hold`：这个断点不记录调用，只保存读到的值），再交给下一个 `BackLog.3`（`carry`），这样该调用的参数就是文本，与运行时的 trace 一致。
- **引擎自己运行的调用被排除。** 一句台词的 `MesWnd.3` 之后、下一句之前，原版会用同样的值再记录一次 `Voice.5` 和 `Game.11`，而脚本在那里没有对应语句（有配音的台词一次 `Voice.5`，有说话人的台词一次 `Game.11`）。它们经过同一个 `native` 处理函数，但由 0x49f400 处的循环运行，不是脚本自己的循环；[engine-2026](#engine-2026) 里也有同样的情况（见该页）。`only` 只保留返回地址（在 `[[ebp]+4]` 读）是脚本自己的循环 0x49ecaa 的调用。Wine 下的一次运行已确认：去掉 `only`，在断点里加 `"pc": "[[ebp]+4]"` 后，有配音台词的文本等待之后重复出现的 `Voice.5` 和 `Game.11` 带 0x49f46d，其余调用都是 0x49ecaa。
- **`message` 和 `smessage` 丢弃保存的文本。** 文本等待之后引擎会重跑上一页的语句，这次重跑也会命中 `text`，所以 `drop` 在下一页的文本保存之前清掉这些行。

这个版本的 spec：[`tools/trace/specs/doujin.json`](../../tools/trace/specs/doujin.json)

### 影片调用

程序用自己的 DirectShow 类播放影片，而不是运行时能指名的某个库。`Movie.0(模式, 文件)` 立即开始播放，`Movie.2` 等到影片结束或被输入打断，输入打断返回 1，播完返回 0（没有影片在播时也返回 0），`Movie.1` 停止；子命令 3 到 7 负责暂停、继续和设置音量。以下为 `doujin.exe` 链接后的地址：

| 内容 | 地址 |
| --- | --- |
| `Movie` 分派函数（`CFuncExec` 槽 0），子命令 0 到 7 的跳转表 | 0x43f3a0，0x43f6fc |
| `Movie.0`：读取文件和模式，开始播放 | 0x43f3f7 |
| `Movie.2`：等待循环，输入打断时答 1（0x43f80a 到 0x43f843），播完时答 0（0x43f8c8 到 0x43f8dc） | 0x43f720 |
| 等待循环使用的输入查询（代码 0x100、0x101、0x103），以及它同时检查的窗口标志字（位 0x800） | 0x427660，偏移 0x1058 |
| 启动时读取的设置：`/Config/Movie/Play`、`/Config/Movie/VSync`、`/Config/Movie/MoveMovie` | 0x425da1，0x425e54，0x4260c9 |

## engine-2026

ふゆから、くるる。下载版中的引擎：`fuyukuru.exe` 1.0.1.0，含日文、英文和中文，2026-03-18 用 Visual Studio 2022 链接，SHA-256 `eeaf1f25cfcc8105c0d0720a46266815c2bb3ee28696cc1374f863f8cdfdb707`。

这是基础配置：`crates/silky-runtime/src/host.rs` 中的引擎类最初就是按这个版本写的，未知游戏也使用它。各个类的处理见 [engine.zh-CN.md](../engine.zh-CN.md)。它的影片调用和 [engine-2024](#engine-2024) 相同，而不是同一游戏 2021 年盒装版（[engine-2021](#engine-2021)）的那一套。

### 调用记录探针

程序链接地址（映像基址 0x400000），供 `tools/trace/probe.py` 使用（见 [trace.zh-CN.md](../trace.zh-CN.md)）。已在 Wine 下核对从启动到剧情开头几行的部分。

| 内容 | 地址 |
| --- | --- |
| 脚本操作码分派（操作码 0x18 进入 `native` 处理函数） | 0x44ae7c（字节表 0x44cac4，跳转表 0x44ca04） |
| `native` 处理函数；弹出类号，再按 类号 − 1 分派（表 0x430458） | 0x42f8e0 |
| 断点：类号已弹出，语句的值仍在栈上 | 0x42f941（`esi` = 类号，`[ebp-0x58]` = 脚本对象，其值栈是一个 vector） |
| 弹出值：复制栈顶的值，每个 0x4c 字节；+0 为种类（0 数字，1 字符串），+4 为数字，+0xc 为 `std::string` | 0x44cb20 |
| 类 25（`Xml`）等几个类在分派内部直接处理，不经过各自的 `CFunc` 对象 | 0x42ffd9 |
| 脚本自身循环的返回地址，在断点处从 `[[ebp]+4]` 读取。新的一行开始时，引擎会从别处（返回地址 0x4a9b80）把上一行的 `Voice.5` 和 `Game.23` 再执行一次，这并不是脚本发出的调用 | 0x4a93c0 |
| `native` 处理函数刚返回之处，用来读返回值；这里同一循环的返回地址在 `[ebp+4]` | 0x44b77e（`edi` = 值栈） |

这个版本的 spec：[`tools/trace/specs/fuyukuru.json`](../../tools/trace/specs/fuyukuru.json)。

关掉影片（`/Config/Movie/Play` 为 0）时，脚本会用一张静止图代替影片，而其中有些图并不在文件里：`fk004a.mes` 的第一个奔跑场景要的是 `run00.akb`，文件里只有 `RUN00.VSD`，程序会报 “File open error” 并停住。要录到这之后，就得开着影片。运行时则没有这张图也会继续。

## 添加版本

读取 PE 头偏移 8 处的时间戳、文件大小和版本资源，在 `BUILDS` 中添加一个 `Build`，并指定它符合的配置。如果它和所有配置都不同，就新建一个配置，并在这里添加页面或小节。
