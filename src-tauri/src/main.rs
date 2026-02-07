#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod serial;
mod plugins;
mod automation;
mod storage;
mod ycyk_rust;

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
