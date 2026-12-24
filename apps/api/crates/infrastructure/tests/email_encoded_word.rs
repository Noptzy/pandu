use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use pandu_infrastructure::email::encoded_word::encode_header;

fn decode(header: &str) -> String {
    header
        .split("\r\n ")
        .map(|word| {
            let inner = word
                .strip_prefix("=?UTF-8?B?")
                .and_then(|rest| rest.strip_suffix("?="))
                .unwrap();
            String::from_utf8(STANDARD.decode(inner).unwrap()).unwrap()
        })
        .collect()
}

#[test]
fn printable_ascii_is_left_exactly_as_it_is() {
    for value in [
        "Atur ulang kata sandi PANDU",
        "Kata sandi PANDU-mu sudah diubah",
        "",
    ] {
        assert_eq!(encode_header(value), value);
    }
}

#[test]
fn an_indonesian_subject_with_special_characters_becomes_one_encoded_word() {
    let encoded = encode_header("Kata sandi ☕ Ñandú");

    assert!(encoded.starts_with("=?UTF-8?B?") && encoded.ends_with("?="));
    assert!(!encoded.contains("\r\n"));
    assert_eq!(decode(&encoded), "Kata sandi ☕ Ñandú");
}

#[test]
fn every_word_fits_the_seventy_five_character_limit_and_lines_are_folded() {
    let subject = "Pemberitahuan penting soal kata sandi akunmu, Ñandú ☕ 🍜 ".repeat(6);

    let encoded = encode_header(&subject);

    assert!(encoded.contains("\r\n "));
    for word in encoded.split("\r\n ") {
        assert!(word.len() <= 75, "{} chars", word.len());
    }
    assert_eq!(decode(&encoded), subject);
}

#[test]
fn a_multibyte_character_is_never_split_between_words() {
    let subject = "🍜".repeat(40);

    let encoded = encode_header(&subject);

    assert_eq!(decode(&encoded), subject);
}

#[test]
fn control_characters_force_encoding_so_they_can_never_break_a_header() {
    let encoded = encode_header("baris\r\nBcc: jahat@x.id");

    assert!(encoded.starts_with("=?UTF-8?B?"));
    assert_eq!(decode(&encoded), "baris\r\nBcc: jahat@x.id");
}
