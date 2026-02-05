# 架构说明

## 模块划分
- 前端：`src/legacy`、`src/tailwind`（HTML/CSS/JS）
- 后端：`src-tauri`（Rust + Tauri v2）

## 数据流
1) 前端通过 `invoke` 调用后端命令（列端口、打开、写入、配置）。
2) 后端读线程通过 `serial-data` 事件推送数据。
3) 前端订阅事件并写入接收区。

## 关键命令
- `list_ports`：列出系统端口
- `open_port`：打开端口并启动读线程
- `close_port`：关闭端口并停止读线程
- `write_data`：写入数据（支持 HEX/ASCII）
- `set_port_params`：运行时更新端口参数
- `crc_calc`：CRC16-IBM 计算
- `export_log`：日志落盘

## 事件
- `serial-data`：串口接收事件（HEX/ASCII + 时间戳）
