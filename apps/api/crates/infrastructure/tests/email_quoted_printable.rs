use pandu_infrastructure::email::quoted_printable::encode;

fn decode(encoded: &str) -> String {
    let joined = encoded.replace("=\r\n", "");
    let mut bytes = Vec::new();
    let raw = joined.as_bytes();
    let mut index = 0;
    while index < raw.len() {
        if raw[index] == b'=' {
            let hex = std::str::from_utf8(&raw[index + 1..index + 3]).unwrap();
            bytes.push(u8::from_str_radix(hex, 16).unwrap());
            index += 3;
        } else {
            bytes.push(raw[index]);
            index += 1;
        }
    }
    String::from_utf8(bytes).unwrap()
}

#[test]
fn plain_ascii_passes_through_with_spaces_inside_lines() {
    assert_eq!(encode("Halo Rani, apa kabar?"), "Halo Rani, apa kabar?");
}

#[test]
fn the_equals_sign_and_non_ascii_bytes_are_hex_escaped() {
    assert_eq!(encode("a=b"), "a=3Db");
    assert_eq!(encode("é"), "=C3=A9");
    assert_eq!(encode("☕"), "=E2=98=95");
    assert_eq!(encode("🍜"), "=F0=9F=8D=9C");
}

#[test]
fn a_space_or_tab_at_the_end_of_a_line_is_escaped() {
    assert_eq!(encode("akhir spasi "), "akhir spasi=20");
    assert_eq!(encode("akhir tab\t"), "akhir tab=09");
    assert_eq!(encode("   "), "  =20");
    assert_eq!(encode("a \r\nb"), "a=20\r\nb");
}

#[test]
fn lines_are_joined_with_crlf_whatever_the_input_used() {
    assert_eq!(encode("satu\ndua\r\ntiga"), "satu\r\ndua\r\ntiga");
}

#[test]
fn a_leading_dot_is_kept_for_the_data_step_to_stuff() {
    assert_eq!(encode(".titik"), ".titik");
}

#[test]
fn control_bytes_are_escaped() {
    assert_eq!(encode("a\u{7f}b\u{1}"), "a=7Fb=01");
}

#[test]
fn empty_input_stays_empty() {
    assert_eq!(encode(""), "");
}

#[test]
fn no_encoded_line_is_longer_than_seventy_six_characters() {
    let long = format!("{}{}", "kopi senja ".repeat(40), "é".repeat(100));

    let encoded = encode(&long);

    for line in encoded.split("\r\n") {
        assert!(line.len() <= 76, "{} chars: {line}", line.len());
    }
    assert!(encoded.contains("=\r\n"));
}

#[test]
fn what_goes_in_comes_out_after_decoding_even_for_awkward_text() {
    for text in [
        "Halo",
        "Kata sandi ☕ Ñandú 🍜 diubah = ya",
        &"x".repeat(500),
        &"=".repeat(100),
        &"🍜".repeat(60),
        "baris satu\r\nbaris dua dengan spasi \r\n.titik\r\n\r\nakhir",
    ] {
        assert_eq!(
            decode(&encode(text)),
            text.replace("\r\n", "\n").replace('\n', "\r\n")
        );
    }
}
