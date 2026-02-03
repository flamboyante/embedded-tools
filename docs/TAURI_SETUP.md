# Tauri v2 接入说明

本阶段先建立 Tauri v2 的最小骨架，前端使用 `src/legacy` 作为静态资源入口。

## 当前配置
- Tauri 配置：`src-tauri/tauri.conf.json`
- 前端目录：`src/legacy`
- 窗口标题：串口通信工具

## 运行方式（需要先安装 Tauri CLI）
可选方式：
1) 使用 Cargo 安装（Rust 方式）：
```
cargo install tauri-cli
```
2) 使用 npm 安装（Node 方式）：
```
npm install -D @tauri-apps/cli
```

说明：
- 两种方式可以同时存在，不冲突；运行时选其一即可。
- `cargo tauri` 只在 Cargo 方式安装后可用。
- `npx tauri` / `npm run tauri` 只在 npm 方式安装后可用。

安装后执行：
```
# 方式一：Cargo
cargo tauri dev

# 方式二：npm
npm run tauri dev
```

## 说明
- 当前 `devUrl` 设为 `http://localhost:1420`，后续接入 Vite 或静态服务时再调整。
- 当前 `bundle.active` 为 `false`，避免缺少图标影响打包流程。

## 下一步计划
- 建立前端与 Rust 的命令通信（invoke + event）。
- 串口模块以 Rust 结构体 + 事件推送组织。
