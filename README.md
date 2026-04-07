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
- 启动命令固定为 `sing-box run`

## 使用方式

### 1. 准备 sing-box

确保下面两种方式至少满足一种：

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

## 项目位置

```text
/mnt/d/WorkSpace/singbox-tray
```
