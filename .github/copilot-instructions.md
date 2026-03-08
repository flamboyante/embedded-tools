<!-- Copilot / AI agent 指南 for Serial Assistant (简明版) -->

# 目标
为 AI 编码助手提供足够的项目上下文，使其能快速完成小到中等范围的开发任务：修改 Rust 后端命令、添加协议解析插件、调整前端构建流程与编写/运行测试。

# 快速一览（大图）
- 桌面应用：Tauri v2，后端用 Rust (目录 `src-tauri/src`)；前端有两套：`src/legacy`（复用 fluent_light_theme）与 `src/tailwind`（Tailwind 重写）。
- 后端职责：串口设备管理（扫描/打开/读/写/参数）、导出日志、提供插件/解析器接口（trait）、事件推送给前端。
- 关键交互：前端通过 Tauri `invoke` 调用后端命令；后端通过 `app.emit("serial-data", ...)` 推送接收数据事件。

# 主要文件（举例）
- 后端启动与命令注册：src-tauri/src/main.rs
- 串口实现：src-tauri/src/serial/mod.rs（读线程、emit `serial-data`、open/close/write）
- 存储/导出日志：src-tauri/src/storage.rs（命令 `export_log`）
- 协议解析接口示例：src-tauri/src/plugins/mod.rs（`ProtocolParser` + `DummyParser`）
- Tauri 配置：src-tauri/tauri.conf.json（frontendDist & devUrl）
- Cargo 依赖：src-tauri/Cargo.toml（依赖 `serialport`, `tauri` 等）
- 前端脚本 / 构建：package.json（根目录，`npm run dev` / `npm run build` / Tailwind 脚本）

# 构建、运行与测试（项目特定）
- 本地开发（Tauri + 前端）：在工程根目录运行 `npm install`，然后 `npm run dev`（脚本会执行 `tauri dev`）。
- 仅后端测试：进入 `src-tauri` 执行 `cargo test`。
- 打包发行：确保前端静态文件位于 `src/legacy`（`tauri.conf.json` 指定 `frontendDist`），然后运行 `npm run build`（会调用 `tauri build`）。
- Tailwind 编译（若修改 UI）：`npm run build:tailwind` 或 `npm run dev:tailwind`（watch）。

# 项目约定与注意点（可直接用作自动化提示）
- 所有 Tauri 可调用命令在 `main.rs` 注册（查看 `tauri::generate_handler![ ... ]` 列表），修改或新增命令需同步注册并保持 `serde` 可序列化/可反序列化的参数类型。
- 串口模块使用长期读线程并通过 `app.emit("serial-data", payload)` 推送事件；若改动读循环需保证线程安全与关闭流程（参见 `SerialState` 的 `close_port` 实现）。
- 插件/解析器使用 `ProtocolParser` trait（`name()` 和 `parse(&[u8]) -> ParsedFrame`），请参考 `src-tauri/src/plugins/mod.rs` 的 dummy 实现用于测试。
- 文件 IO 的错误使用 `Result<..., String>` 或自定义 error 类型；现有代码倾向于将错误信息转为字符串返回给前端（保持一致性）。

# 集成点与外部依赖
- 本地依赖：Rust crates `serialport`, `tauri`, `serde`, `serde_json`（见 `src-tauri/Cargo.toml`）。
- 前端工具链：Node + Tailwind + Tauri CLI（根目录 `package.json` devDependencies）。
- 资源/生成文件：`src-tauri/gen/schemas/` 包含自动/手工生成的 schema，修改相关接口需同步更新 schema。

# 快速示例（用于提示生成代码）
- 如果要新增一个可被前端调用的命令：
  1. 在 `src-tauri/src` 新增模块并导出 `#[tauri::command]` 函数（参数/返回类型用 `serde` 派生）。
  2. 在 `src-tauri/src/main.rs` 的 `generate_handler!` 宏中加入函数名。
  3. 本地运行 `cd src-tauri && cargo test` 并在前端用 `invoke` 验证。 

# 文档入口（阅读优先级）
- 项目架构概览：docs/ARCHITECTURE.md
- 设计说明：PROJECT_DESIGN.md
- 后端测试说明：src-tauri/src/tests/README.md

# 交付说明与反馈
我已将本文件添加至仓库。请检查是否需要补充：特定脚本参数、CI 流程或团队约定（例如代码格式化、lint、commit message 规范）。
