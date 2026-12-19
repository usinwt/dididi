# Rust Alarm

一个跑在 Windows 上的命令行闹钟。到点弹窗 + 提示音，点确定即停止。

用 Rust 写的，只依赖 `chrono`（算时间）和 `windows-sys`（调系统弹窗），编译出来是个 exe，不用装运行时。

## 下载

去 [Releases](../../releases) 下载 `alarm.exe`，双击或命令行运行都行。

没 release 的话：点本仓库 **Actions** → **Build Windows exe** → 最新一次运行 → 底部 Artifacts 里的 `alarm-windows-x64`。

> 第一次运行 Windows 可能提示「Windows 已保护你的电脑」，点「更多信息」→「仍要运行」即可。没有数字签名，正常现象。

## 用法

```bat
alarm.exe 07:30 "起床"
```
今天 07:30 提醒。如果这个时间点已经过了，自动顺延到明天。

```bat
alarm.exe --in 25m "番茄钟结束"
alarm.exe --in 90s "水烧开了"
alarm.exe --in 2h "开会"
```
从现在起多久之后提醒。`s`=秒，`m`=分，`h`=小时。

```bat
alarm.exe
```
不带参数进入交互模式，按提示输入时间和内容。

```bat
alarm.exe --help
```
看帮助。

运行后会每秒刷新倒计时。按 `Ctrl+C` 取消。到点的弹窗是置顶的，会一直响，直到你点「确定」。

## 自己编译

需要 Rust 工具链（[rustup](https://rustup.rs/)）：

```bat
cargo build --release
```
产物在 `target\release\rust-alarm.exe`。

## 说明

- 提醒音是系统 `MB_ICONEXCLAMATION` 提示音，不依赖外部音频文件。
- 弹窗是原生 Win32 `MessageBoxW`，不依赖任何 GUI 框架。
- 想加功能（重复提醒、贪睡、托盘图标）直接提 issue 或改 `src/main.rs`。
