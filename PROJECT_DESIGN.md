﻿# 多功能串口助手 - 项目设计（阶段 1）

## 目标与范围
- 平台：Windows 10/11 优先，Tauri v2。
- 前端：Fluent Light 风格，两套方案都做（供对比）：
  1) Tailwind 重写版：用设计 Token（颜色/间距/圆角/阴影）重建 Fluent UI。
  2) 复用版：直接引入 `fluent_light_theme` 的 HTML/CSS/JS，加交互桥接。
- 串口功能：扫描/打开/关闭/多串口；参数（波特率/数据位/停止位/校验/流控）；HEX/ASCII 切换；时间戳、自动换行；定时发送；发送历史；日志导出；指令列表/宏；CRC/校验工具。
- 扩展预留：协议解析插件接口（提供一个示例 dummy 插件）；自动化脚本接口占位（仅 API，不实现执行引擎）。
- 文档：README、架构说明、串口模块讲解、插件接口说明；代码注释简明。
- 测试：Rust 单测/集成测试（模拟 I/O），前端交互测试 stub。

## 默认配置建议
- 波特率列表：9600/19200/38400/57600/115200/230400/460800/921600，默认 115200。
- 数据位 8；停止位 1；校验 None；流控 None；读超时 200ms。
- 接收区：显示时间戳与端口标签；最大 1 万行环形缓存，超出丢旧。
- 日志：手动导出 txt（可选 csv），按端口分文件。

## 架构概览
- UI：Tauri 前端（HTML + JS/TS），双皮肤（Tailwind vs 复用 CSS）。
- 状态：前端持有端口列表、连接状态、收发缓冲、定时任务等。
- 后端（Rust，`serialport`）：
  - `list_ports`：列出端口（name/desc/vid/pid）。
  - `open_port`：按参数打开，返回句柄 id。
  - `close_port`：关闭句柄。
  - `write_data`：写入指定端口。
  - `read_loop`：后台读线程，事件 `serial-data` 推送（端口 id、时间戳、原始字节）。
  - `set_port_params`：运行时调参（驱动支持时）。
  - `crc_calc`：CRC/校验工具。
- 事件：用 Tauri `emit` 推送读数据/解析结果；前端订阅。
- 插件/脚本占位：
  - 协议解析 trait `ProtocolParser`（`name()`，`parse(&[u8]) -> ParsedFrame`），附带示例（回显 + 字节统计）。
  - 自动化脚本：仅提供 API 占位，不执行。

## 目录规划（生成后）
```
.
├─ src-tauri/
│  ├─ src/
│  │  ├─ main.rs              // 启动、命令注册、事件通道
│  │  ├─ serial/
│  │  │  ├─ mod.rs
│  │  │  ├─ manager.rs        // 注册表、开关口、写入
│  │  │  ├─ reader.rs         // 后台读线程，发事件
│  │  │  ├─ types.rs          // 参数/错误/事件类型
│  │  ├─ plugins/
│  │  │  └─ protocol_dummy.rs // 示例解析插件
│  │  └─ tests/               // Rust 端测试
│  └─ Cargo.toml
├─ src/
│  ├─ tailwind/               // Tailwind 版 UI
│  ├─ legacy/                 // 复用 fluent_light_theme 版
│  ├─ lib/                    // 共享逻辑（状态/编码）
│  └─ tests/                  // 前端测试 stub
├─ fluent_light_theme/        // 现有资源（保留）
└─ docs/
   ├─ README.md               // 使用/构建
   ├─ ARCHITECTURE.md         // 架构说明
   ├─ SERIAL_MODULE.md        // 串口管理讲解
   └─ PLUGIN_API.md           // 插件接口说明
```

## 流程
1) 启动：前端调用 `list_ports` 渲染列表。
2) 打开：传参调用 `open_port`，返回句柄 id，标记已连。
3) 读取：后台读并发 `serial-data`；前端按设置（HEX/ASCII、时间戳、端口标签）展示。
4) 写入：前端编码 -> `write_data` -> 成功/失败反馈。
5) 定时发送：前端计时器按端口触发写入。
6) 导出：前端将缓存导出 txt/csv，按端口分文件。
7) 解析：前端可选解析插件，将原始帧交给插件，展示解析结果。
8) CRC 工具：前端输入字节 -> `crc_calc` 返回。

## 测试策略
- Rust：参数校验、开关口流程、写入调用、读循环模拟、CRC 单测、事件发射模拟。
- 前端：编码转换、定时发送逻辑、过滤与环形缓存；e2e 测试占位（后续接 Playwright/Tauri）。

## 约束与习惯
- 不改动全局环境；依赖仅限项目内（Rust stable；Node 包管理器本地使用）。
- 保留 `fluent_light_theme` 文件，不覆盖。
- Git：初始化仓库后正常提交；不动无关未提交改动（当前仅主题文件）。

## 文档策略
- rust学习文档在开发过程中同步产出，结合实践与原理讲解，面向 Rust 新手。


