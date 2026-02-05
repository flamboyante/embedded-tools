# 串口模块说明

## 命令
- `list_ports`：列出端口（name/description/vid/pid）
- `open_port`：打开端口并启动读线程
- `close_port`：关闭端口并回收读线程
- `write_data`：写入数据（ASCII/HEX）
- `set_port_params`：动态更新串口参数

## 参数映射
| UI | 后端 |
|---|---|
| 波特率 | `baud_rate` |
| 数据位 | `data_bits` |
| 停止位 | `stop_bits` |
| 校验位 | `parity` |
| 流控 | `flow_control` |
| 超时 | `read_timeout_ms` |

## 事件
- `serial-data`：接收数据事件
  - `port`：端口名
  - `timestamp_ms`：毫秒时间戳
  - `data_hex`：HEX 字符串
  - `data_ascii`：ASCII 文本
