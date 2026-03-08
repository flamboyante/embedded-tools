# Rust 学习文档（结合本项目 + The Rust Book）

面向读者：完全 Rust 新手（甚至没写过一行 Rust），目标是让你能借助本项目 + 官方 The Book 快速读懂并改得动 `src-tauri` 后端代码。

建议学习方式：
1) 先跑通最小自测（确保环境 OK，有反馈）
2) 再按本文路线读代码（每读一段就能对应 The Book 的一个概念）
3) 最后做本文的练习（每个练习都对应一个 Rust 核心能力）

---

## 目录
- 0. 先把项目跑起来（最小自测）
- 1. 项目地图：Tauri 是怎么把前端和 Rust 连起来的
- 2. Cargo.toml 入门：crate/依赖/edition/features
- 3. 从 `main.rs` 看懂 Tauri Builder（命令注册 + 全局状态）
- 4. Rust 语言基础（配 The Book）：从本项目代码学
- 5. 串口模块精读：类型设计 D-> 错误处理 -> 并发 -> 事件
- 6. 文件导出与安全：为什么要清洗文件名
- 7. 插件接口：trait 是 Rust 的扩展点
- 8. 测试：如何在本项目里养成“不会退步”的习惯
- 9. 新手练习（从易到难，强烈推荐）
- 10. 常见报错与排查思路（新手必看）
- 11. 推荐学习路线（把 The Book 和本项目绑在一起）
- 附：前端 <-> 后端完整链路图（建立全局感）

---

## 0. 先把项目跑起来（最小自测）

你要先确保两件事：Rust 后端能编译、单测能跑。前端即使暂时有问题，也不影响你学习 Rust（你可以先只盯 `src-tauri`）。

在仓库根目录（`d:/flamboy/rust/job`）你会用到：
- 启动 Tauri（需要 Node + Rust）：`npm run tauri dev`

在 `src-tauri` 目录你会用到：
- 只检查能不能编译：`cargo check`
- 跑单元测试：`cargo test`
- 格式化（建议）：`cargo fmt`
- 代码静态检查（进阶）：`cargo clippy`

本项目当前后端单测是通过的（你可以把 `cargo test` 作为“安全线”）。

对应 The Book：
- 第 1 章（安装/Hello World）
- 第 11 章（测试）

---

## 1. 项目地图：Tauri 是怎么把前端和 Rust 连起来的

本仓库是一个典型 Tauri 项目：
- 前端：跑在 WebView 里（HTML/CSS/JS），代码在 `src/legacy` 和 `src/tailwind`
- 后端：一个 Rust 二进制程序（binary crate），代码在 `src-tauri`

你要记住 Tauri 的两条通信通道：
1) 前端 -> 后端：`invoke` 调用 Rust 命令（`#[tauri::command]`）
2) 后端 -> 前端：`emit` 事件推送数据（本项目用 `serial-data`）

项目里这条链路的关键文件：
- `src-tauri/src/main.rs`：注册命令、挂载全局状态
- `src-tauri/src/serial/mod.rs`：串口核心（open/close/write/read 线程 + emit）
- `src-tauri/src/storage.rs`：导出落盘
- `src-tauri/src/plugins/mod.rs`：插件接口（trait + dummy）
- `src-tauri/src/automation/mod.rs`：脚本 API 占位

设计基线（建议你读一遍建立地图）：
- `PROJECT_DESIGN.md`
- `docs/doing.md`（进度表）

---

## 2. Cargo.toml 入门：crate/依赖/edition/features

打开：`src-tauri/Cargo.toml`

你会看到（真实内容节选）：
```toml
[package]
name = "serial-assistant"
edition = "2024"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serialport = "4"
tauri = { version = "2", features = [] }
```

你要理解的 4 个概念：

1) package / crate
- `package` 是 Cargo 管理的“包”
- `crate` 是 Rust 的编译单元
- 本项目在 `src-tauri/src/main.rs` 有入口，所以它是 binary crate

2) edition（这里是 2024）
- edition 是语法/标准库行为的一组“版本开关”
- 你读 The Book（通常以 2021 为主）不会冲突：核心概念完全一致

3) 依赖 dependencies
- `tauri`：桌面壳 + 命令/事件系统
- `serialport`：跨平台串口访问
- `serde` / `serde_json`：让 Rust struct <-> JSON 互转（Tauri invoke 参数几乎都离不开它）

4) features
- `[features]` 可以开关某些能力，本项目里 `custom-protocol` 是 Tauri 的特性

对应 The Book：第 7 章（包/Crate/模块的关系）

---

## 3. 从 `main.rs` 看懂 Tauri Builder（命令注册 + 全局状态）

打开：`src-tauri/src/main.rs`

核心代码（与实际一致）：
```rust
fn main() {
    tauri::Builder::default()
        .manage(serial::SerialState::new())
        .invoke_handler(tauri::generate_handler![
            serial::list_ports,
            serial::open_port,
            serial::close_port,
            serial::write_data,
            serial::set_port_params,
            serial::crc_calc,
            storage::export_log
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

新手逐行理解：
- `Builder::default()`：builder 模式（链式调用），逐步把配置“堆”进去
- `.manage(...)`：把一个 Rust 值放到 Tauri 的全局状态容器（后续命令里通过 `State<T>` 拿到）
- `.invoke_handler(generate_handler![...])`：把函数列表注册成命令路由表（前端按字符串调用）
- `.run(...)`：启动应用事件循环
- `.expect(...)`：如果启动失败就 panic（新手阶段可以先接受这种写法）

一个常见新手坑：为什么 `emit` 能用？
- 在 `src-tauri/src/serial/mod.rs` 里有 `use tauri::{AppHandle, Emitter, State};`
- `Emitter` 是 trait，必须 `use` 才能在 `AppHandle` 上调用 `.emit(...)`

对应 The Book：
- 第 3 章（函数/方法）
- 第 9 章（Result/expect）
- 第 10 章（trait 的基本概念：方法来自 trait）

---

## 4. Rust 语言基础（配 The Book）：从本项目代码学

这一节不打算把 The Book 从头复述一遍，而是用本项目的代码把“你必须懂的 Rust 核心概念”讲明白。

### 4.1 `let` / `mut`：可变性是显式的（The Book 第 3 章）

看 `src-tauri/src/serial/mod.rs` 里的读线程：
```rust
let mut buffer = [0u8; 1024];
```

解释：
- `buffer` 需要被反复写入，所以必须 `mut`
- Rust 的“默认不可变”让你更容易推断：哪些数据会变，哪些不会变

### 4.2 `String` vs `&str`：所有权与借用（The Book 第 4 章）

看 `map_parity` 的签名：
```rust
fn map_parity(parity: &str) -> Result<serialport::Parity, String>
```

为什么用 `&str`？
- `&str` 是“借用的字符串切片”，不拥有内存
- 这里我们只需要读取 parity，不需要拿走它的所有权，所以用 `&str` 更合适

它是怎么被调用的？
```rust
.parity(map_parity(&params.parity)?)
```

解释：
- `params.parity` 是 `String`（拥有数据）
- `&params.parity` 借用成 `&String`
- Rust 会自动把 `&String` “解引用强转”成 `&str`（Deref coercion）

新手重要结论：
- 能借用就借用（`&T` / `&str` / `&[u8]`），不要动不动 `clone()`
- 但在跨线程/跨生命周期场景，`clone()` 有时是最直白的解决方案（后面并发部分会讲）

### 4.3 `Option<T>`：有或没有（The Book 第 6 章）

看 `PortSummary`：
```rust
pub struct PortSummary {
    pub name: String,
    pub description: Option<String>,
    pub vid: Option<u16>,
    pub pid: Option<u16>,
}
```

为什么是 `Option`？
- 有些端口没有描述/没有 VID/PID，这是“正常情况”，不应该用空字符串或 -1 去糊弄
- `Option` 迫使调用方处理“可能没有”的情况：编译器帮你兜底

看 `WriteRequest`：
```rust
pub struct WriteRequest {
    pub handle: String,
    pub data: String,
    #[serde(default)]
    pub encoding: Option<String>,
}
```

这里 `encoding` 可能缺省，所以是 `Option<String>`，并且 `#[serde(default)]` 让反序列化时“缺字段”不会报错。

以及一个非常常见的技巧：`as_deref()`
```rust
let bytes = match request.encoding.as_deref() {
    Some("hex") => decode_hex(&request.data)?,
    _ => request.data.as_bytes().to_vec(),
};
```

解释：
- `encoding` 是 `Option<String>`
- `as_deref()` 把它变成 `Option<&str>`，这样就能直接和 `"hex"` 比较

### 4.4 `match`：Rust 的核心控制流（The Book 第 6 章）

看 `map_data_bits`：
```rust
fn map_data_bits(data_bits: u8) -> Result<serialport::DataBits, String> {
    match data_bits {
        5 => Ok(serialport::DataBits::Five),
        6 => Ok(serialport::DataBits::Six),
        7 => Ok(serialport::DataBits::Seven),
        8 => Ok(serialport::DataBits::Eight),
        _ => Err(format!("unsupported data bits: {}", data_bits)),
    }
}
```

你要学会的点：
- `match` 不只是 switch，它是“穷举式的模式匹配”
- `_` 表示兜底分支
- `Result<T, E>` 本质也是 enum，后面错误处理会用到

### 4.5 `derive` 宏：让 Rust struct 自动获得能力（The Book 第 10 章/宏的直觉）

看 `PortParams`：
```rust
#[derive(Clone, Debug, Deserialize)]
pub struct PortParams { ... }
```

解释：
- `Deserialize` 来自 `serde`：让 JSON -> `PortParams`
- `Clone`：让你能复制一份（注意：复制的是数据，不是引用）
- `Debug`：让你能 `{:?}` 打印出来（排错常用）

对应 The Book：第 10 章 trait（先把 derive 当作“自动实现 trait 的工具”就行）

### 4.6 `impl` 块与 trait 实现：把“默认值/构造函数”写进类型里（The Book 第 5/10 章）

看 `src-tauri/src/serial/mod.rs` 里对 `PortParams` 的默认值实现：
```rust
impl Default for PortParams {
    fn default() -> Self {
        Self {
            baud_rate: 115_200,
            data_bits: 8,
            stop_bits: 1.0,
            parity: "None".to_string(),
            flow_control: "None".to_string(),
            read_timeout_ms: 200,
        }
    }
}
```

你要理解：
- `Default` 是一个 trait：实现它之后就能用 `PortParams::default()`
- 这是一种很 Rust 的写法：把“默认配置”跟类型绑定，而不是散落在各个调用处

再看 `SerialState::new()`：
```rust
impl SerialState {
    pub fn new() -> Self {
        Self {
            ports: Mutex::new(HashMap::new()),
        }
    }
}
```

这叫“关联函数”（associated function）：
- 它不是 `&self` 方法，因为它不依赖某个已有实例
- 常用来做构造函数（Rust 没有固定的 `constructor` 关键字）

### 4.7 迭代器与闭包：`iter().map().collect()`（The Book 第 13 章，先建立直觉）

看 `list_ports` 的实现片段：
```rust
serialport::available_ports()
    .map(|ports| ports.iter().map(summarize_port).collect())
```

你要建立直觉（先别纠结泛型细节）：
- `iter()`：把集合变成迭代器
- `map(...)`：把每个元素映射成另一个值（这里把系统端口信息映射为 `PortSummary`）
- `collect()`：把迭代器“收集”成一个集合（这里是 `Vec<PortSummary>`）
- `|ports| { ... }` 是闭包：可以理解为“匿名函数”

### 4.8 模块与可见性：`mod`、`pub`、边界（The Book 第 7 章）

看 `src-tauri/src/main.rs` 顶部：
```rust
mod serial;
mod plugins;
mod automation;
mod storage;
```

解释：
- `mod serial;` 表示编译器会去找 `serial.rs` 或 `serial/mod.rs`（本项目是后者）
- 模块的默认可见性是私有：只有标记 `pub` 的函数/类型才能被外部模块使用
- 这也是为什么命令函数是 `pub fn list_ports ...`：`main.rs` 需要引用它们

这跟 `PROJECT_DESIGN.md` 里的规划一致：后续你会把 `serial/mod.rs` 拆成 `types/manager/reader`，本质就是在建立更清晰的模块边界。

### 4.9 生命周期：先会“看懂符号”，不要求会写（The Book 第 10 章 lifetimes）

你会在命令函数里看到类似：
```rust
pub fn open_port(
    state: State<'_, SerialState>,
    request: OpenPortRequest,
    app: AppHandle,
) -> Result<OpenPortResponse, String>
```

新手要先知道两点：
- `State<'_, T>` 里那个 `'_` 是一个“匿名生命周期”（anonymous lifetime）
- 你可以把它理解为：Tauri 暂时借给你一个 `SerialState` 的引用，在这个函数返回前保证有效

等你把 The Book 第 4 章（所有权/借用）吃透之后，再回来看 lifetimes，会发现它其实是在“把借用的有效范围写清楚”。

---

## 5. 串口模块精读：类型设计 -> 错误处理 -> 并发 -> 事件

打开：`src-tauri/src/serial/mod.rs`

你可以按这个顺序读（新手读大文件的策略）：
1) 先读数据结构（struct/enum）：它们决定了代码“长什么样”
2) 再读命令函数（`#[tauri::command]`）：它们是前端能调用的 API
3) 再读核心行为：open/write/read 线程
4) 最后读 helper（hex/crc/timestamp）

### 5.1 状态 `SerialState`：为什么要用 `Mutex<HashMap<...>>`（The Book 第 16 章）

```rust
pub struct SerialState {
    ports: Mutex<HashMap<String, PortInfo>>,
}
```

这行代码浓缩了 Rust 并发的 3 个关键词：
- 共享：多个命令会访问同一个端口表（前端点击、事件回调、甚至多窗口）
- 可变：端口表会新增/删除/更新
- 同步：共享 + 可变 = 必须同步（否则数据竞争）

`Mutex<T>` 做了两件事：
- 运行时保证同一时刻只有一个线程拿到 `T` 的可变访问
- 编译期通过类型系统让你很难写出“没有锁就改共享数据”的代码

### 5.2 `PortInfo`：为什么出现 `Arc<Mutex<Box<dyn SerialPort>>>`

```rust
struct PortInfo {
    params: PortParams,
    port: Arc<Mutex<Box<dyn serialport::SerialPort>>>,
    stop_flag: Arc<AtomicBool>,
    reader: Option<thread::JoinHandle<()>>,
}
```

逐个拆开解释：
- `dyn SerialPort`：串口实现因平台而异（Windows/Linux/macOS），用 trait 抽象
- `Box<dyn ...>`：trait object 的大小编译期未知，放堆上才能存在 struct 里
- `Mutex<...>`：读线程与写命令会同时访问串口对象，所以要互斥
- `Arc<...>`：多个线程共享所有权（引用计数），否则 Rust 会阻止你把同一个对象给多个线程
- `AtomicBool stop_flag`：用于给读线程发停止信号（比上锁更轻量）
- `JoinHandle`：close 时 `join`，确保线程回收

对应 The Book：
- 第 10 章（trait）
- 第 16 章（Arc/Mutex/Atomic）

### 5.3 命令函数：前端 invoke -> Rust（The Book 第 9 章 Result/?）

看 `list_ports`：
```rust
#[tauri::command]
pub fn list_ports() -> Result<Vec<PortSummary>, String> {
    serialport::available_ports()
        .map(|ports| ports.iter().map(summarize_port).collect())
        .map_err(|error| error.to_string())
}
```

你要看懂 3 个点：
1) `#[tauri::command]`：告诉 Tauri 这是可被前端调用的命令
2) 返回 `Result<..., String>`：成功返回端口列表；失败返回错误字符串
3) `.map_err(...)`：把外部错误转成字符串（后续可以升级为结构化错误）

前端会以类似方式调用（伪代码）：
```js
invoke('list_ports').then(ports => render(ports))
```

### 5.4 open_port：builder 风格配置 + 参数映射

open 的核心片段：
```rust
let port = serialport::new(&request.port, params.baud_rate)
    .data_bits(map_data_bits(params.data_bits)?)
    .stop_bits(map_stop_bits(params.stop_bits)?)
    .parity(map_parity(&params.parity)?)
    .flow_control(map_flow_control(&params.flow_control)?)
    .timeout(Duration::from_millis(params.read_timeout_ms))
    .open()
    .map_err(|error| error.to_string())?;
```

这里是后端工程的典型工作：
- 前端参数是“自由输入”（尤其是字符串），后端要映射成严格类型（`serialport::DataBits` 等）
- 映射失败时返回 `Err(...)`，让前端提示用户

一个值得注意的设计点（也是练习题）：
- 当前 `stop_bits` 是 `f32`，后端只支持 1 或 2；UI 却可能给 1.5
- 这就是“类型设计不严谨会带来 bug”的真实例子（建议后续改成 enum）

### 5.5 start_reader：线程 + move 闭包（The Book 第 4/16 章）

读线程代码（核心结构）：
```rust
thread::spawn(move || {
    let mut buffer = [0u8; 1024];
    while !stop_flag.load(Ordering::SeqCst) {
        let bytes_read = {
            let mut port_guard = match port.lock() {
                Ok(guard) => guard,
                Err(_) => break,
            };
            match port_guard.read(&mut buffer) {
                Ok(count) => count,
                Err(error) if error.kind() == std::io::ErrorKind::TimedOut => 0,
                Err(_) => break,
            }
        };

        if bytes_read > 0 {
            let payload = SerialDataEvent { ... };
            let _ = app.emit("serial-data", payload);
        }
    }
})
```

新手必须掌握的点：

1) `move || { ... }`
- 线程闭包里用到的变量（`port_name`、`port`、`stop_flag`、`app`）必须被移动进线程
- 如果不用 `move`，闭包会尝试借用外部变量，但线程可能活得比外部作用域更久 -> 生命周期不满足 -> 编译不过

2) 为什么要 `timeout` + TimedOut 分支？
- 如果 `read()` 永久阻塞，线程就没机会检查 `stop_flag`
- `TimedOut` 被当作 "读不到数据但不是错误"：返回 0，继续循环

3) 锁的作用域为什么用 `{ ... }` 包起来？
- 这是一个很实用的技巧：让 `port_guard` 尽快释放锁
- 如果你把 emit/字符串构建也放在锁里，会导致写命令更容易被阻塞

这段代码是你学习 Rust 并发最好的“实战样本”之一：简单，但包含了 Arc/Mutex/Atomic/move/JoinHandle 的全套基本功。

### 5.6 错误处理：先懂 `Result + ?`，再升级到 `thiserror`

本项目目前大量使用：
- `Result<T, String>`
- `map_err(|e| e.to_string())?`

这对新手很友好：能先跑起来。

但当你要做“可维护”的工程时，会遇到问题：
- 字符串难以分类：前端无法可靠地根据错误类型做 UI 提示
- 代码里充满 `.to_string()`：信息不结构化

所以在改进计划（M2）里建议引入 `thiserror`，把错误变成 enum，例如：
```rust
#[derive(thiserror::Error, Debug)]
pub enum SerialError {
    #[error("port not open")]
    PortNotOpen,
    #[error("unsupported stop bits: {0}")]
    UnsupportedStopBits(f32),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
```

你不用立刻能写出来，但你要先有这个方向：Rust 的工程错误处理一般是“结构化的 enum”，而不是满天飞的 String。

对应 The Book：第 9 章（错误处理）

### 5.7 事件 payload：为什么要 `Serialize`（以及前端如何收到）

看 `src-tauri/src/serial/mod.rs` 里用于推送的事件结构体（简化展示）：
```rust
#[derive(Clone, Debug, Serialize)]
struct SerialDataEvent {
    port: String,
    timestamp_ms: u128,
    data_hex: String,
    data_ascii: String,
}
```

你要理解：
- 事件 payload 最终会被序列化成 JSON 发给前端，所以必须实现 `Serialize`
- 这也是为什么前端能在 `event.payload` 里拿到一个普通 JS 对象
- `String::from_utf8_lossy(...)` 是一个“尽量不崩”的策略：即使串口数据不是合法 UTF-8，也能给你一个可显示的文本（会用替换字符占位）

一个小建议（后续 M3/M2 可做）：
- 把事件名 `"serial-data"` 提成常量，避免拼写错误
- 高频数据时考虑批量/节流推送，避免事件风暴

---

## 6. 文件导出与安全：为什么要清洗文件名

打开：`src-tauri/src/storage.rs`

核心代码：
```rust
let filename = sanitize_filename(request.filename.unwrap_or_else(|| {
    format!("serial-log-{}.txt", timestamp)
}));
let path = std::env::temp_dir().join(filename);
fs::write(&path, request.content)?;
```

你要理解两件事：
1) 为什么文件名要清洗？
- 文件名来自前端输入，必须当成“不可信输入”
- Windows 有一堆非法字符（`< > : " / \\ | ? *`），不处理就会写文件失败或产生奇怪问题

2) 为什么当前写 temp 目录？
- 这是一个“最小可用”的实现：权限问题少
- 但用户体验一般：用户可能不知道文件在哪
- 所以改进计划（M4）建议接 `tauri-plugin-dialog` 让用户选路径

对应 The Book：第 12 章（I/O 与组织代码）

---

## 7. 插件接口：trait 是 Rust 的扩展点

打开：`src-tauri/src/plugins/mod.rs`

核心接口：
```rust
pub trait ProtocolParser {
    fn name(&self) -> &'static str;
    fn parse(&self, input: &[u8]) -> ParsedFrame;
}
```

你要学会两种“入门级插件化”思维：

1) trait 定义能力（接口）
- `ProtocolParser` 描述了“能解析字节流”的能力
- 任何 struct 只要 `impl ProtocolParser`，就能成为一个解析器

2) 数据用借用传递（`&[u8]`）
- 解析输入用 `&[u8]`，避免复制
- 这既是性能考虑，也是 Rust 的所有权/借用思想的自然结果

对应 The Book：第 10 章（trait）

---

## 8. 测试：如何在本项目里养成“不会退步”的习惯

你会在多个文件看到：
```rust
#[cfg(test)]
mod tests {
    #[test]
    fn xxx() { ... }
}
```

这是 Rust 的标准单测写法：
- `#[cfg(test)]`：只在 `cargo test` 时编译这些代码
- `#[test]`：标记测试函数

本项目里适合新手学习的测试例子：
- 纯函数测试：`decode_hex` / `crc16_ibm` / `sanitize_filename`
- 分支测试：端口未打开时 `write_data` / `set_port_params` 要报错

你可以打开 `src-tauri/src/serial/mod.rs` 底部的 `mod tests`，学习这种写法：
```rust
#[test]
fn decode_hex_rejects_invalid() {
    assert!(decode_hex("0G").is_err());
    assert!(decode_hex("ABC").is_err());
}
```

对应 The Book：第 11 章（测试）

---

## 9. 新手练习（从易到难，强烈推荐）

这些练习都不需要你一次性重构，只要“小步修改 + `cargo test` 绿”，你就会进步很快。

### 练习 0：新增一个最简单的 Tauri 命令（体验 command 全流程）

目标：从 0 体验一次 "写 Rust 命令 -> 注册 -> 前端调用" 的完整闭环。

建议做法（尽量保持简单）：
1) 新增一个命令，返回后端版本信息（完全不依赖串口，稳定可测）
2) 在 `src-tauri/src/main.rs` 把它加入 `generate_handler![...]`
3) 前端用 `invoke('get_backend_info')` 调用，并把结果输出到控制台或 UI

你会用到的技巧：
- `env!("CARGO_PKG_VERSION")`：编译期注入版本号字符串
- `#[derive(Serialize)]`：把返回值变成可序列化 JSON

对应 The Book：第 3 章（函数）、第 7 章（模块）、第 10 章（trait/derive 的直觉）

### 练习 1：把 parity/flow_control 从 String 改成 enum（类型建模）
涉及文件：`src-tauri/src/serial/mod.rs`

为什么做：
- 现在 parity 是 `String`，拼错（"NOne"/"nonee"）只能运行时报错
- 改成 enum 后，很多错误会在编译期消失

你要用到的知识：
- enum + serde（The Book 第 6 章）
- `match` + `Result`（第 6/9 章）

### 练习 2：把 stop_bits 从 f32 改成 enum（避免浮点坑）
目标：
- 让 UI 层不再能传 1.5 这种后端不支持的值（或明确支持）

你要用到的知识：
- 类型设计（struct/enum）
- 错误处理（Result）

### 练习 3：用 thiserror 定义 SerialError（结构化错误）
目标：
- 前端能收到错误码并展示人类可读提示

你要用到的知识：
- enum 错误体系
- `From`/`?` 自动转换（第 9 章）

### 练习 4：引入 tracing（可观测性）
目标：
- 你能在日志里看到 open/close/write/read 的完整链路

你要用到的知识：
- 宏、订阅器、日志等级

### 练习 5：用 channel 改造读写（并发架构）
目标：
- 减少 `Arc<Mutex<SerialPort>>` 争用，改善吞吐
- close 更快退出（不再依赖 read timeout）

你要用到的知识：
- channel/actor（第 16 章）

### 练习 6：写一个新的协议解析器（实现 `ProtocolParser`）
涉及文件：`src-tauri/src/plugins/mod.rs`

目标：
- 新增一个 parser（例如 `StatsParser`）：输出长度、HEX，并额外输出一些统计（如 0x00 个数、ASCII 可打印比例等）
- 给它写单元测试（参考 `DummyParser` 的测试）

你要用到的知识：
- trait + `impl`（第 10 章）
- `&[u8]` slice（第 4 章的借用思维）
- 单元测试（第 11 章）

### 练习 7：按 `PROJECT_DESIGN.md` 拆分串口模块（模块化重构）
涉及文件：`src-tauri/src/serial/mod.rs`（以及新增的子模块文件）

目标：
- 把单文件大模块拆成：
  - `src-tauri/src/serial/types.rs`
  - `src-tauri/src/serial/manager.rs`
  - `src-tauri/src/serial/reader.rs`
- 外部 API 不变（`main.rs` 里注册的命令名不变）
- `cargo test` 仍然全绿

推荐拆分顺序（不要一口吃成胖子）：
1) 先移动纯类型（request/response/event struct）
2) 再移动纯函数（hex/crc/时间戳等 helper）
3) 最后移动带状态/线程的逻辑（open/close/read loop）

你要用到的知识：
- 模块与可见性（第 7 章）
- Rust 编译错误的阅读能力（这是练习的核心收益）

---

## 10. 常见报错与排查思路（新手必看）

1) `method ... not found` 但你“明明看文档有这个方法”
- 典型原因：方法来自 trait，你没 `use` 那个 trait
- 本项目例子：`AppHandle.emit` 需要 `use tauri::Emitter;`

2) `cannot move out of borrowed content`
- 你在借用（`&T`）的时候想把 `T` 的所有权拿走
- 解决思路：要么改成借用（传 `&T`），要么明确 `clone()`（付出拷贝成本换简单）

3) `use of moved value`
- 变量已经被 move 了（所有权交出去了），不能再用
- 新手最常见场景：把 `String` move 进线程后，还想在外面用

4) `poisoned lock`
- 某个线程在持锁时 panic，Mutex 进入 poisoned 状态
- 本项目目前是直接转成字符串报错（后续可做更细的错误类型）

排查小技巧：
- 把编译错误复制到搜索引擎（Rust 报错信息质量很高）
- 先看“报错发生的第一行”，不要只看最后一行

---

## 11. 推荐学习路线（把 The Book 和本项目绑在一起）

你可以按 5 个阶段走（每阶段 1-2 天都行，别急）：

阶段 A：能跑起来
- 跑 `cd src-tauri && cargo test`
- 读 `src-tauri/src/main.rs`，理解命令注册与 state
- The Book：第 1/3 章

阶段 B：吃透所有权（Rust 入门的分水岭）
- 回到 `src-tauri/src/serial/mod.rs`：
  - 看 `String` / `&str`
  - 看 `move ||` 为什么必须
  - 看 `&buffer[..bytes_read]` 这种 slice
- The Book：第 4 章（所有权/借用/生命周期）

阶段 C：struct/enum + 错误处理
- 把 `PortParams` 当作你的练习对象：想想哪些字段应该是 enum
- 看 `Result` / `?` / `map_err`
- The Book：第 5/6/9 章

阶段 D：并发入门（Arc/Mutex/Atomic）
- 精读 `start_reader`：线程、锁、原子停止信号
- The Book：第 16 章

阶段 E：工程化（测试/日志/模块）
- 看项目现有测试，学会写一个你自己的测试
- 学会 `cargo fmt` / `clippy` / `tracing`
- The Book：第 11/7 章（测试/模块）

你把这 5 个阶段吃透，就能读懂并改动本项目 80% 的 Rust 后端代码。

### The Book -> 本项目对照表（建议收藏）

| The Book 章节 | 你要学的概念 | 在本项目里看哪里 | 你可以做的练习 |
|---|---|---|---|
| 第 3 章 | 基础语法、函数、方法调用 | `src-tauri/src/main.rs`、`src-tauri/src/serial/mod.rs` 的函数签名 | 练习 0 |
| 第 4 章 | 所有权/借用/slice | `map_parity(&str)`、`move ||`、`&buffer[..bytes_read]` | 练习 1/2 |
| 第 5 章 | struct 与 `impl` | `PortParams`、`impl Default for PortParams`、`SerialState::new()` | 练习 1/2 |
| 第 6 章 | enum/Option/match | `Option<String>` + `as_deref()`、`map_data_bits`/`map_parity` | 练习 1/2 |
| 第 7 章 | 模块与可见性 | `mod serial;`、（后续拆分 `types/manager/reader`） | 练习 7（配合 M2） |
| 第 9 章 | Result/`?`/错误处理 | `list_ports`、`decode_hex`、`map_err` | 练习 3 |
| 第 10 章 | trait/生命周期直觉 | `ProtocolParser`、`State<'_, SerialState>`、`Emitter` | 练习 6 |
| 第 11 章 | 测试 | `src-tauri/src/*` 底部的 `mod tests` | 给练习 0/1 写测试 |
| 第 13 章 | 迭代器/闭包（直觉） | `iter().map().collect()` | 给 `list_ports` 写更清晰的拆分（可选） |
| 第 16 章 | 并发 | `start_reader`、`Arc<Mutex<...>>`、`AtomicBool` | 练习 5 |

---

## 附：前端 <-> 后端的完整链路图（建立全局感）

（你可以把它当成“这项目到底怎么动起来”的心智模型）

1) 前端点击 "连接"
   - `invoke('open_port', { port, params })`
2) Rust `open_port`
   - 打开串口
   - 启动读线程 `start_reader(...)`
3) 读线程读到数据
   - `emit('serial-data', { port, timestamp_ms, data_hex, data_ascii })`
4) 前端监听事件
   - `listen('serial-data', (event) => updateReceiveArea(event.payload))`
5) 前端发送
   - `invoke('write_data', { handle, data, encoding })`
6) Rust `write_data`
   - 写入串口

只要你能在代码里把这条链路完整走通一次（哪怕只是“看懂”，不改代码），你就正式入门了。
