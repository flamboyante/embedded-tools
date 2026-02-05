# 详细改进计划（按里程碑）

本计划的目标不是 "一次性重构"，而是把项目按里程碑拆成可验收的小步：每一步都能看到现象、能自测、并且能学到一块 Rust/架构知识。

参考设计基线：
- 总体设计与目录规划：`PROJECT_DESIGN.md`
- 当前进度表：`docs/doing.md`

## 使用方法（建议工作节奏）
- 每个里程碑拆成若干小 commit：每个 commit 都能跑通最小验收（避免 "攒一坨改不动"）。
- 每次提交前至少跑：
  - 后端：`cd src-tauri && cargo test`
  - 前端：`node --check src/legacy/app.js`、`node --check src/tailwind/app.js`（后续可升级为 lint）
- 每个里程碑完成后：更新 `docs/doing.md` 的状态与验收说明（强烈建议）。

## 里程碑概览（先保证能用，再谈高级）

| 里程碑 | 优先级 | 必要/拓展 | 主题 | 验收现象（你能看到什么） | 主要涉及 | 学习点（Rust/架构） |
|---|---|---|---|---|---|---|
| M0 | P0 | 必要 | 工程卫生/编码/可用性 | UI 交互恢复；Tauri 下无模拟数据；关闭 Tab 不再继续发送；文档可读 | JS/CSS/Docs + Rust fmt | 编码、生命周期、最小质量门禁 |
| M1 | P1 | 必要 | 前端动作解耦（data-action） | 改按钮文案/语言不影响功能；状态一致 | HTML/JS | 事件分发、状态机、可维护前端结构 |
| M2 | P1 | 必要 | 后端模块化 + 结构化错误 + tracing | 错误可分类可定位；日志能追踪 open/close/write/read | Rust | 模块、错误体系、可观测性 |
| M3 | P2 | 拓展（建议） | 并发与背压（channel/actor/节流） | 高频 RX 不把 UI 打爆；关闭端口更快退出 | Rust/JS | channel/actor、批处理、背压 |
| M4 | P2 | 必要（体验） | 配置与导出体验 | 导出可选路径；重启后配置/历史保留；CSV 可用 | Rust + Tauri 插件 | serde/持久化、插件生态 |
| M5 | P3 | 拓展 | 插件流水线与脚本引擎 | RX 可选择解析器；脚本可执行 send/sleep/repeat | Rust | trait 扩展点、脚本嵌入 |
| M6 | P3 | 拓展 | 发布工程化 | CI 自动跑 fmt/clippy/test；打包可复现 | CI + Tauri | 工程化、质量门禁 |

---

## M0：工程卫生与编码统一（优先级最高）

为什么要先做：当前前端存在语法错误、模拟数据污染与占位符文本，导致 "能打开但点不动/验收不可信"；这类问题不先清掉，后续任何功能都无法可靠验收。

目标/验收（全部满足才算过）
- `node --check src/legacy/app.js` 与 `node --check src/tailwind/app.js` 通过（无语法错误）。
- Tauri 环境运行：接收区只出现真实串口数据（不再有随机模拟 RX、不再自动插入 `Response: OK`）。
- 关闭 Tab 或断开端口后：该 Tab 的循环发送立即停止（无泄漏）。
- 文档补齐：`docs/FRONTEND.md` 的 Tauri 章节不再是占位符（能说明资源目录与构建链路）。
- Rust 工程卫生：`cd src-tauri && cargo fmt --check` 通过（也可放到 M2，但建议在 M0 一次性做掉）。

任务拆分（建议 commit 粒度）
1) 前端语法修复：修无效正则、缺失引号、损坏模板字符串等（把问题从 "脚本加载失败" 降到 "逻辑 bug" 层面）。
2) 编码与占位符清理：统一 UTF-8（建议无 BOM）；修 `src/tailwind/input.css` 中污染 `*` 选择器的 BOM；补齐/替换 JS 中占位符文本（如 `? ???`）；补齐 `docs/FRONTEND.md` 的 Tauri 章节。
3) 数据源隔离：Tauri 环境禁用 `startSimulatedData()` 与模拟回包；若要保留演示，新增显式 "模拟模式" 开关并默认关闭。
4) 生命周期修复：Tab close/断开端口时清理 loop 定时器；必要时把 "timer -> tabId/handle" 的映射做成可追踪结构。
5) 最小质量门禁：加一个脚本（甚至只是 npm script）跑 `node --check` + `cargo fmt --check` + `cargo test`（先防止最常见的回归）。

自测建议
- 手动：打开 3 个 Tab；分别开始循环发送；关闭其中 1 个 Tab，确认该 Tab 不再发送（看设备回显/应用日志）。
- 手动：连接真实设备；确认 RX 只来自设备输出（不再出现随机 "Temperature/Humidity"）。
- 自动：`cd src-tauri && cargo test`（保持绿）。

学习点（配合 The Book）
- 编码一致性与工具链：为什么 BOM/乱码会造成“隐形 bug”。
- 生命周期：为什么定时器/订阅必须和 Tab/连接状态绑定。
- The Book：第 11 章（测试）、第 12 章（I/O 项目结构的思维）、第 14 章（工具与发布）。

---

## M1：前端动作解耦（用 data-action 替代按钮文案）

目标/验收
- 换语言/换文案不影响逻辑；彻底消除 "乱码导致 if(textContent===... ) 失效"。
- 连接/断开/发送/循环发送/导出等动作都有统一入口（便于未来接 Tailwind 重写）。

主要任务
- HTML：关键按钮增加 `data-action`（connect/disconnect/send/loop/export/clear/...）。
- JS：用 action 分发替代文案判断；把 UI 文案当作纯展示。
- 状态：建立最小前端 state（按 port/tab 维度记录：handle、connected、loopTimer、rxBufferCount、encoding 等）。

自测建议
- 把按钮文本全部改成英文（甚至改成空），功能仍正常。

学习点
- 前端可维护性：事件分发、状态机、关注点分离（UI vs 业务）。

---

## M2：后端模块化 + 结构化错误 + tracing（对齐 PROJECT_DESIGN.md）

目标/验收
- 错误从 "字符串" 升级为 "错误码 + 文本 + 可定位"；前端能根据错误码给出一致提示。
- 日志可追踪：你能在日志里看到 open/close/write/read 的链路（以后排查串口问题更快）。
- `src-tauri/src/serial/mod.rs` 不再是大杂烩，按职责拆分（对齐 `PROJECT_DESIGN.md` 的 `types/manager/reader` 规划）。

主要任务
- 目录拆分（建议）：
  - `src-tauri/src/serial/types.rs`：请求/响应/事件类型、参数枚举、错误类型
  - `src-tauri/src/serial/manager.rs`：端口表/handle 管理、open/close/write/set_params
  - `src-tauri/src/serial/reader.rs`：读线程/推送策略（后续 M3 做节流）
  - `src-tauri/src/serial/mod.rs`：对外 re-export 与 `#[tauri::command]` glue
- 错误体系：
  - 引入 `thiserror` 定义 `SerialError`（例如 `PortNotOpen`、`PortAlreadyOpen`、`UnsupportedStopBits`、`Io`、`Poisoned`）。
  - 应用层可用 `anyhow` 作为兜底聚合（可选）。
- tracing：
  - 引入 `tracing` + `tracing-subscriber`；在 open/close/write/read 关键路径打点。

自测建议
- `cd src-tauri && cargo test`
- 手动：选 1.5 stop bits 时，前端能得到明确错误提示（而不是一串难懂的字符串）。

学习点（配合 The Book）
- 模块边界：如何从 "能跑" 演进到 "能维护"。
- 错误处理：从 `Result<T, String>` 走向结构化错误。
- The Book：第 7 章（模块）、第 9 章（错误处理）。

---

## M3：并发与数据通道升级（actor/channel/背压）

目标/验收
- 高频串口 RX 时 UI 不抖、不被事件风暴拖垮。
- close 时读线程更快退出（不被 timeout 绑架）。

主要任务
- 用 channel 把读线程与写线程解耦（减少 `Arc<Mutex<SerialPort>>` 争用）。
- 推送策略升级：对 `serial-data` 做批量/节流（例如 20-50ms flush 一次），必要时加入最大队列与丢弃策略（背压）。
- payload 优化：考虑 push 原始字节的 `base64`，前端按显示模式格式化（减少后端重复字符串构建）。

学习点
- 并发架构：actor 模型、channel、背压、批处理。
- 推荐接触：`crossbeam-channel`（同步简单）或 `tokio::sync::mpsc`（为后续异步铺路）。
- The Book：第 16 章（并发）。

---

## M4：配置与导出体验（用户可选路径、CSV、持久化）

目标/验收
- 导出时可选择保存路径；导出后提示清晰。
- 配置/历史跨重启保留（最近端口、窗口状态、端口参数、发送历史/宏等）。
- CSV 导出（timestamp/port/dir/payload），便于后处理。

主要任务
- 接 `tauri-plugin-dialog`：选择保存路径。
- 接 `tauri-plugin-store` 或自建 JSON：保存配置/历史（建议 versioned schema）。
- storage：扩展导出格式（txt/csv），并把 "导出落盘" 的责任尽量放后端。

学习点
- 持久化：serde、schema 迁移、版本兼容。
- Tauri 插件生态：dialog/store/log。

---

## M5：插件流水线与自动化脚本（从占位到可用）

目标/验收
- RX 数据可选择解析器（至少 dummy + 一个真实示例）。
- 脚本可执行最小指令集：send/sleep/repeat（能做简单自动化）。

主要任务
- 插件：在读线程 emit 前/后引入 parser pipeline，新增事件 `serial-parsed`（或在 payload 中携带 parsed 字段）。
- 脚本：选 `rhai`（上手快）或自定义 DSL（学习价值更高）。

学习点
- trait 扩展点、插件化思维、脚本引擎嵌入与安全边界。

---

## M6：发布工程（CI、签名、版本与变更）

目标/验收
- 每次 push 自动跑：fmt + clippy + test +（可选）前端 check。
- 打包产物可复现；版本/changelog 流程清晰。

主要任务
- CI（GitHub Actions）：Rust fmt/clippy/test；Node build/check。
- 版本策略：语义化版本 + changelog；打 tag 出包。
- Windows 签名（可选）：了解发布链路与安全。

学习点
- 工程化：质量门禁、可复现构建、发布流程。

---

## 可选路线：哪些前端 JS 值得下沉到 Rust（为学习加分）

这不是必须，但对 Rust 学习很有帮助：把 "可测试、可复用、易出错" 的逻辑下沉到 Rust，前端只做展示与交互。

推荐下沉清单（从易到难）
1) 编解码工具：HEX/ASCII、换行/时间戳格式化（纯函数，最好测）。
2) 接收区环形缓存策略：最大行数、丢弃标记（适合练所有权/数据结构）。
3) 定时发送调度：把定时器放后端（更靠近端口句柄，生命周期更可靠）。
4) 日志/导出：txt/csv/jsonl（后端更适合落盘与路径权限处理）。
5) 协议解析：把 "字节流 -> 帧" 放后端（trait + 流水线）。

---

## 推荐接触的 Rust 框架/工具（按用途）
- 并发/异步：`tokio`、`crossbeam-channel`
- 锁/并发工具（可选）：`parking_lot`
- 错误：`thiserror`（库错误）、`anyhow`（应用层聚合）
- 日志/追踪：`tracing`、`tracing-subscriber`
- 序列化/配置：`serde`、`serde_json`
- 测试：`proptest`（性质测试）、`insta`（快照测试）
- 性能：`criterion`（benchmark）
- 脚本：`rhai`
- Tauri 插件（可按需）：`tauri-plugin-dialog`、`tauri-plugin-store`、`tauri-plugin-log`

## 推荐阅读（配合 The Book）
- The Book 第 4/7/9/11/16 章：所有权、模块、错误、测试、并发（覆盖本项目 80% 的 Rust 关键点）。
- Tauri v2 文档：命令/事件/状态管理/插件。

对应学习路线与逐段代码讲解见：`docs/RUST_LEARNING.md`。
