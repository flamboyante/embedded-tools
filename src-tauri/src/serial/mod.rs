use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::State;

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

#[derive(Clone, Debug)]
struct PortInfo {
    params: PortParams,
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
}

#[derive(Clone, Debug, Serialize)]
pub struct WriteResponse {
    pub bytes_written: usize,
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

fn open_port_inner(state: &SerialState, request: OpenPortRequest) -> Result<OpenPortResponse, String> {
    let mut ports = state
        .ports
        .lock()
        .map_err(|_| "serial state poisoned".to_string())?;

    if ports.contains_key(&request.port) {
        return Err("port already open".to_string());
    }

    ports.insert(
        request.port.clone(),
        PortInfo {
            params: request.params,
        },
    );

    Ok(OpenPortResponse {
        handle: request.port,
    })
}

#[tauri::command]
pub fn open_port(state: State<'_, SerialState>, request: OpenPortRequest) -> Result<OpenPortResponse, String> {
    open_port_inner(&state, request)
}

fn close_port_inner(state: &SerialState, handle: String) -> Result<(), String> {
    let mut ports = state
        .ports
        .lock()
        .map_err(|_| "serial state poisoned".to_string())?;

    if ports.remove(&handle).is_none() {
        return Err("port not open".to_string());
    }

    Ok(())
}

#[tauri::command]
pub fn close_port(state: State<'_, SerialState>, handle: String) -> Result<(), String> {
    close_port_inner(&state, handle)
}

fn write_data_inner(state: &SerialState, request: WriteRequest) -> Result<WriteResponse, String> {
    let ports = state
        .ports
        .lock()
        .map_err(|_| "serial state poisoned".to_string())?;

    if !ports.contains_key(&request.handle) {
        return Err("port not open".to_string());
    }

    Ok(WriteResponse {
        bytes_written: request.data.len(),
    })
}

#[tauri::command]
pub fn write_data(state: State<'_, SerialState>, request: WriteRequest) -> Result<WriteResponse, String> {
    write_data_inner(&state, request)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> SerialState {
        SerialState::new()
    }

    #[test]
    fn open_close_roundtrip() {
        let state = state();
        let response = open_port_inner(
            &state,
            OpenPortRequest {
                port: "COM1".to_string(),
                params: PortParams::default(),
            },
        )
        .expect("open_port should succeed");

        assert_eq!(response.handle, "COM1");
        close_port_inner(&state, "COM1".to_string()).expect("close_port should succeed");
    }

    #[test]
    fn open_twice_is_error() {
        let state = state();
        open_port_inner(
            &state,
            OpenPortRequest {
                port: "COM2".to_string(),
                params: PortParams::default(),
            },
        )
        .expect("open_port should succeed");

        let err = open_port_inner(
            &state,
            OpenPortRequest {
                port: "COM2".to_string(),
                params: PortParams::default(),
            },
        )
        .expect_err("open_port should fail");

        assert!(err.contains("already open"));
    }

    #[test]
    fn write_requires_open_port() {
        let state = state();
        let err = write_data_inner(
            &state,
            WriteRequest {
                handle: "COM3".to_string(),
                data: "ping".to_string(),
            },
        )
        .expect_err("write_data should fail");

        assert!(err.contains("not open"));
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
}
