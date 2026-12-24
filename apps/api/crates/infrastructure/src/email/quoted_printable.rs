const MAX_LINE: usize = 76;
const SOFT_BREAK: &str = "=\r\n";
const HARD_BREAK: &str = "\r\n";

fn is_literal(byte: u8) -> bool {
    (33..=126).contains(&byte) && byte != b'='
}

fn token(byte: u8, last_in_line: bool) -> String {
    let blank = byte == b' ' || byte == b'\t';
    if is_literal(byte) || (blank && !last_in_line) {
        char::from(byte).to_string()
    } else {
        format!("={byte:02X}")
    }
}

fn encode_line(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut encoded = String::with_capacity(bytes.len());
    let mut width = 0;
    for (position, byte) in bytes.iter().enumerate() {
        let piece = token(*byte, position + 1 == bytes.len());
        if width + piece.len() > MAX_LINE - 1 {
            encoded.push_str(SOFT_BREAK);
            width = 0;
        }
        width += piece.len();
        encoded.push_str(&piece);
    }
    encoded
}

#[must_use]
pub fn encode(text: &str) -> String {
    text.lines()
        .map(encode_line)
        .collect::<Vec<_>>()
        .join(HARD_BREAK)
}
