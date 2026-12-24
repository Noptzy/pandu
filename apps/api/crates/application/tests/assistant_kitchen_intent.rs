use pandu_application::assistant::kitchen_intent::{KitchenIntent, kitchen_intent};

#[test]
fn production_requests_are_recognised() {
    let cases = [
        ("Hapus penjualan ganda", KitchenIntent::Duplicates),
        ("Ada data dobel tidak?", KitchenIntent::Duplicates),
        ("Susun rencana produksi", KitchenIntent::Plan),
        ("Besok masak apa?", KitchenIntent::Plan),
        ("Apa yang HARUS DIBUAT?", KitchenIntent::Plan),
        ("Kenapa Dimsum tidak dibuat?", KitchenIntent::Reason),
        ("Cek stok", KitchenIntent::Stock),
        ("Bagaimana penjualan bulan ini", KitchenIntent::Sales),
        ("menu apa yang laku", KitchenIntent::Sales),
    ];

    for (message, wanted) in cases {
        assert_eq!(kitchen_intent(message), Some(wanted), "{message}");
    }
}

#[test]
fn location_questions_stay_location_questions() {
    for message in [
        "",
        "Bandingkan Coblong dan Andir",
        "Cari yang pesaingnya sedikit",
        "Tempat buat warung makan yang ramai",
        "Besok aku mau survei",
        "Pelaku usaha kopi",
    ] {
        assert_eq!(kitchen_intent(message), None, "{message}");
    }
}
