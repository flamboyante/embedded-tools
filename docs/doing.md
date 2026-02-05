# 项目进度总览（扩展版）

| 模块/步骤 | 必要/拓展 | 状态 | 完成后可见现象/功能 | 语言/框架 | 细化范围 | 相关文件 |
|---|---|---|---|---|---|---|
| Tauri v2 最小骨架 | 必要 | 已完成 | `tauri dev` 打开应用窗口 | Rust + Tauri v2 | 应用启动、命令注册入口 | `src-tauri/src/main.rs` |
| Tauri 配置与窗口 | 必要 | 已完成 | 窗口标题/尺寸生效 | JSON + Tauri | 入口资源路径、窗口尺寸/标题 | `src-tauri/tauri.conf.json` |
| Legacy 前端静态界面 | 必要 | 已完成 | 打开页面可见完整 UI | HTML/CSS/JS | Fluent Light 风格静态布局 | `src/legacy/index.html` |
| Legacy 前端交互（仅前端模拟） | 必要 | 已完成(仅模拟) | Tab/过滤/发送/导出等交互可用但不连后端 | JS | 交互逻辑、模拟回显 | `src/legacy/app.js` |
| Tailwind 版本界面与构建 | 拓展 | 已完成 | 构建后可打开 Tailwind 版 UI | Tailwind CSS CLI | 双皮肤对比、样式构建 | `src/tailwind/index.html`, `src/tailwind/input.css` |
| 前后端命令桥接（invoke） | 必要 | 已完成(基础) | 点击“连接/发送”等触发 Rust 命令 | Rust + Tauri JS API | `list_ports/open/close/write` 等命令 | `src-tauri/src/main.rs`, `src/legacy/app.js` |
| 串口核心能力 | 必要 | 进行中(扫描/打开/关闭/写入完成) | 真实设备通信、数据收发 | Rust + serialport | 扫描/打开/关闭/写入(已完成)/多串口 | `src-tauri/src/serial/mod.rs` |
| 串口参数配置 | 必要 | 进行中(基础映射完成/保存配置已接通) | 波特率/校验等生效 | Rust + serialport | 参数映射(已完成)/保存配置(已接通)/运行时调参 | `src-tauri/src/serial/mod.rs` |
| 读线程与事件推送 | 必要 | 已完成(基础) | 接收区实时刷新，状态栏更新 | Rust emit + JS listener | 后台读(已完成)/`serial-data` 事件(已完成) | `src-tauri/src/serial/mod.rs` |
| 收发显示与编码 | 必要 | 进行中(接收显示已接通/发送编码基础) | HEX/ASCII 切换、时间戳 | JS | 接收显示(HEX/ASCII 切换)/发送编码(已接通)/时间戳 | `src/legacy/app.js` |
| 发送历史与定时发送 | 必要 | 已完成(基础) | 发送历史可复用，定时发送可开关 | JS | 历史存储(已完成)/定时发送(已完成) | `src/legacy/app.js` |
| 接收区环形缓存 | 必要 | 已完成(丢弃标记) | 超过 1 万行自动丢旧 | JS | 环形缓冲策略/丢弃标记 | `src/legacy/app.js` |
| 日志导出 | 必要 | 已完成(基础) | 导出 txt/csv | Rust + JS | 后端落盘/前端触发 | `src-tauri/src/storage.rs`, `src/legacy/app.js` |
| 指令列表/宏 | 拓展 | 已完成(基础) | 指令快速发送 | JS | 指令点击填充 | `src/legacy/app.js` |
| CRC/校验工具 | 拓展 | 已完成(基础) | 输入字节返回 CRC | Rust | CRC16-IBM 计算命令 | `src-tauri/src/serial/mod.rs` |
| 协议解析插件接口 | 拓展 | 已完成(基础) | 插件可解析帧并展示 | Rust | `ProtocolParser` trait + dummy | `src-tauri/src/plugins/mod.rs` |
| 自动化脚本接口占位 | 拓展 | 已完成(占位) | 仅 API 占位 | Rust + JS | 不实现执行引擎 | `src-tauri/src/automation/mod.rs` |
| 文档：README/架构/串口/插件 | 必要 | 已完成(基础) | 文档可指导开发与使用 | Markdown | 使用/架构/模块/插件说明 | `docs/README.md`, `docs/ARCHITECTURE.md` |
| 测试：Rust/前端 stub | 必要 | 已完成(占位) | 单测/集成测试可运行 | Rust + JS | 测试入口占位 | `src-tauri/src/tests/README.md`, `src/tests/README.md` |
| 打包发布与图标 | 拓展 | 未完成 | 可生成安装包与图标 | Tauri Bundle | bundle 配置与资源 | `src-tauri/tauri.conf.json` |
