# Node 全局安装记录与回退

本项目允许使用全局 Node，已选择全局方案，便于现代前端工具链（Tauri/Vite/Tailwind）快速运行。

## 已安装内容（全局）
- Node.js LTS：v24.13.0
- 安装来源：winget 包 `OpenJS.NodeJS.LTS`
- 全局 npm 包：无（未额外安装）

## 验证方式
```
node --version
npm --version
```
> 若当前终端找不到 `node`，请重开终端，或临时执行：
> `set PATH=C:\Program Files\nodejs;%PATH%`（cmd）

## 完全卸载与回退
1) 使用 winget 卸载
```
winget uninstall -e --id OpenJS.NodeJS.LTS
```
2) 检查并删除安装目录（若仍存在）
```
C:\Program Files\nodejs
```
3) 清理用户级 npm 目录（可选）
```
%AppData%\npm
%AppData%\npm-cache
```
4) 检查环境变量 PATH，移除可能残留的 `C:\Program Files\nodejs`。

## 本地方案（可选）
如果你不希望全局安装，可切换为项目内本地方案：
- 参见 `docs/NODE_SETUP.md`（使用 `.tools/` 目录的便携式 Node）。
