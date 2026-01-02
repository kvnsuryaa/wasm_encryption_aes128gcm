use aes_gcm::{
    aead::{Aead, KeyInit, Nonce},
    Aes128Gcm,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use getrandom;

pub fn get_random_bytes(bytes: &mut [u8]) {
	getrandom::getrandom(bytes).unwrap();
}

pub fn encrypt_data(key: &[u8], nonce: &[u8], plaintext: &[u8]) -> Result<String, String> {
	let cipher = Aes128Gcm::new(key.into());
	let nonce_obj = Nonce::<Aes128Gcm>::from_slice(nonce);

	let ciphertext = cipher.encrypt(nonce_obj, plaintext).map_err(|e| e.to_string())?;
	
	// Prepend nonce to ciphertext before encoding
	let mut result = Vec::with_capacity(nonce.len() + ciphertext.len());
	result.extend_from_slice(nonce);
	result.extend_from_slice(&ciphertext);
	
	Ok(STANDARD.encode(result))
}

pub fn decrypt_data(key: &[u8], _nonce: &[u8], ciphertext: &str) -> Result<Vec<u8>, String> {
	let cipher = Aes128Gcm::new(key.into());
	
	// Decode the base64 string
	let decoded = STANDARD.decode(ciphertext).map_err(|e| e.to_string())?;
	
	// Extract nonce (first 12 bytes) and ciphertext (remaining bytes)
	if decoded.len() < 12 {
			return Err("Invalid ciphertext: too short".to_string());
	}
	
	let (nonce_bytes, ciphertext_bytes) = decoded.split_at(12);
	let nonce = Nonce::<Aes128Gcm>::from_slice(nonce_bytes);
	
	let plaintext = cipher.decrypt(nonce, ciphertext_bytes).map_err(|e| e.to_string())?;
	Ok(plaintext)
}