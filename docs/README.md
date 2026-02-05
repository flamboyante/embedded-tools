# 项目说明

多功能串口助手（Tauri v2）。

## 快速开始
- 安装 Tauri CLI：
  - Rust 方式：`cargo install tauri-cli`
  - npm 方式：`npm install -D @tauri-apps/cli`
- 启动开发：
  - `cargo tauri dev`
  - `npm run tauri dev`

## 前端入口
- `src/legacy`：复用 Fluent Light 风格的静态页面。
- `src/tailwind`：Tailwind 版本（需要先 `npm run build:tailwind`）。

## 主要功能（阶段 1）
- 端口扫描/打开/关闭/写入
- 读线程事件推送（`serial-data`）
- HEX/ASCII 发送与接收显示
- 发送历史（本地存储）与循环发送
- 日志导出（Tauri 环境落盘）

## 文档
- 架构说明：`docs/ARCHITECTURE.md`
- 串口模块：`docs/SERIAL_MODULE.md`
- 插件接口：`docs/PLUGIN_API.md`
