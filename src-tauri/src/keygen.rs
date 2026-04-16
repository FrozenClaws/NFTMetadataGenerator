use rsa::{RsaPrivateKey, RsaPublicKey, pkcs8::{EncodePrivateKey, EncodePublicKey}};
use rand::rngs::OsRng;
use std::fs;

#[tauri::command]
pub fn generate_keys(path: String) -> Result<String, String> {
    let mut rng = OsRng;

    let private_key = RsaPrivateKey::new(&mut rng, 2048)
        .map_err(|e| e.to_string())?;

    let public_key = RsaPublicKey::from(&private_key);

    let private_pem = private_key.to_pkcs8_pem(Default::default())
        .map_err(|e| e.to_string())?;

    let public_pem = public_key.to_public_key_pem(Default::default())
        .map_err(|e| e.to_string())?;

    fs::create_dir_all(&path).map_err(|e| e.to_string())?;

    fs::write(format!("{}/private.pem", path), private_pem.as_bytes())
        .map_err(|e| e.to_string())?;

    fs::write(format!("{}/public.pem", path), public_pem.as_bytes())
        .map_err(|e| e.to_string())?;

    Ok("Keys generated successfully".into())
}