# sing-box Tray

一个基于 Tauri 2 的 Windows 托盘小工具，用来管理通过 `sing-box run` 启动的 sing-box 进程。

## 目前功能

- 托盘图标
- 托盘菜单
  - 启动 sing-box
  - 停止 sing-box
  - 显示面板
  - 退出程序
- 简单状态面板
  - 显示 sing-box 当前状态（运行中 / 已停止）
  - 显示当前受管进程 PID
- 启动命令为 `sing-box run`
- 如果检测到配置文件存在，会自动按 `sing-box run -c <配置路径>` 启动

## 使用方式

### 1. 准备 sing-box

确保下面两类配置可用：

### 可执行文件

- `sing-box.exe` 已加入 Windows PATH
- 或者为这个应用设置环境变量 `SINGBOX_PATH`，指向你的 sing-box 可执行文件

示例：

```powershell
$env:SINGBOX_PATH = "C:\\tools\\sing-box\\sing-box.exe"
```

如果没有设置 `SINGBOX_PATH`，程序默认直接执行：

```powershell
sing-box run
```

### 配置文件

你也可以设置环境变量 `SINGBOX_CONFIG` 指向配置文件：

```powershell
$env:SINGBOX_CONFIG = "C:\\path\\to\\config.json"
```

如果没有设置 `SINGBOX_CONFIG`，程序默认会优先尝试当前目录下的 `config.json`。
如果该文件存在，启动命令会变成：

```powershell
sing-box run -c config.json
```

### 2. 开发运行

```bash
npm install
npm run tauri dev
```

### 3. 打包

```bash
npm run tauri build
```

生成的 Windows 可执行文件会在 Tauri 构建输出目录中。

## 使用说明

- 启动程序后，主窗口默认会隐藏，只保留托盘图标。
- 托盘右键菜单可以启动和停止 sing-box。
- 左键点击托盘图标可以重新打开控制面板。
- 退出程序时，会尝试同时停止当前由本程序启动的 sing-box 子进程。

## 当前实现说明

- 当前只管理“由本程序启动”的 sing-box 进程。
- 如果你手动在别处启动了 sing-box，这个托盘工具不会自动接管那个已有进程。
- 当前停止逻辑使用的是直接结束受管子进程，适合先做最小可用版本。
- 当前界面只展示路径，不提供图形化修改；路径通过环境变量控制，先保持简单稳妥。
- 如果你之后想加这些能力，我可以继续补：
  - 配置文件路径选择
  - 自定义启动参数
  - 开机自启
  - 自动检测现有 sing-box 进程
  - 日志查看窗口
  - 更优雅的停止信号

## WSL / Linux 环境说明

这个项目的目标是 Windows 托盘程序。

在 WSL 或普通 Linux 下，你可以编辑代码，但未必能直接完成 Windows GUI 打包，常见原因包括：

- 缺少 Tauri 的 Linux 桌面依赖
- 缺少 WebView / GTK 相关依赖
- Windows 目标构建链未配齐

所以当前更推荐的方式是：

- 在 `/mnt/d/WorkSpace/singbox-tray` 里继续开发
- 最终回到 Windows 主机环境中执行 `npm run tauri build`

## 生成 Windows 可执行程序

由于我当前在 WSL 环境里，且没有可用的 Windows 配对 node 主机，不能直接替你在 Windows 主机侧完成 GUI 打包。

但项目已经放在 Windows 可访问路径：

```text
D:\WorkSpace\singbox-tray
```

你只需要在 Windows PowerShell 里执行：

```powershell
cd D:\WorkSpace\singbox-tray
npm install
npm run tauri build
```

正常情况下，生成的 exe 会在类似下面的位置：

```text
src-tauri\target\release\singbox-tray.exe
```

如果 Tauri 选择 bundle 产物，也可能出现在：

```text
src-tauri\target\release\bundle\
```

## 项目位置

```text
/mnt/d/WorkSpace/singbox-tray
```
