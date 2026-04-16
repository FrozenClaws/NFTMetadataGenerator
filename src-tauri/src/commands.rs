use std::fs;
use std::path::Path;
use std::collections::HashMap;

use crate::models::{Product, BatchInput};
use crate::sign::sign_data;
use crate::qrcode::generate_qr;

// -------------------------
fn create_dir(path: &str) {
    if !Path::new(path).exists() {
        fs::create_dir_all(path).unwrap();
    }
}

// Simplified SSCC generator
fn generate_sscc(company_prefix: &str, serial: u64) -> String {
    format!("{}{:010}", company_prefix, serial)
}

// -------------------------
#[tauri::command]
pub fn generate_batch(input: BatchInput) -> Result<String, String> {

    if input.cartons_per_case == 0 || input.cases_per_pallet == 0 {
        return Err("Packaging values must be greater than 0".into());
    }

    if !input.batch_id.chars().all(char::is_numeric) {
        return Err("Batch ID must be numeric".into());
    }

    let base_path = format!("{}/{}", input.storage_path, input.batch_id);
    create_dir(&base_path);

    let qr_base_path = format!("{}/{}_QR", input.storage_path, input.batch_id);
    create_dir(&qr_base_path);

    let mut remaining = input.product_quantity;
    let mut serial_counter: u64 = 1;
    let mut sscc_counter: u64 = 1;

    // -------------------------
    // 🆕 HIERARCHY TRACKING
    // -------------------------
    let mut pallet_ids: Vec<String> = vec![];
    let mut pallet_to_cases: HashMap<String, Vec<String>> = HashMap::new();
    let mut case_to_cartons: HashMap<String, Vec<String>> = HashMap::new();

    // -------------------------
    while remaining > 0 {

        let pallet_sscc = generate_sscc(&input.gtin, sscc_counter);
        sscc_counter += 1;

        pallet_ids.push(pallet_sscc.clone());
        pallet_to_cases.insert(pallet_sscc.clone(), vec![]);

        let pallet_path = format!("{}/{}", base_path, pallet_sscc);
        let qr_pallet_path = format!("{}/{}", qr_base_path, pallet_sscc);

        create_dir(&pallet_path);
        create_dir(&qr_pallet_path);

        let pallet_json_path = format!("{}/{}.json", pallet_path, pallet_sscc);
        let mut pallet_cases: Vec<String> = vec![];

        for _ in 0..input.cases_per_pallet {

            if remaining == 0 { break; }

            let case_sscc = generate_sscc(&input.gtin, sscc_counter);
            sscc_counter += 1;

            pallet_cases.push(case_sscc.clone());

            // 🆕 map pallet → cases
            pallet_to_cases
                .get_mut(&pallet_sscc)
                .unwrap()
                .push(case_sscc.clone());

            case_to_cartons.insert(case_sscc.clone(), vec![]);

            let case_path = format!("{}/{}", pallet_path, case_sscc);
            let qr_case_path = format!("{}/{}", qr_pallet_path, case_sscc);

            create_dir(&case_path);
            create_dir(&qr_case_path);

            let case_json_path = format!("{}/{}.json", case_path, case_sscc);
            let mut case_cartons: Vec<String> = vec![];

            for _ in 0..input.cartons_per_case {

                if remaining == 0 { break; }

                let serial = format!("{}{:06}", input.batch_id, serial_counter);
                case_cartons.push(serial.clone());

                // 🆕 map case → cartons
                case_to_cartons
                    .get_mut(&case_sscc)
                    .unwrap()
                    .push(serial.clone());

                let carton_path = format!("{}/{}", case_path, serial);
                let qr_carton_path = format!("{}/{}", qr_case_path, serial);

                create_dir(&carton_path);
                create_dir(&qr_carton_path);

                let sgtin = format!("(01){}(21){}", input.gtin, serial);

                let carton_json_path = format!("{}/{}.json", carton_path, serial);

                let product = Product {
                    serial: serial.clone(),
                    batch: input.batch_id.clone(),
                    mfg_date: input.mfg_date.clone(),
                    expiry: input.expiry_date.clone(),
                    manufacturer: input.manufacturer_name.clone(),
                    is_authentic: true,
                    gs1: sgtin.clone(),
                };

                fs::write(
                    &carton_json_path,
                    serde_json::to_string_pretty(&product).unwrap()
                ).unwrap();

                let payload = format!("{}:{}", "cid", serial);
                let signature = sign_data(&input.private_key_path, &payload);

                let qr_json = serde_json::json!({
                    "cid": serial,
                    "sig": signature
                });

                let qr_path = format!("{}/{}.png", qr_carton_path, serial);
                generate_qr(&qr_json.to_string(), &qr_path);

                serial_counter += 1;
                remaining -= 1;
            }

            let case_json = serde_json::json!({
                "sscc": case_sscc,
                "parent_pallet": pallet_sscc,
                "cartons": case_cartons
            });

            fs::write(
                &case_json_path,
                serde_json::to_string_pretty(&case_json).unwrap()
            ).unwrap();
        }

        let pallet_json = serde_json::json!({
            "sscc": pallet_sscc,
            "batch": input.batch_id,
            "cases": pallet_cases
        });

        fs::write(
            &pallet_json_path,
            serde_json::to_string_pretty(&pallet_json).unwrap()
        ).unwrap();
    }

    // -------------------------
    // 🆕 WRITE MASTER BATCH JSON
    // -------------------------
    let batch_json = serde_json::json!({
        "batch_id": input.batch_id,
        "pallet_ids": pallet_ids,
        "pallet_to_cases": pallet_to_cases,
        "case_to_cartons": case_to_cartons
    });

    let batch_json_path = format!("{}/batch.json", base_path);

    fs::write(
        &batch_json_path,
        serde_json::to_string_pretty(&batch_json).unwrap()
    ).unwrap();

    Ok("Full GS1 serialization with hierarchy JSON completed".into())
}
// -------------------------
// REVERT FUNCTION
// -------------------------
#[tauri::command]
pub fn revert_batch(batch_id: String) -> Result<String, String> {
    let path = format!("./data/{}", batch_id);

    if Path::new(&path).exists() {
        fs::remove_dir_all(&path).unwrap();
        return Ok("Batch reverted".into());
    }

    Err("Batch not found".into())
}