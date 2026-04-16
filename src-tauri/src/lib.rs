mod models;
mod keygen;
mod sign;
mod qrcode;
mod commands;

use keygen::*;
use commands::*;

#[tauri::command]
fn ping() -> String {
    "alive".into()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            ping,
            generate_keys,
            generate_batch,
            revert_batch
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri app");
}