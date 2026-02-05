# Review 结论

本 Review 以 "可用性 + 可维护性 + Rust 学习价值" 为目标，重点关注：
- 串口收发链路是否可靠（前端 -> invoke -> Rust -> 串口 -> 事件 -> 前端）
- 并发/资源生命周期是否正确（线程、定时器、端口句柄）
- 编码/构建/文档是否会让新手踩坑（语法错误、BOM、未补齐文档）

## 当前结论（TL;DR）
- Rust 后端闭环已具备：端口扫描/打开/关闭/写入 + 读线程推送 + 导出 + CRC + 插件/脚本占位；`cd src-tauri && cargo test` 目前通过（16 tests）。
- 前端当前存在硬阻塞：`src/legacy/app.js` / `src/tailwind/app.js` 的语法错误（无效正则 `/^?\\s*/`）会导致脚本加载失败，从而出现 "页面能打开但点击无反应"。
- 文档整体可读；但 `docs/FRONTEND.md` 底部的 Tauri 章节目前是占位符（Tauri ????），需要补齐。

最优先的改进不是加功能，而是完成一次 M0 "工程卫生"：修前端语法、隔离模拟数据、修定时器生命周期、清理 CSS BOM、补齐 FRONTEND 文档；让 "真实串口 -> UI" 链路可验收。

## 做得好的部分
- 后端命令与事件模型清晰：命令走 `#[tauri::command]`，接收数据走 `serial-data` 事件，结构适合继续扩展。
- Rust 单元测试覆盖了一些关键纯函数/分支：HEX 解码、CRC 向量、文件名清洗、参数映射等，适合新手学习测试习惯。
- 代码组织已预留扩展点：`ProtocolParser` trait、automation API 占位，为后续 "插件/脚本" 里程碑铺路。

## 主要问题清单（按严重程度）

| 严重度 | 位置 | 问题 | 影响 | 建议 |
|---|---|---|---|---|
| P0 | `src/legacy/app.js:1033`、`src/tailwind/app.js:1033` | 无效正则 `replace(/^?\\s*/, '')` | JS 语法错误 -> 前端脚本不执行 -> UI 交互失效 | 先修到 `node --check` 通过；并加最小自动检查防回归 |
| P0 | `src/legacy/app.js:790`、`src/legacy/app.js:388` | 真实模式下仍注入模拟 RX + `Response: OK` | 真/假数据混杂，无法验证串口是否正常 | Tauri 环境禁用模拟数据/模拟回包，或加显式 "模拟模式" 开关 |
| P0 | `src/legacy/app.js:187`、`src/legacy/app.js:399` | 关闭 Tab 不会停止循环发送定时器 | 关闭 UI 后仍持续发送/泄漏资源/行为不可预期 | Tab close/断开端口时清理定时器；定时器与 handle 生命周期绑定 |
| P1 | `src/tailwind/input.css:5` | `*` 选择器被 BOM 字符污染（表现为 `锘?`） | CSS 工具链/编辑器解析异常，长期埋雷 | 去掉 BOM，统一编码；在构建中加校验 |
| P1 | `src-tauri/src/serial/mod.rs` + 前端停止位选项 | 后端不支持 1.5 stop bits，但 UI 提供 1.5 | 用户选 1.5 直接报错（体验差） | UI 禁用/隐藏 1.5；或后端返回结构化错误并提示 |
| P1 | `docs/FRONTEND.md` | Tauri 章节未补齐（占位符） | 新手无法按文档理解资源组织与构建方式 | 补齐：资源目录/构建链路/devUrl/legacy vs tailwind 关系 |
| P2 | `src/legacy/app.js:839`（以及 `src/tailwind/app.js` 同类位置） | 占位符文本 `? ???` | UI 展示不完整 | 补齐为真实状态文案；并避免逻辑依赖文案 |
| P2 | `src-tauri/src/serial/mod.rs` | `Result<_, String>` + 单文件大模块 | 错误难分类、扩展成本高 | 引入 `thiserror`；按 `types/manager/reader` 拆分（对齐 `PROJECT_DESIGN.md`） |
| P2 | `src-tauri/src/storage.rs` | 导出固定写 temp 目录 | 用户找不到文件，不符合 "导出" 预期 | 后续接 `tauri-plugin-dialog` 让用户选路径；或写入 Downloads 并提示 |
| P3 | `cd src-tauri && cargo fmt --check` | fmt 不通过 | 协作/CI 成本增大 | 统一 rustfmt；加入 CI：fmt + clippy + test |

## 测试与验收缺口
- 后端目前以单元测试为主：缺少 "打开端口 -> 写入 -> 读回 -> emit -> 前端展示" 的端到端验收。
- 前端缺少最小自动检查：至少应加 `node --check` / lint，避免语法错误再次出现。

## 风险与技术债（后续里程碑）
- 高频 RX 时可能事件风暴：需要批量/节流/背压。
- 端口句柄目前等同端口名：未来多会话/多 Tab 可能需要独立 handle id。
- 线程退出依赖 timeout：timeout 过大时 close 会卡住；可引入更稳健的取消机制（channel/事件）。

## 建议路线
1) 先完成 `M0`（工程卫生）：修前端语法、禁用模拟数据、修定时器生命周期，让 "真实串口链路" 可验收。
2) 再做 `M2`（架构升级）：模块拆分 + 结构化错误 + tracing 日志，提高可维护性与学习价值。
3) 最后做 `M3+`（性能与扩展）：批量推送、插件流水线、脚本引擎与发布工程化。

详细里程碑拆解见：`docs/IMPROVEMENT_PLAN.md`。

> 备注：本仓库很多文本文件是 UTF-8（无 BOM）。如果你在 Windows PowerShell 5.1 里 `Get-Content` 看到中文乱码，用 `Get-Content -Encoding utf8` 查看即可。

