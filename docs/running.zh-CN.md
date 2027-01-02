# 运行

[English](running.md) | 简体中文

## 构建

需要 Rust 1.88 或更新版本。E-mote 播放器是子模块，克隆时加 `--recursive`，或先拉取它。

```sh
git submodule update --init
cargo build --release
cargo test --workspace
```

生成的程序位于 `target/release`。每次推送后 CI 都会构建 Windows 版程序（`silky-rs-windows` 构件）；打标签的 Release 附带所有平台的构建。Android 和 iOS 应用见 [mobile.zh-CN.md](mobile.zh-CN.md)。

### ASF 影片（可选）

《先輩が私の妄想にドージンする》的影片是 ASF 文件（VC-1 视频、WMA Pro 声音），内置的 MPEG-1 解码器读不了。`silky-runtime` 的 `ffmpeg` 功能（由 `silky-player` 和 `silky-run` 转发）用静态链接的精简版 FFmpeg（仅 LGPL）解码它们。该功能默认关闭；关闭时构建不变，这些影片会被跳过。

```sh
tools/ffmpeg/build.sh                            # 获取 FFmpeg n7.1 并安装到 target/ffmpeg
cargo build --release --features silky-player/ffmpeg,silky-run/ffmpeg
```

`tools/ffmpeg/build.sh [前缀]` 需要 git、make 和 C 编译器（找到 nasm 时会使用）；`FFMPEG_SRC=<目录>` 改为构建已有的源码树，而不是下载。cargo 构建会在 `target/ffmpeg` 或 `SILKY_FFMPEG_DIR` 中找这些库，找不到时报错并指出该脚本。这些库合计约 23 MB。

## silky-player

```sh
silky-player <游戏目录>                    # 游戏的第一种语言
silky-player <游戏目录> --lang zh-hans     # 简体中文（或 1）
silky-player <游戏目录> --font msyh.ttc --font arial.ttf
```

存档保存在 Windows 的 `%APPDATA%\silky-rs\<游戏目录名>`（macOS 为 `~/Library/Application Support/silky-rs/...`，其他系统为 `$XDG_DATA_HOME/silky-rs/...` 或 `~/.local/share/silky-rs/...`），可用 `--saves <目录>` 指定其他位置。不指定 `--font` 时，播放器会先在 Windows 字体目录中查找游戏设置里使用的字体（按语言用 Arial、微软雅黑、微软正黑体或 MS Gothic），再查找 macOS 和 Linux 上的常见字体。单击、回车或空格继续；按住 Ctrl 会快进文字，未读文字也会跳过；右键隐藏对话框（可在设置中更改）；滚轮向上打开回想记录，滚轮向下继续（文字还没显示完时先显示整句）；Esc 关闭画面或结束视频。なないろリンカネーション 有原版的窗口菜单（Windows 上在窗口里，macOS 上在菜单栏里，Linux 上没有）和窗口标题，关闭按钮会先询问是否退出；见[它的页面](games/nanairo.zh-CN.md#窗口菜单窗口标题和关闭按钮)。两作きまぐれテンプテーション也一样（[按键和菜单](games/kimaten1.zh-CN.md#菜单栏与按键)）。原版可以用方向键在按钮间移动指针、用回车点击的地方，播放器也可以；在《同級生》里方向键还能在地图上移动主角（按住 Shift 或 Ctrl 走得更快）。播放器通过 wgpu（Metal、Vulkan、D3D12）在 GPU 上合成画面：运行时记录每帧要绘制的内容，由 `silky_runtime::compose` 按窗口尺寸绘制，图片、字形和 E-mote 模型都保留在 GPU 上。加 `--software`（或机器没有可用的 GPU）时改为软件绘制。`--trace <文件>` 在关闭窗口时把这次会话的引擎调用写入记录文件（见 [trace.zh-CN.md](trace.zh-CN.md)）。

## silky-tool

凡是写游戏目录的地方，也可以写[光盘镜像](#光盘镜像)。

```sh
silky-tool info  <游戏目录>                      # 封包与文件数量
silky-tool check <游戏目录> [--images]           # 解码全部脚本、MAP 和图片
silky-tool dis   <游戏目录> FK001.MES            # 反汇编脚本
silky-tool map   <游戏目录> FK001.MAP --section 1
silky-tool akb   <游戏目录> TITLE_BG_01.AKB title.png
silky-tool ls      <封包.arc>
silky-tool extract <封包.arc> <输出目录>
silky-tool disc    <镜像.iso> -o <输出目录>      # 解开光盘镜像
```

## silky-run

```sh
silky-run trace <游戏目录>                           # 启动过程，直到标题菜单
silky-run trace <游戏目录> --result 29.110=1         # 在标题菜单选择“开始”
silky-run trace <游戏目录> --result 29.110=1 --text-only --lang zh-hans --max-calls 50000
silky-run trace <kimaten2 目录> --result 29.110=1 --result 29.42=1,2 --result 29.43=1 --text-only
```

```sh
silky-run snap <游戏目录> --out snaps --font DejaVuSans.ttf --lines 0,10,50
silky-run snap <游戏目录> --lang 1 --font msyh.ttc --lines 170
silky-run snap <游戏目录> --lines 99999999 --path 0,1,1   # 把一条路线玩到结局
silky-run snap <游戏目录> --title 257 --lines 0,20,60   # 先輩が私の妄想にドージンする：从鉴赏页打开同人志
```

```sh
silky-run snap <游戏目录> --path 0,1 --lines 300 --trace run.json   # 同时写出调用记录
silky-run play <游戏目录> --plan room.json --shots shots            # 照着计划点击（见 trace.zh-CN.md）
silky-run diff good.json run.json --max 5                           # 两份记录从哪里开始不同
```

`snap` 用 `silky-runtime` 运行游戏，把标题画面和指定的对话行（从游戏第一行开始计数）保存为 PNG（高 1080 像素，可用 `--height` 改）。字体不属于游戏文件，需要用 `--font` 传入一个或多个字体，按回退顺序排列；不提供字体时画面中不绘制文本。`--path` 按顺序给出前几个选项的选择（之后的选项按 `--choose`）；指定它时，游戏回到标题画面即停止运行，每段视频结束后停留的画面也会保存。`--plays N` 让运行经过 N 次回到标题，路径接着用，系统数据也会保留。`--xml 路径=值`（可重复）预设原版配置中的一个值：`--xml /Config/Movie/Play=0` 关掉影片。其余选项见 `silky-run snap --help`。

有些游戏光靠路径还不够：

- 《ふゆから、くるる。》：`--path 1` 和 `--path 0,0` 通往两个坏结局，`--path 0,1,0` 和 `--path 0,1,1` 通往真结局，包括片尾视频和结束画面。
- 《きまぐれテンプテーション2》：`--actions` 指定前几个行动菜单要选的按钮（之后的菜单轮流选还没做过的），地图则前往第一个还没做过的地点；前五个菜单和地图保存为 `actionsN.png` 和 `mapN.png`。程序不知道调查的正确答案，因此可能在某个调查里绕圈。
- 《バタフライシーカー》：`snap` 按脚本的答案表回答搜查选择和填空谜题，各保存前三次的 `searchNa/b.png` 和 `fillblankNa/b.png`（作答前后）。`--skip-deductions` 则在推理画面的 skip 可用时直接按它。[游戏页面](games/butterflyseeker.zh-CN.md#跳过与第六章)里的长路径配合 `--plays` 到达第六章。

`trace` 不执行任何引擎函数，只记录每次调用及其参数，最多 `--max-calls` 次（默认 2000）。脚本会用到返回值的调用默认返回 0，可以用 `--result 类.子命令=值` 指定；给出多个值时（`29.42=1,1,2`），后续的调用依次取用，最后一个值一直保留。选项（`Game.20`）由 `--choose` 决定，从 0 开始计数（默认第一个）。`--lang` 可取 `en`、`zh-hans`、`zh-hant` 或 `ja`（0、1、2 仍表示 `.MAP` 的分区）；每个游戏只提供它有文本的语言：《ふゆから、くるる。》为英文和简繁中文，《きまぐれテンプテーション2》为日文。在《きまぐれテンプテーション2》中，`29.42` 回答行动菜单，`29.43` 回答地图。

`snap --trace <文件>` 和 `trace --out <文件>` 把这次运行的引擎调用写入记录文件；`diff` 比较两份记录并指出从哪里开始不同，第一份视为正确的一方。调用记录、文件格式和原版程序的探针见 [trace.zh-CN.md](trace.zh-CN.md)。

## 光盘镜像

```sh
silky-player game.iso
```

包装版光盘里，安装程序旁边就有一个装好的游戏目录（`image`），所以光盘镜像不用安装就能玩。程序从镜像的根目录起逐层查找，第一个有 `Patch.xml`、`FileInfo.xml` 或 `Script.arc` 的目录就是游戏目录。能读 ISO 9660（含 Joliet 文件名）和 UDF 格式、2048 字节扇区的镜像；`.mdf`、`.bin` 和压缩过的镜像不行。存档目录用镜像的文件名命名，不带扩展名。

后来发布的更新不在镜像里。要玩更新后的版本，先用 `silky-tool disc` 解开镜像，再把更新的文件复制到游戏目录。

## 嵌入

`silky-runtime::Session` 持有一个运行中的游戏（解释器、运行时、渲染器和界面），接收指针、按键和时钟输入；桌面播放器以及以后的嵌入方式只负责转发输入并显示它的画面。
