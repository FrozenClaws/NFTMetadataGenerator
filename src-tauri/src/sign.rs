use rsa::{
    RsaPrivateKey,
    pkcs8::DecodePrivateKey,
    pkcs1v15::SigningKey,
};
use sha2::Sha256;
use signature::{Signer, SignatureEncoding}; // ✅ IMPORTANT
use base64::{engine::general_purpose, Engine as _};
use std::fs;

pub fn sign_data(private_key_path: &str, data: &str) -> String {
    let key_pem = fs::read_to_string(private_key_path).unwrap();

    let private_key = RsaPrivateKey::from_pkcs8_pem(&key_pem).unwrap();

    let signing_key = SigningKey::<Sha256>::new(private_key);

    let signature = signing_key.sign(data.as_bytes());
    
    general_purpose::STANDARD.encode(signature.to_vec())
}