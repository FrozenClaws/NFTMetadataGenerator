use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Product {
    pub serial: String,
    pub batch: String,
    pub mfg_date: String,
    pub expiry: String,
    pub manufacturer: String,
    pub is_authentic: bool,
    pub gs1: String,
}

#[derive(Serialize, Deserialize)]
pub struct BatchInput {
    pub batch_id: String,
    pub product_quantity: u32,
    pub cartons_per_case: u32,
    pub cases_per_pallet: u32,
    pub storage_path: String,
    pub private_key_path: String,
    pub gtin: String,
    pub manufacturer_name: String,
    pub mfg_date: String,
    pub expiry_date: String,
}

