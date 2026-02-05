use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, State};

#[derive(Clone, Debug, Serialize)]
pub struct PortSummary {
    pub name: String,
    pub description: Option<String>,
    pub vid: Option<u16>,
    pub pid: Option<u16>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PortParams {
    pub baud_rate: u32,
    pub data_bits: u8,
    pub stop_bits: f32,
    pub parity: String,
    pub flow_control: String,
    pub read_timeout_ms: u64,
}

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

struct PortInfo {
    params: PortParams,
    port: Arc<Mutex<Box<dyn serialport::SerialPort>>>,
    stop_flag: Arc<AtomicBool>,
    reader: Option<thread::JoinHandle<()>>,
}

#[derive(Default)]
pub struct SerialState {
    ports: Mutex<HashMap<String, PortInfo>>,
}

impl SerialState {
    pub fn new() -> Self {
        Self {
            ports: Mutex::new(HashMap::new()),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct OpenPortRequest {
    pub port: String,
    #[serde(default)]
    pub params: PortParams,
}

#[derive(Clone, Debug, Serialize)]
pub struct OpenPortResponse {
    pub handle: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct WriteRequest {
    pub handle: String,
    pub data: String,
    #[serde(default)]
    pub encoding: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SetParamsRequest {
    pub handle: String,
    pub params: PortParams,
}

#[derive(Clone, Debug, Serialize)]
pub struct WriteResponse {
    pub bytes_written: usize,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CrcRequest {
    pub data: String,
    #[serde(default)]
    pub encoding: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CrcResponse {
    pub value_hex: String,
}

#[tauri::command]
pub fn list_ports() -> Result<Vec<PortSummary>, String> {
    serialport::available_ports()
        .map(|ports| ports.iter().map(summarize_port).collect())
        .map_err(|error| error.to_string())
}

fn summarize_port(info: &serialport::SerialPortInfo) -> PortSummary {
    match &info.port_type {
        serialport::SerialPortType::UsbPort(usb) => PortSummary {
            name: info.port_name.clone(),
            description: usb
                .product
                .clone()
                .or_else(|| usb.manufacturer.clone())
                .or_else(|| usb.serial_number.clone()),
            vid: Some(usb.vid),
            pid: Some(usb.pid),
        },
        serialport::SerialPortType::BluetoothPort => PortSummary {
            name: info.port_name.clone(),
            description: Some("Bluetooth".to_string()),
            vid: None,
            pid: None,
        },
        serialport::SerialPortType::PciPort => PortSummary {
            name: info.port_name.clone(),
            description: Some("PCI".to_string()),
            vid: None,
            pid: None,
        },
        serialport::SerialPortType::Unknown => PortSummary {
            name: info.port_name.clone(),
            description: None,
            vid: None,
            pid: None,
        },
    }
}

#[tauri::command]
pub fn open_port(
    state: State<'_, SerialState>,
    request: OpenPortRequest,
    app: AppHandle,
) -> Result<OpenPortResponse, String> {
    open_port_inner(&state, request, app)
}

fn close_port_inner(state: &SerialState, handle: String) -> Result<(), String> {
    let info = {
        let mut ports = state
            .ports
            .lock()
            .map_err(|_| "serial state poisoned".to_string())?;

        ports.remove(&handle)
    };

    let mut info = info.ok_or_else(|| "port not open".to_string())?;
    info.stop_flag.store(true, Ordering::SeqCst);
    if let Some(reader) = info.reader.take() {
        let _ = reader.join();
    }

    Ok(())
}

#[tauri::command]
pub fn close_port(state: State<'_, SerialState>, handle: String) -> Result<(), String> {
    close_port_inner(&state, handle)
}

fn write_data_inner(state: &SerialState, request: WriteRequest) -> Result<WriteResponse, String> {
    let mut ports = state
        .ports
        .lock()
        .map_err(|_| "serial state poisoned".to_string())?;

    let port_info = ports
        .get_mut(&request.handle)
        .ok_or_else(|| "port not open".to_string())?;

    let bytes = match request.encoding.as_deref() {
        Some("hex") => decode_hex(&request.data)?,
        _ => request.data.as_bytes().to_vec(),
    };

    port_info
        .port
        .lock()
        .map_err(|_| "serial port poisoned".to_string())?
        .write_all(&bytes)
        .map_err(|error| error.to_string())?;

    Ok(WriteResponse {
        bytes_written: bytes.len(),
    })
}

fn map_data_bits(data_bits: u8) -> Result<serialport::DataBits, String> {
    match data_bits {
        5 => Ok(serialport::DataBits::Five),
        6 => Ok(serialport::DataBits::Six),
        7 => Ok(serialport::DataBits::Seven),
        8 => Ok(serialport::DataBits::Eight),
        _ => Err(format!("unsupported data bits: {}", data_bits)),
    }
}

fn map_stop_bits(stop_bits: f32) -> Result<serialport::StopBits, String> {
    if (stop_bits - 1.0).abs() < f32::EPSILON {
        Ok(serialport::StopBits::One)
    } else if (stop_bits - 2.0).abs() < f32::EPSILON {
        Ok(serialport::StopBits::Two)
    } else {
        Err(format!("unsupported stop bits: {}", stop_bits))
    }
}

fn map_parity(parity: &str) -> Result<serialport::Parity, String> {
    match parity.to_ascii_lowercase().as_str() {
        "none" => Ok(serialport::Parity::None),
        "odd" => Ok(serialport::Parity::Odd),
        "even" => Ok(serialport::Parity::Even),
        _ => Err(format!("unsupported parity: {}", parity)),
    }
}

fn map_flow_control(flow_control: &str) -> Result<serialport::FlowControl, String> {
    match flow_control.to_ascii_lowercase().as_str() {
        "none" => Ok(serialport::FlowControl::None),
        "rts/cts" | "rtscts" => Ok(serialport::FlowControl::Hardware),
        "xon/xoff" | "xonxoff" => Ok(serialport::FlowControl::Software),
        _ => Err(format!("unsupported flow control: {}", flow_control)),
    }
}

fn open_port_inner(
    state: &SerialState,
    request: OpenPortRequest,
    app: AppHandle,
) -> Result<OpenPortResponse, String> {
    let mut ports = state
        .ports
        .lock()
        .map_err(|_| "serial state poisoned".to_string())?;

    if ports.contains_key(&request.port) {
        return Err("port already open".to_string());
    }

    let params = request.params;
    let port = serialport::new(&request.port, params.baud_rate)
        .data_bits(map_data_bits(params.data_bits)?)
        .stop_bits(map_stop_bits(params.stop_bits)?)
        .parity(map_parity(&params.parity)?)
        .flow_control(map_flow_control(&params.flow_control)?)
        .timeout(Duration::from_millis(params.read_timeout_ms))
        .open()
        .map_err(|error| error.to_string())?;

    let port = Arc::new(Mutex::new(port));
    let stop_flag = Arc::new(AtomicBool::new(false));
    let reader = start_reader(request.port.clone(), port.clone(), stop_flag.clone(), app);

    ports.insert(
        request.port.clone(),
        PortInfo {
            params,
            port,
            stop_flag,
            reader: Some(reader),
        },
    );

    Ok(OpenPortResponse {
        handle: request.port,
    })
}

fn start_reader(
    port_name: String,
    port: Arc<Mutex<Box<dyn serialport::SerialPort>>>,
    stop_flag: Arc<AtomicBool>,
    app: AppHandle,
) -> thread::JoinHandle<()> {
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
                let payload = SerialDataEvent {
                    port: port_name.clone(),
                    timestamp_ms: current_timestamp_ms(),
                    data_hex: bytes_to_hex(&buffer[..bytes_read]),
                    data_ascii: String::from_utf8_lossy(&buffer[..bytes_read]).to_string(),
                };
                let _ = app.emit("serial-data", payload);
            }
        }
    })
}

fn current_timestamp_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0)
}

fn bytes_to_hex(data: &[u8]) -> String {
    const LUT: &[u8; 16] = b"0123456789ABCDEF";
    let mut output = String::with_capacity(data.len() * 3);
    for (index, byte) in data.iter().enumerate() {
        if index > 0 {
            output.push(' ');
        }
        output.push(LUT[(byte >> 4) as usize] as char);
        output.push(LUT[(byte & 0x0F) as usize] as char);
    }
    output
}

fn decode_hex(data: &str) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::with_capacity(data.len() / 2);
    let mut high: Option<u32> = None;

    for ch in data.chars() {
        if ch.is_whitespace() {
            continue;
        }
        let value = ch
            .to_digit(16)
            .ok_or_else(|| format!("invalid hex character: {}", ch))?;
        if let Some(high_val) = high {
            bytes.push(((high_val << 4) | value) as u8);
            high = None;
        } else {
            high = Some(value);
        }
    }

    if high.is_some() {
        return Err("hex string has odd length".to_string());
    }

    Ok(bytes)
}

fn crc16_ibm(data: &[u8]) -> u16 {
    let mut crc: u16 = 0x0000;
    for &byte in data {
        crc ^= byte as u16;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xA001;
            } else {
                crc >>= 1;
            }
        }
    }
    crc
}

fn apply_port_params(
    port: &mut dyn serialport::SerialPort,
    params: &PortParams,
) -> Result<(), String> {
    port.set_baud_rate(params.baud_rate)
        .map_err(|error| error.to_string())?;
    port.set_data_bits(map_data_bits(params.data_bits)?)
        .map_err(|error| error.to_string())?;
    port.set_stop_bits(map_stop_bits(params.stop_bits)?)
        .map_err(|error| error.to_string())?;
    port.set_parity(map_parity(&params.parity)?)
        .map_err(|error| error.to_string())?;
    port.set_flow_control(map_flow_control(&params.flow_control)?)
        .map_err(|error| error.to_string())?;
    port.set_timeout(Duration::from_millis(params.read_timeout_ms))
        .map_err(|error| error.to_string())?;
    Ok(())
}

fn set_port_params_inner(state: &SerialState, request: SetParamsRequest) -> Result<(), String> {
    let mut ports = state
        .ports
        .lock()
        .map_err(|_| "serial state poisoned".to_string())?;

    let port_info = ports
        .get_mut(&request.handle)
        .ok_or_else(|| "port not open".to_string())?;

    let mut port_guard = port_info
        .port
        .lock()
        .map_err(|_| "serial port poisoned".to_string())?;
    apply_port_params(port_guard.as_mut(), &request.params)?;
    port_info.params = request.params;

    Ok(())
}

#[derive(Clone, Debug, Serialize)]
struct SerialDataEvent {
    port: String,
    timestamp_ms: u128,
    data_hex: String,
    data_ascii: String,
}

#[tauri::command]
pub fn write_data(state: State<'_, SerialState>, request: WriteRequest) -> Result<WriteResponse, String> {
    write_data_inner(&state, request)
}

#[tauri::command]
pub fn set_port_params(state: State<'_, SerialState>, request: SetParamsRequest) -> Result<(), String> {
    set_port_params_inner(&state, request)
}

#[tauri::command]
pub fn crc_calc(request: CrcRequest) -> Result<CrcResponse, String> {
    let bytes = match request.encoding.as_deref() {
        Some("hex") => decode_hex(&request.data)?,
        _ => request.data.as_bytes().to_vec(),
    };

    let crc = crc16_ibm(&bytes);
    Ok(CrcResponse {
        value_hex: format!("{:04X}", crc),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> SerialState {
        SerialState::new()
    }

    #[test]
    fn write_requires_open_port() {
        let state = state();
        let err = write_data_inner(
            &state,
            WriteRequest {
                handle: "COM3".to_string(),
                data: "ping".to_string(),
                encoding: None,
            },
        )
        .expect_err("write_data should fail");

        assert!(err.contains("not open"));
    }

    #[test]
    fn set_params_requires_open_port() {
        let state = state();
        let err = set_port_params_inner(
            &state,
            SetParamsRequest {
                handle: "COM4".to_string(),
                params: PortParams::default(),
            },
        )
        .expect_err("set_port_params should fail");

        assert!(err.contains("not open"));
    }

    #[test]
    fn map_params_defaults() {
        assert_eq!(map_data_bits(8).unwrap(), serialport::DataBits::Eight);
        assert_eq!(map_stop_bits(1.0).unwrap(), serialport::StopBits::One);
        assert_eq!(map_parity("None").unwrap(), serialport::Parity::None);
        assert_eq!(
            map_flow_control("None").unwrap(),
            serialport::FlowControl::None
        );
    }

    #[test]
    fn map_params_variants() {
        assert_eq!(map_data_bits(7).unwrap(), serialport::DataBits::Seven);
        assert_eq!(map_stop_bits(2.0).unwrap(), serialport::StopBits::Two);
        assert_eq!(map_parity("Odd").unwrap(), serialport::Parity::Odd);
        assert_eq!(map_parity("Even").unwrap(), serialport::Parity::Even);
        assert_eq!(
            map_flow_control("RTS/CTS").unwrap(),
            serialport::FlowControl::Hardware
        );
        assert_eq!(
            map_flow_control("XON/XOFF").unwrap(),
            serialport::FlowControl::Software
        );
    }

    #[test]
    fn map_params_invalid() {
        assert!(map_data_bits(9).is_err());
        assert!(map_stop_bits(1.5).is_err());
        assert!(map_stop_bits(3.0).is_err());
        assert!(map_parity("Mark").is_err());
        assert!(map_flow_control("Unknown").is_err());
    }

    #[test]
    fn summarize_usb_port() {
        let info = serialport::SerialPortInfo {
            port_name: "COM9".to_string(),
            port_type: serialport::SerialPortType::UsbPort(serialport::UsbPortInfo {
                vid: 0x1234,
                pid: 0x5678,
                serial_number: Some("ABC".to_string()),
                manufacturer: Some("ACME".to_string()),
                product: Some("Widget".to_string()),
            }),
        };

        let summary = summarize_port(&info);
        assert_eq!(summary.name, "COM9");
        assert_eq!(summary.description.as_deref(), Some("Widget"));
        assert_eq!(summary.vid, Some(0x1234));
        assert_eq!(summary.pid, Some(0x5678));
    }

    #[test]
    fn summarize_unknown_port() {
        let info = serialport::SerialPortInfo {
            port_name: "COM10".to_string(),
            port_type: serialport::SerialPortType::Unknown,
        };

        let summary = summarize_port(&info);
        assert_eq!(summary.name, "COM10");
        assert!(summary.description.is_none());
        assert!(summary.vid.is_none());
        assert!(summary.pid.is_none());
    }

    #[test]
    fn bytes_to_hex_formats() {
        let data = [0x01, 0xAB, 0x00];
        assert_eq!(bytes_to_hex(&data), "01 AB 00");
    }

    #[test]
    fn decode_hex_parses() {
        let data = decode_hex("01 ab 0F").expect("hex should parse");
        assert_eq!(data, vec![0x01, 0xAB, 0x0F]);
    }

    #[test]
    fn decode_hex_rejects_invalid() {
        assert!(decode_hex("0G").is_err());
        assert!(decode_hex("ABC").is_err());
    }

    #[test]
    fn crc16_matches_known_vector() {
        assert_eq!(crc16_ibm(b"123456789"), 0xBB3D);
    }

    #[test]
    fn crc_calc_handles_hex() {
        let response = crc_calc(CrcRequest {
            data: "313233343536373839".to_string(),
            encoding: Some("hex".to_string()),
        })
        .expect("crc_calc should succeed");

        assert_eq!(response.value_hex, "BB3D");
    }
}
