// 标准库：文件 IO + 读写 trait + 路径类型
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

/// 组帧过程中可能出现的错误类型。
/// 知识点：enum + Result + 自定义错误 + Display/From。
#[derive(Debug)]
pub enum YcykError {
    // payload 超过 2 字节长度字段的可表达范围
    DataTooLarge { size: usize },
    // 文件长度超出 u32（协议字段为 4 字节）
    FileTooLarge { size: u64 },
    // 帧长度不足，防止索引越界
    FrameTooShort { expected: usize, actual: usize },
    // 文件长度为 0 或其他非法值
    InvalidFileLength { size: u32 },
    // IO 层错误（打开/读取文件失败等）
    Io(io::Error),
    // int_to_bytes_struct 请求了非 1/2/4 的长度
    UnsupportedLength { len: usize },
    // 数值太大，无法塞进指定字节数
    ValueTooLarge { value: u32, len: usize },
}

/// 让错误可以用 `{}` 打印（更友好）。
/// 知识点：trait 实现（std::fmt::Display）。
impl std::fmt::Display for YcykError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            YcykError::DataTooLarge { size } => {
                write!(formatter, "data too large for packet: {}", size)
            }
            YcykError::FileTooLarge { size } => write!(formatter, "file too large: {}", size),
            YcykError::FrameTooShort { expected, actual } => write!(
                formatter,
                "frame too short: expected at least {}, got {}",
                expected, actual
            ),
            YcykError::InvalidFileLength { size } => {
                write!(formatter, "invalid file length: {}", size)
            }
            YcykError::Io(error) => write!(formatter, "io error: {}", error),
            YcykError::UnsupportedLength { len } => {
                write!(formatter, "unsupported length: {}", len)
            }
            YcykError::ValueTooLarge { value, len } => {
                write!(formatter, "value {} too large for {} bytes", value, len)
            }
        }
    }
}

/// 标记这是标准错误类型，便于与 `?` 配合。
impl std::error::Error for YcykError {}

/// 允许 `io::Error` 自动转成 `YcykError`。
/// 知识点：From/Into + `?` 的错误转换。
impl From<io::Error> for YcykError {
    fn from(error: io::Error) -> Self {
        YcykError::Io(error)
    }
}

/// 统一 Result 类型别名，便于阅读。
pub type YcykResult<T> = Result<T, YcykError>;

/// 状态结构体（对应 Python 类的成员变量）。
/// 知识点：struct/可变性/所有权。
#[derive(Debug, Clone)]
pub struct Ycyk422Work {
    // 文件帧计数器（14-bit）
    pub file_count: u16,
    // 命令计数器（14-bit）
    pub cmd_count: u16,
    // 单帧大小（字节）
    pub frame_size: u32,
    // 每段帧数
    pub frames: u32,
    // 每段总大小（frame_size * frames）
    pub segment_size: u32,
    // 段数（根据文件长度计算）
    pub segments: u16,
    // 最后一段实际长度
    pub segments_end: u32,
    // 最后一段的帧数
    pub segments_end_frames: u16,
    // 是否分段标志（高 2 bit）
    pub if_file_divide: u8,
    // 每段长度（或整文件长度）
    pub file_seg_length: u32,
    // APID（从 flash 推导）
    pub apid: u8,
    // flash 类型（协议字段）
    pub flash: u8,
}

/// 默认值实现（代替 Python 的 __init__ 初始化常量）。
/// 知识点：Default trait + 关联函数。
impl Default for Ycyk422Work {
    fn default() -> Self {
        let frame_size = 1000; // Python 默认帧长
        let frames = 100; // Python 默认帧数
        let segment_size = frame_size * frames; // 段大小
        Self {
            file_count: 0,
            cmd_count: 0,
            frame_size,
            frames,
            segment_size,
            segments: 0,
            segments_end: 0,
            segments_end_frames: 0,
            if_file_divide: 0,
            file_seg_length: 0,
            apid: 0,
            flash: 0,
        }
    }
}

impl Ycyk422Work {
    /// 构造函数：返回默认配置的实例。
    /// 知识点：关联函数（associated function）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 根据 flash 设置 apid，并写入帧头的位域。
    /// 知识点：位运算、可变借用、切片索引安全。
    pub fn check_apid(&mut self, frame: &mut [u8]) -> YcykResult<()> {
        // 根据 flash 值选择 APID（保持与 Python 逻辑一致）
        if self.flash == 0xFA {
            self.apid = 0x1D;
        } else if self.flash == 0xFF {
            self.apid = 0x18;
        }

        ensure_len(frame, 4)?; // 防越界（Rust 下标越界会 panic）
        // frame[2] 低 4 bit 写 apid 高 4 bit
        frame[2] = (frame[2] & 0b1111_1000) | ((self.apid >> 4) & 0b0000_1111);
        // frame[3] 高 4 bit 写 apid 低 4 bit
        frame[3] = (frame[3] & 0b0000_1111) | ((self.apid & 0b0000_1111) << 4);
        Ok(())
    }

    /// 占位：保留与 Python 接口一致的调试输出函数。
    pub fn binary_print_hex(&self, _byte_array: &[u8]) {}

    /// 计算 CRC16-CCITT-FALSE（内存数据版）。
    /// 知识点：纯函数、切片。
    pub fn crc16_ccitt_false(data: &[u8]) -> u16 {
        crc16_ccitt_false_update(0xFFFF, data) // 初始值 0xFFFF -> CCITT-FALSE
    }

    /// 计算文件的 CRC16-CCITT-FALSE（分块读取）。
    /// 知识点：Read trait + 循环读取 + `?` 传播错误。
    pub fn calculate_crc16_ccitt_false_with_binary<P: AsRef<Path>>(
        &self,
        file_path: P,
    ) -> YcykResult<u16> {
        let mut file = File::open(file_path)?; // 打开文件失败会返回 YcykError::Io
        let mut crc: u16 = 0xFFFF; // 初始值
        let mut buffer = [0u8; 1024]; // 1KB 缓冲区

        loop {
            let count = file.read(&mut buffer)?; // 读取到 buffer，返回实际字节数
            if count == 0 {
                break;
            }
            crc = crc16_ccitt_false_update(crc, &buffer[..count]); // 只处理有效字节
        }

        Ok(crc)
    }

    /// 累加和校验：从索引 2 开始累加，再取反。
    /// 知识点：迭代器、wrapping_add、位运算。
    pub fn reverse_accumulate(&self, byte_stream: &[u8]) -> u16 {
        let mut checksum: u16 = 0;
        // 从索引 2 开始（协议定义）
        for &value in byte_stream.iter().skip(2) {
            checksum = checksum.wrapping_add(value as u16); // 溢出时按协议“自然回绕”
        }
        !checksum // 按位取反
    }

    /// XOR 累加校验：从索引 2 开始 XOR，再取反。
    /// 知识点：按位异或 ^ 与取反 !。
    pub fn reverse_accumulate_error(&self, byte_stream: &[u8]) -> u16 {
        let mut accumulator: u16 = 0;
        // 从索引 2 开始 XOR
        for &value in byte_stream.iter().skip(2) {
            accumulator ^= value as u16;
        }
        !accumulator
    }

    /// 按指定字节长度打包整数（大端）。
    /// 知识点：match、整数范围检查、to_be_bytes。
    pub fn int_to_bytes_struct(&self, int_num: u32, len: usize) -> YcykResult<Vec<u8>> {
        match len {
            1 => {
                // 1 字节 -> 必须 <= 0xFF
                if int_num > u8::MAX as u32 {
                    return Err(YcykError::ValueTooLarge { value: int_num, len });
                }
                Ok(vec![int_num as u8])
            }
            2 => {
                // 2 字节 -> 必须 <= 0xFFFF
                if int_num > u16::MAX as u32 {
                    return Err(YcykError::ValueTooLarge { value: int_num, len });
                }
                // 大端序（高字节在前）
                Ok((int_num as u16).to_be_bytes().to_vec())
            }
            // 4 字节 -> 直接转大端
            4 => Ok(int_num.to_be_bytes().to_vec()),
            _ => Err(YcykError::UnsupportedLength { len }),
        }
    }

    /// 组装“重构开始帧”。
    /// 知识点：Vec 追加、位域写入、校验和。
    pub fn refactor_begin(&mut self, flash: u8, mem: u8) -> YcykResult<Vec<u8>> {
        self.flash = flash;
        let mut begin_array = vec![
            0xEB, 0x90, 0x01, 0x80, 0xC0, 0x00, 0x00, 0x03, 0x01, 0xAF,
        ];

        self.wrap_cmd_count(); // 防止 14-bit 溢出
        write_cmd_count(&mut begin_array, self.cmd_count)?; // 写入 14-bit cmd_count
        self.check_apid(&mut begin_array)?;
        self.cmd_count = self.cmd_count.wrapping_add(1);

        begin_array.extend_from_slice(&self.int_to_bytes_struct(flash as u32, 1)?); // flash
        begin_array.extend_from_slice(&self.int_to_bytes_struct(mem as u32, 1)?); // mem

        let accumulator = self.reverse_accumulate(&begin_array);
        begin_array.extend_from_slice(&self.int_to_bytes_struct(accumulator as u32, 2)?); // 校验和
        self.binary_print_hex(&begin_array);
        Ok(begin_array)
    }

    /// 计算分段信息（segments / segments_end / segments_end_frames）。
    /// 知识点：整数除法与取模、状态更新。
    pub fn get_frame_segment(&mut self, file_length_all: u32) -> YcykResult<()> {
        if file_length_all == 0 {
            return Err(YcykError::InvalidFileLength { size: file_length_all });
        }

        // 段数 = 总长度 / 段大小
        self.segments = (file_length_all / self.segment_size) as u16;
        // 最后一段剩余长度
        self.segments_end = file_length_all % self.segment_size;

        if self.segments_end != 0 {
            self.segments = self.segments.wrapping_add(1); // 有余数则段数 +1
            self.segments_end_frames = (self.segments_end / self.frame_size) as u16; // 剩余帧数
            if (self.segments_end % self.frame_size) != 0 {
                self.segments_end_frames = self.segments_end_frames.wrapping_add(1); // 余数再 +1 帧
            }
        } else {
            self.segments_end_frames = self.frames as u16; // 刚好整段
        }

        if self.segments == 1 {
            self.if_file_divide = 0; // 不分段
            self.file_seg_length = file_length_all; // 整文件长度
        } else if self.segments == 0 {
            return Err(YcykError::InvalidFileLength { size: file_length_all });
        } else {
            self.if_file_divide = 0b11; // 分段发送标志
            self.file_seg_length = self.segment_size; // 每段长度
        }

        Ok(())
    }

    /// 组装“发送开始帧”。
    /// 知识点：文件长度/CRC、位域组合、Vec 拼接。
    pub fn send_begin<P: AsRef<Path>>(
        &mut self,
        file_path: P,
        flash: u8,
        mem: u8,
    ) -> YcykResult<Vec<u8>> {
        self.flash = flash;
        let file_path = file_path.as_ref();
        let file_size = file_path.metadata()?.len(); // u64：文件大小
        if file_size > u32::MAX as u64 {
            return Err(YcykError::FileTooLarge { size: file_size });
        }

        let file_length_all = file_size as u32;
        self.get_frame_segment(file_length_all)?;

        let mut begin_array = vec![
            0xEB, 0x90, 0x01, 0x80, 0xC0, 0x01, 0x00, 0x10, 0x01, 0x55, 0x18,
        ];

        self.wrap_cmd_count(); // 计数器回绕
        write_cmd_count(&mut begin_array, self.cmd_count)?; // 写入 cmd_count 位域
        self.check_apid(&mut begin_array)?; // 写 APID 位域
        self.cmd_count = self.cmd_count.wrapping_add(1);

        begin_array.extend_from_slice(&self.int_to_bytes_struct(flash as u32, 1)?); // flash
        begin_array.extend_from_slice(&self.int_to_bytes_struct(mem as u32, 1)?); // mem

        let combine_file_devide = ((self.if_file_divide as u16) << 14) | self.segments; // 标志位 + 段数
        begin_array.extend_from_slice(&self.int_to_bytes_struct(combine_file_devide as u32, 2)?); // 分段信息

        begin_array.extend_from_slice(&self.int_to_bytes_struct(self.file_seg_length, 4)?); // 每段长度
        begin_array.extend_from_slice(&self.int_to_bytes_struct(self.segments_end, 4)?); // 最后一段长度

        let crc_return = self.calculate_crc16_ccitt_false_with_binary(file_path)?; // 文件 CRC
        begin_array.extend_from_slice(&self.int_to_bytes_struct(crc_return as u32, 2)?); // CRC 写入

        let accumulator = self.reverse_accumulate(&begin_array); // 校验和
        begin_array.extend_from_slice(&self.int_to_bytes_struct(accumulator as u32, 2)?); // 校验写入

        self.binary_print_hex(&begin_array);
        Ok(begin_array)
    }

    /// 读取整个文件为字节数组（一次性读入内存）。
    /// 知识点：std::fs::read + Result。
    pub fn serial_file_once<P: AsRef<Path>>(&self, filename: P) -> YcykResult<Vec<u8>> {
        Ok(std::fs::read(filename)?)
    }

    /// 组装“数据帧”。
    /// 知识点：长度字段、group_flag 位域、校验和。
    pub fn send_datas(
        &mut self,
        seg: u16,
        group_flag: u8,
        file_data: &[u8],
    ) -> YcykResult<Vec<u8>> {
        self.wrap_file_count(); // 计数器回绕
        if group_flag == 1 {
            self.file_count = 0; // 组起始帧，重置 file_count
        }

        // 协议长度字段是 u16，最多容纳 0xFFFF-1
        if file_data.len() > (u16::MAX as usize - 1) {
            return Err(YcykError::DataTooLarge {
                size: file_data.len(),
            });
        }
        let packet_len = (file_data.len() as u16) + 1; // Python：2 + len - 1

        let mut data_array = vec![0xEB, 0x90, 0x01, 0x8F, 0xC0, 0x00];
        write_file_count(&mut data_array, self.file_count, group_flag)?; // group_flag + file_count
        self.check_apid(&mut data_array)?; // APID 位域

        data_array.extend_from_slice(&self.int_to_bytes_struct(packet_len as u32, 2)?); // 包长度
        data_array.extend_from_slice(&self.int_to_bytes_struct(seg as u32, 2)?); // 段号
        data_array.extend_from_slice(file_data); // payload

        let accumulator = self.reverse_accumulate(&data_array); // 校验和
        data_array.extend_from_slice(&self.int_to_bytes_struct(accumulator as u32, 2)?); // 写入校验

        Ok(data_array)
    }

    /// 组装心跳帧（固定头 + 校验）。
    pub fn send_heart(&self) -> YcykResult<Vec<u8>> {
        let mut begin_array = vec![
            0xEB, 0x90, 0x01, 0x80, 0xC0, 0x00, 0x00, 0x01, 0x00, 0x1D,
        ];
        let accumulator = self.reverse_accumulate(&begin_array); // 校验和
        begin_array.extend_from_slice(&self.int_to_bytes_struct(accumulator as u32, 2)?); // 写校验
        Ok(begin_array)
    }

    /// 组装“重构结果帧”。
    pub fn get_refactor_result(&mut self) -> YcykResult<Vec<u8>> {
        let mut begin_array = vec![
            0xEB, 0x90, 0x01, 0x80, 0xC0, 0x00, 0x00, 0x01, 0x01, 0xC5,
        ];

        self.wrap_cmd_count(); // cmd_count 回绕
        write_cmd_count(&mut begin_array, self.cmd_count)?; // 写 cmd_count
        self.check_apid(&mut begin_array)?; // 写 APID
        self.cmd_count = self.cmd_count.wrapping_add(1);

        let accumulator = self.reverse_accumulate(&begin_array); // 校验
        begin_array.extend_from_slice(&self.int_to_bytes_struct(accumulator as u32, 2)?); // 写校验
        self.binary_print_hex(&begin_array);
        Ok(begin_array)
    }

    /// 组装“发送完成帧”。
    pub fn send_finish(&mut self) -> YcykResult<Vec<u8>> {
        let mut finish_array = vec![0xEB, 0x90, 0x01, 0x80, 0xC0, 0x01];

        self.wrap_cmd_count(); // cmd_count 回绕
        write_cmd_count(&mut finish_array, self.cmd_count)?; // 写 cmd_count
        self.check_apid(&mut finish_array)?; // 写 APID
        self.cmd_count = self.cmd_count.wrapping_add(1);

        let rcrk_finish = 0x01AAu16; // 指令码
        let packet_len = 0x01u16; // payload 长度

        finish_array.extend_from_slice(&self.int_to_bytes_struct(packet_len as u32, 2)?); // 写长度
        finish_array.extend_from_slice(&self.int_to_bytes_struct(rcrk_finish as u32, 2)?); // 写指令

        let accumulator = self.reverse_accumulate(&finish_array); // 校验
        finish_array.extend_from_slice(&self.int_to_bytes_struct(accumulator as u32, 2)?); // 写校验

        Ok(finish_array)
    }

    /// 组装“重启帧”。
    pub fn send_reboot(&mut self) -> YcykResult<Vec<u8>> {
        let mut reboot_array = vec![0xEB, 0x90, 0x01, 0x80, 0xC0, 0x00];

        self.wrap_cmd_count(); // cmd_count 回绕
        write_cmd_count(&mut reboot_array, self.cmd_count)?; // 写 cmd_count
        self.check_apid(&mut reboot_array)?; // 写 APID
        self.cmd_count = self.cmd_count.wrapping_add(1);

        let rcrk_finish = 0x001Au16; // 指令码
        let packet_len = 0x01u16; // payload 长度

        reboot_array.extend_from_slice(&self.int_to_bytes_struct(packet_len as u32, 2)?); // 写长度
        reboot_array.extend_from_slice(&self.int_to_bytes_struct(rcrk_finish as u32, 2)?); // 写指令

        let accumulator = self.reverse_accumulate(&reboot_array); // 校验
        reboot_array.extend_from_slice(&self.int_to_bytes_struct(accumulator as u32, 2)?); // 写校验

        Ok(reboot_array)
    }

    /// 组装“版本检查帧”。
    pub fn send_version_check(&mut self) -> YcykResult<Vec<u8>> {
        let mut version_array = vec![0xEB, 0x90, 0x01, 0x80, 0xC0, 0x00];

        self.wrap_cmd_count(); // cmd_count 回绕
        write_cmd_count(&mut version_array, self.cmd_count)?; // 写 cmd_count
        self.check_apid(&mut version_array)?; // 写 APID
        self.cmd_count = self.cmd_count.wrapping_add(1);

        let ir_code = 0x0101u16; // 指令码
        let packet_len = 0x01u16; // payload 长度

        version_array.extend_from_slice(&self.int_to_bytes_struct(packet_len as u32, 2)?); // 写长度
        version_array.extend_from_slice(&self.int_to_bytes_struct(ir_code as u32, 2)?); // 写指令

        let accumulator = self.reverse_accumulate(&version_array); // 校验
        version_array.extend_from_slice(&self.int_to_bytes_struct(accumulator as u32, 2)?); // 写校验

        Ok(version_array)
    }

    /// 与 Python 逻辑一致：FTP 开始帧复用重启帧。
    pub fn send_ftp_start(&mut self) -> YcykResult<Vec<u8>> {
        self.send_reboot()
    }

    /// 组装固定 payload 的“星务信息帧”。
    pub fn send_stars_info(&self) -> YcykResult<Vec<u8>> {
        let mut stars_array = vec![
            0xEB, 0x90, 0x02, 0x60, 0xC0, 0x01, 0x00, 0x3B, 0x00, 0x01, 0x12, 0x34,
            0x56, 0x78, 0x00, 0x00, 0x00, 0x11, 0x55, 0x00, 0x01, 0x11, 0x11, 0x00,
            0x02, 0x11, 0x11, 0x00, 0x03, 0x11, 0x11, 0x00, 0x04, 0x11, 0x11, 0x00,
            0x05, 0x11, 0x11, 0x00, 0x06, 0x11, 0x11, 0x00, 0x00, 0x07, 0x11, 0x11,
            0x00, 0x08, 0x11, 0x00, 0x09, 0x11, 0x11, 0x00, 0x10, 0x11, 0x11, 0x00,
            0x11, 0x11, 0x11, 0x00, 0x12, 0x11, 0x11,
        ];

        let accumulator = self.reverse_accumulate(&stars_array); // 校验
        stars_array.extend_from_slice(&self.int_to_bytes_struct(accumulator as u32, 2)?); // 写校验
        Ok(stars_array)
    }

    /// cmd_count 超过 14-bit 上限时回绕。
    fn wrap_cmd_count(&mut self) {
        if self.cmd_count > 0x3FFF {
            self.cmd_count = 0;
        }
    }

    /// file_count 超过 14-bit 上限时回绕。
    fn wrap_file_count(&mut self) {
        if self.file_count > 0x3FFF {
            self.file_count = 0;
        }
    }
}

/// 确保帧长度足够，避免索引越界。
fn ensure_len(frame: &[u8], expected: usize) -> YcykResult<()> {
    if frame.len() < expected {
        return Err(YcykError::FrameTooShort {
            expected,
            actual: frame.len(),
        });
    }
    Ok(())
}

/// 把 14-bit cmd_count 写入 header（frame[4], frame[5]）。
/// 知识点：位域写入与掩码。
fn write_cmd_count(frame: &mut [u8], count: u16) -> YcykResult<()> {
    ensure_len(frame, 6)?;
    frame[4] = (frame[4] & !0x3F) | ((count >> 8) as u8 & 0x3F); // 高 6 bit
    frame[5] = count as u8; // 低 8 bit
    Ok(())
}

/// 写入 group_flag + file_count 的组合位域。
/// group_flag 占高 2 bit，file_count 占低 14 bit。
fn write_file_count(frame: &mut [u8], count: u16, group_flag: u8) -> YcykResult<()> {
    ensure_len(frame, 6)?;
    frame[4] &= !0xC0; // 清空高 2 bit
    frame[4] |= (group_flag & 0x03) << 6; // 写入 group_flag
    frame[4] &= !0x3F; // 清空低 6 bit
    frame[4] |= (count >> 8) as u8 & 0x3F; // 写入 count 高 6 bit
    frame[5] = count as u8; // 写入 count 低 8 bit
    Ok(())
}

/// CRC16-CCITT-FALSE 核心更新函数（按位移位计算）。
fn crc16_ccitt_false_update(mut crc: u16, data: &[u8]) -> u16 {
    for &byte in data {
        crc ^= (byte as u16) << 8; // 当前字节并入高位
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021; // 多项式
            } else {
                crc <<= 1; // 仅左移
            }
        }
    }
    crc
}

#[cfg(test)]
mod tests;
