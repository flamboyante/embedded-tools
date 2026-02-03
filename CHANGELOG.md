# 项目改动记录

> 持续记录每次主要改动，按时间倒序补充。

## 2026-02-03
- 修复 Tauri Windows 运行所需图标：新增 `src-tauri/icons/icon.ico`（标准 ICO）。
- Tauri v2 最小骨架（`src-tauri`）与说明文档 `docs/TAURI_SETUP.md`。
- 前端交互增强：发送/循环发送、接收区过滤/搜索、日志导出、串口选择与状态更新。
- 增加 VSCode 工作区编码设置 `.vscode/settings.json`，优先使用 UTF-8。
- 新增前端使用说明 `docs/FRONTEND.md`。
- 采用全局 Node.js LTS（v24.13.0，winget OpenJS.NodeJS.LTS），用于前端构建。
- 新增全局 Node 安装/卸载说明 `docs/NODE_GLOBAL.md`。
- Tailwind 构建链路：`tailwind.config.js`、`postcss.config.js`、`src/tailwind/input.css`、`src/tailwind/styles.css`。
- Tailwind 版前端使用 legacy HTML/JS 作为基础。
- 提供本地便携式 Node 脚本：`scripts/install-node.ps1`、`scripts/use-node.ps1`，并补充 `docs/NODE_SETUP.md`。
- `.gitignore` 忽略 `.tools/`。
- 初始化仓库与基础目录结构。
- 复制 `fluent_light_theme` 到 `src/legacy`。
- 创建项目设计文档 `PROJECT_DESIGN.md`。
