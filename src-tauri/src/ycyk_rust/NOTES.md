# Ycyk Rust 逐行笔记（面向新手）

这份笔记是 **中文、面向完全新手** 的逐行讲解，配合 `src-tauri/src/ycyk_rust/mod.rs` 阅读。  
目标：让你不看官方文档也能读懂每一段代码，同时知道背后的 Rust 理论点。

阅读方式建议：
1) 先读“全局结构与类型说明”
2) 再按函数顺序看“逐行拆解”
3) 最后对照 `tests.rs` 理解验证思路

---

## 0. 全局结构与类型说明

### 模块导入（imports）
```rust
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
```
- `File`：文件句柄，负责读文件内容（用于 CRC 分块）。
- `Read`：Rust 的 **trait（特征）**，提供 `.read()` 方法；没有它就不能读字节。
- `Path`：路径类型；配合 `AsRef<Path>` 让函数接受 `&str`、`String`、`PathBuf` 等多种类型。

### 错误类型与 Result
核心思想：**Rust 强制你面对错误**。这个模块用 `YcykError` 来描述“可能失败的原因”。

```rust
pub enum YcykError { ... }
pub type YcykResult<T> = Result<T, YcykError>;
```
你会看到很多函数返回 `YcykResult<Vec<u8>>`，意思是：
- 成功 -> 返回帧数据（`Vec<u8>`）
- 失败 -> 返回错误类型（`YcykError`）

### 结构体 `Ycyk422Work`
这是 Rust 版的“类”，保存所有状态：
```rust
pub struct Ycyk422Work {
    pub file_count: u16,
    pub cmd_count: u16,
    pub frame_size: u32,
    pub frames: u32,
    pub segment_size: u32,
    pub segments: u16,
    pub segments_end: u32,
    pub segments_end_frames: u16,
    pub if_file_divide: u8,
    pub file_seg_length: u32,
    pub apid: u8,
    pub flash: u8,
}
```
字段新手解释：
- `file_count` / `cmd_count`：14 bit 计数器（Python 里是 `0x3fff`）。
- `frame_size` / `frames` / `segment_size`：帧长度、帧数、段大小。
- `segments` / `segments_end` / `segments_end_frames`：分段计算结果。
- `if_file_divide`：标志是否分段。
- `file_seg_length`：每段的长度（或整文件长度）。
- `apid` / `flash`：协议中 APID 相关字段。

---

## 1. 错误类型逐行讲解（`YcykError`）

```rust
#[derive(Debug)]
pub enum YcykError {
    DataTooLarge { size: usize },
    FileTooLarge { size: u64 },
    FrameTooShort { expected: usize, actual: usize },
    InvalidFileLength { size: u32 },
    Io(io::Error),
    UnsupportedLength { len: usize },
    ValueTooLarge { value: u32, len: usize },
}
```
逐行说明：
1. `#[derive(Debug)]`：自动实现 `Debug`，方便 `{:?}` 打印。
2. `enum YcykError`：把所有“可能的错误类型”列出来，结构化管理。
3. `DataTooLarge`：数据太长，2 字节长度放不下。
4. `FileTooLarge`：文件太大，超出 `u32` 的范围。
5. `FrameTooShort`：帧头长度不足，防止索引越界。
6. `InvalidFileLength`：文件长度不合法（0）。
7. `Io(io::Error)`：文件读写产生的系统错误。
8. `UnsupportedLength`：请求的字节长度不是 1/2/4。
9. `ValueTooLarge`：数字太大，写不进指定字节数。

`Display` 和 `Error` 实现的意义：
```rust
impl std::fmt::Display for YcykError { ... }
impl std::error::Error for YcykError {}
```
- `Display`：能用 `{}` 打印更友好信息。
- `Error`：让它变成“标准错误类型”，可与 `?` 配合。

`From<io::Error>`：
```rust
impl From<io::Error> for YcykError {
    fn from(error: io::Error) -> Self {
        YcykError::Io(error)
    }
}
```
- 这是 Rust 的 **自动错误转换机制**。
- 你在函数里写 `File::open(path)?` 时，`io::Error` 会自动变成 `YcykError::Io`。

---

## 2. 默认值与构造函数（`Default` / `new`）

```rust
impl Default for Ycyk422Work {
    fn default() -> Self {
        let frame_size = 1000;
        let frames = 100;
        let segment_size = frame_size * frames;
        Self { ... }
    }
}
```
逐行说明：
1. `impl Default`：实现默认值。
2. `frame_size` / `frames`：常量值，与 Python 中一致。
3. `segment_size = frame_size * frames`：段大小。
4. `Self { ... }`：结构体初始化，必须把所有字段都赋值。

`new()`：
```rust
pub fn new() -> Self {
    Self::default()
}
```
- Rust 没有固定 `__init__`，所以习惯用 `new()`。

---

## 3. 逐行讲解：每一个函数

下面每个函数都用“作用 + 逐行解释 + Rust 知识点”三段讲解。

### 3.1 `check_apid`

**作用**：根据 `flash` 设置 `apid`，写入 header 字段。

```rust
pub fn check_apid(&mut self, frame: &mut [u8]) -> YcykResult<()> {
    if self.flash == 0xFA { self.apid = 0x1D; }
    else if self.flash == 0xFF { self.apid = 0x18; }

    ensure_len(frame, 4)?;
    frame[2] = (frame[2] & 0b1111_1000) | ((self.apid >> 4) & 0b0000_1111);
    frame[3] = (frame[3] & 0b0000_1111) | ((self.apid & 0b0000_1111) << 4);
    Ok(())
}
```
逐行解释：
1. `&mut self`：函数会修改结构体内部状态。
2. `frame: &mut [u8]`：可变切片，代表一段字节数组。
3. `if self.flash == 0xFA ...`：和 Python `is` 不同，Rust 必须用 `==`。
4. `ensure_len(frame, 4)?`：确保有至少 4 字节，防止 `frame[2]` 越界。
5. `frame[2] = ...`：位运算写高 4 bit。
6. `frame[3] = ...`：位运算写低 4 bit。
7. `Ok(())`：成功返回空值。

Rust 知识点：
- **可变借用**：`&mut`。
- **切片**：`&[u8]` / `&mut [u8]`。
- **`?` 语法**：错误传播。
- **位运算**：`& | << >>`。

---

### 3.2 `binary_print_hex`

```rust
pub fn binary_print_hex(&self, _byte_array: &[u8]) {}
```
- 保留接口占位，不打印内容。
- `_byte_array` 前的 `_` 表示“我知道这个参数没用”，避免编译器警告。

---

### 3.3 CRC 相关

#### `crc16_ccitt_false`
```rust
pub fn crc16_ccitt_false(data: &[u8]) -> u16 {
    crc16_ccitt_false_update(0xFFFF, data)
}
```
- 直接调用底层 CRC 更新函数，初始值 0xFFFF 对应 CCITT-FALSE。

#### `calculate_crc16_ccitt_false_with_binary`
```rust
pub fn calculate_crc16_ccitt_false_with_binary<P: AsRef<Path>>(
    &self,
    file_path: P,
) -> YcykResult<u16> {
    let mut file = File::open(file_path)?;
    let mut crc: u16 = 0xFFFF;
    let mut buffer = [0u8; 1024];

    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 { break; }
        crc = crc16_ccitt_false_update(crc, &buffer[..count]);
    }
    Ok(crc)
}
```
逐行解释：
1. `P: AsRef<Path>`：函数参数可以是 `&str`、`String`、`PathBuf`。
2. `File::open(file_path)?`：打开文件，失败返回 `YcykError::Io`。
3. `buffer = [0u8; 1024]`：固定 1KB 缓冲。
4. `file.read(&mut buffer)?`：读取到 buffer，返回字节数。
5. `if count == 0`：EOF，结束。
6. `&buffer[..count]`：只取有效部分，避免脏数据。

Rust 知识点：
- **泛型** + `AsRef<Path>`。
- **`Read` trait**。
- **切片范围** `[..count]`。

---

### 3.4 累加校验

#### `reverse_accumulate`
```rust
pub fn reverse_accumulate(&self, byte_stream: &[u8]) -> u16 {
    let mut checksum: u16 = 0;
    for &value in byte_stream.iter().skip(2) {
        checksum = checksum.wrapping_add(value as u16);
    }
    !checksum
}
```
- `iter().skip(2)`：从索引 2 开始（Python 里也如此）。
- `wrapping_add`：防止溢出 panic，符合 C/Python 的“自然溢出”行为。
- `!checksum`：按位取反。

#### `reverse_accumulate_error`
同样结构，但使用 XOR：
```rust
accumulator ^= value as u16;
```

---

### 3.5 `int_to_bytes_struct`
```rust
pub fn int_to_bytes_struct(&self, int_num: u32, len: usize) -> YcykResult<Vec<u8>> {
    match len {
        1 => { ... }
        2 => { ... }
        4 => { ... }
        _ => Err(YcykError::UnsupportedLength { len }),
    }
}
```
- `match` 是 Rust 最核心的分支语法，类似 `switch` 但更强。
- `to_be_bytes()`：大端序。
- 如果数值放不进指定长度 -> 返回 `ValueTooLarge`。

---

### 3.6 `refactor_begin`
```rust
pub fn refactor_begin(&mut self, flash: u8, mem: u8) -> YcykResult<Vec<u8>> {
    self.flash = flash;
    let mut begin_array = vec![0xEB, 0x90, 0x01, 0x80, 0xC0, 0x00, 0x00, 0x03, 0x01, 0xAF];

    self.wrap_cmd_count();
    write_cmd_count(&mut begin_array, self.cmd_count)?;
    self.check_apid(&mut begin_array)?;
    self.cmd_count = self.cmd_count.wrapping_add(1);

    begin_array.extend_from_slice(&self.int_to_bytes_struct(flash as u32, 1)?);
    begin_array.extend_from_slice(&self.int_to_bytes_struct(mem as u32, 1)?);

    let accumulator = self.reverse_accumulate(&begin_array);
    begin_array.extend_from_slice(&self.int_to_bytes_struct(accumulator as u32, 2)?);
    self.binary_print_hex(&begin_array);
    Ok(begin_array)
}
```
逐行解释：
1. `self.flash = flash`：保存 flash 状态，后续 APID 取值依赖它。
2. `vec![...]`：创建初始帧头。
3. `wrap_cmd_count()`：计数器超过 0x3FFF 时归零。
4. `write_cmd_count`：把 14-bit 写入到 header 的第 4/5 字节。
5. `check_apid`：设置 APID 位域。
6. `cmd_count` 自增：与 Python 的行为一致。
7. `extend_from_slice`：追加 flash/mem 字段。
8. `reverse_accumulate`：计算校验和。
9. `int_to_bytes_struct(..., 2)`：把校验写入 2 字节。

---

### 3.7 `get_frame_segment`
```rust
pub fn get_frame_segment(&mut self, file_length_all: u32) -> YcykResult<()> { ... }
```
- Rust 里所有字段必须显式更新。
- 使用 `/` 和 `%` 计算段数和剩余长度。
- 如果文件长度为 0，立即返回错误。

关键点：
- `self.segments` 是 `u16`，所以需要安全转换。
- 与 Python 一样：如果有余数，就多加一个 segment。

---

### 3.8 `send_begin`
```rust
pub fn send_begin<P: AsRef<Path>>(
    &mut self,
    file_path: P,
    flash: u8,
    mem: u8,
) -> YcykResult<Vec<u8>> { ... }
```
关键步骤：
1. `file_path.metadata()?.len()`：获取文件大小。
2. 如果文件太大（> u32），返回 `FileTooLarge`。
3. `get_frame_segment`：计算段信息。
4. 拼接 header，写入 cmd_count 和 apid。
5. 写入 `flash`/`mem`。
6. `combine_file_devide = (if_file_divide << 14) | segments`：组合分段信息。
7. 写入 `file_seg_length` 与 `segments_end`（4 字节大端）。
8. `calculate_crc16_ccitt_false_with_binary`：文件 CRC16。
9. `reverse_accumulate`：帧校验和。

Rust 理论：
- `AsRef<Path>`：参数更灵活。
- `?`：自动传播错误。
- `Vec<u8>` 拼接是 **可变** 操作。

---

### 3.9 `serial_file_once`
```rust
pub fn serial_file_once<P: AsRef<Path>>(&self, filename: P) -> YcykResult<Vec<u8>> {
    Ok(std::fs::read(filename)?)
}
```
- 一次性把文件读到内存，返回 `Vec<u8>`。
- 用 `std::fs::read` 简化操作。

---

### 3.10 `send_datas`
```rust
pub fn send_datas(
    &mut self,
    seg: u16,
    group_flag: u8,
    file_data: &[u8],
) -> YcykResult<Vec<u8>> { ... }
```
逐行逻辑：
1. `wrap_file_count()`：超过 0x3FFF 则归零。
2. 如果 `group_flag == 1`，强制 `file_count = 0`。
3. 校验 `file_data` 长度是否超出 `u16` 能表示范围。
4. `packet_len = file_data.len() + 1`（Python 同逻辑）。
5. 创建 header `[0xEB, 0x90, 0x01, 0x8F, 0xC0, 0x00]`。
6. `write_file_count`：把 `group_flag` 和 `file_count` 写进 header。
7. `check_apid`：设置 APID。
8. 追加 `packet_len`、`seg`、`file_data`。
9. 计算 `reverse_accumulate`，追加校验和。

Rust 理论：
- `&[u8]` 是 **不可变借用**，不会复制数据。
- `extend_from_slice` 是最常用的拼接方式。

---

### 3.11 `send_heart`
固定心跳帧，流程与其他帧一致：
1) 构造 header
2) 计算校验和
3) 返回 `Vec<u8>`

---

### 3.12 `get_refactor_result`
- 与 `refactor_begin` 相同结构，只是 opcode 不同。
- 依然要写 cmd_count、apid、checksum。

---

### 3.13 `send_finish` / `send_reboot` / `send_version_check`
- 三者逻辑完全一致，只是指令码不同。
- 统一流程：
  1) header
  2) cmd_count + apid
  3) packet_len
  4) command code
  5) checksum

---

### 3.14 `send_ftp_start`
```rust
pub fn send_ftp_start(&mut self) -> YcykResult<Vec<u8>> {
    self.send_reboot()
}
```
- 直接复用 `send_reboot`，减少重复代码。

---

### 3.15 `send_stars_info`
- 固定大数组 + 校验。
- 大数组用 `vec![ ... ]` 直接写明。
- 末尾追加 `reverse_accumulate` 的校验值。

---

### 3.16 计数器辅助函数
```rust
fn wrap_cmd_count(&mut self) { if self.cmd_count > 0x3FFF { self.cmd_count = 0; } }
fn wrap_file_count(&mut self) { if self.file_count > 0x3FFF { self.file_count = 0; } }
```
- Rust 不会自动溢出，要自己控制计数器范围。

---

## 4. Helper 函数逐行说明

### `ensure_len`
```rust
fn ensure_len(frame: &[u8], expected: usize) -> YcykResult<()> {
    if frame.len() < expected {
        return Err(YcykError::FrameTooShort { expected, actual: frame.len() });
    }
    Ok(())
}
```
- Rust 数组越界会 panic，所以必须先检查长度。

### `write_cmd_count`
```rust
frame[4] = (frame[4] & !0x3F) | ((count >> 8) as u8 & 0x3F);
frame[5] = count as u8;
```
- 把 14-bit 计数器写入 header：
  - 高 6 位写入 `frame[4]` 低 6 bit。
  - 低 8 位写入 `frame[5]`。

### `write_file_count`
```rust
frame[4] &= !0xC0;
frame[4] |= (group_flag & 0x03) << 6;
frame[4] &= !0x3F;
frame[4] |= ((count >> 8) as u8 & 0x3F);
frame[5] = count as u8;
```
- 前 2 bit 写 `group_flag`。
- 后 6 bit 写 `file_count` 高位。
- `frame[5]` 写低 8 bit。

### `crc16_ccitt_false_update`
- 标准 CRC 循环，按位移位。
- `if (crc & 0x8000) != 0` 是典型 CRC 多项式实现方式。

---

## 5. tests.rs 说明（为什么这样测）

- **CRC 向量测试**：`"123456789" -> 0x29B1` 是 CRC16-CCITT-FALSE 的标准测试向量。
- **reverse_accumulate**：测试是否从索引 2 开始并取反。
- **check_apid**：验证 APID 写入到正确位域。
- **get_frame_segment**：保证分段逻辑正确。
- **send_begin / send_datas**：验证帧长度和校验和附加正确。

---

## 6. 常见新手问题（避免踩坑）

1) **为什么要 `wrapping_add`？**  
   Rust 默认溢出会 panic，协议校验需要“自然溢出”效果。

2) **为什么不用 `is` 比较？**  
   `is` 是 Python 的身份比较，Rust 里必须用 `==`。

3) **`&[u8]` 和 `Vec<u8>` 有什么区别？**  
   - `Vec<u8>` 是“拥有数据”的容器。  
   - `&[u8]` 是“借用视图”，不复制，效率更高。

4) **为什么每个函数都返回 `Result`？**  
   Rust 强制你处理错误，协议开发更安全。

---

## 7. 你可以继续练习的方向

1) 把 `send_finish` / `send_reboot` / `send_version_check` 合并为一个“通用指令帧构造函数”。
2) 为每种帧类型写更严格的字段断言测试。
3) 把 `YcykError` 拆分成更细的错误码（供 UI 显示）。

