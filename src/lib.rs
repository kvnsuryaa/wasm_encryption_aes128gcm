mod utils;

use wasm_bindgen::prelude::*;

// Make sure to change this key to a random string of 16 characters
const KEY: &[u8] = b"bjiV2x4M3JpSaT19";

#[wasm_bindgen]
pub fn greet(text: &str) -> String {
    format!("Greetings, {}", text)
}

#[wasm_bindgen]
pub fn encrypt(text: &str) -> Result<String, JsValue> {
    let plaintext = text.as_bytes();
    let mut nonce = [0; 12];
    utils::get_random_bytes(&mut nonce);
    
    let result = utils::encrypt_data(KEY, &nonce, plaintext).map_err(|e| JsValue::from_str(&format!("Error: {:?}", e)));
    return result
}

#[wasm_bindgen]
pub fn decrypt(ciphertext: &str) -> Result<String, JsValue> {
    // The nonce is embedded in the ciphertext, so we pass a dummy value
    let nonce = [0; 12];

    let plaintext = utils::decrypt_data(KEY, &nonce, ciphertext)
        .map_err(|e| JsValue::from_str(&format!("Error: {:?}", e)))?;
    String::from_utf8(plaintext)
        .map_err(|e| JsValue::from_str(&format!("UTF-8 Error: {:?}", e)))
}