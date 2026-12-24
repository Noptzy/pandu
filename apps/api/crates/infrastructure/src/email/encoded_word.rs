use base64::Engine;
use base64::engine::general_purpose::STANDARD;

const MAX_CHUNK_BYTES: usize = 45;
const FOLD: &str = "\r\n ";

fn is_plain(value: &str) -> bool {
    value.bytes().all(|byte| (32..=126).contains(&byte))
}

fn word(chunk: &str) -> String {
    format!("=?UTF-8?B?{}?=", STANDARD.encode(chunk.as_bytes()))
}

#[must_use]
pub fn encode_header(value: &str) -> String {
    if is_plain(value) {
        return value.to_owned();
    }
    let mut words = Vec::new();
    let mut chunk = String::new();
    for character in value.chars() {
        if chunk.len() + character.len_utf8() > MAX_CHUNK_BYTES {
            words.push(word(&chunk));
            chunk.clear();
        }
        chunk.push(character);
    }
    if !chunk.is_empty() {
        words.push(word(&chunk));
    }
    words.join(FOLD)
}
