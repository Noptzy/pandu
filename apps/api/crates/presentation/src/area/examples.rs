use serde_json::{Value, json};

use super::example_rows::{
    BANDUNG_KULON, BOJONGLOA_KALER, CIDADAP, COBLONG, KIARACONDONG, LENGKONG, row,
};

fn factor(key: &str, code: &str, label: &str, value: u8, weight: u8, contribution: f64) -> Value {
    json!({
        "key": key, "code": code, "label": label,
        "value": value, "weight": weight, "contribution": contribution
    })
}

fn with_detail(summary: Value, detail: &Value) -> Value {
    let mut merged = summary;
    if let (Some(target), Some(extra)) = (merged.as_object_mut(), detail.as_object()) {
        target.extend(extra.clone());
    }
    merged
}

fn kiaracondong() -> Value {
    with_detail(
        row(KIARACONDONG),
        &json!({
            "population": 133_548,
            "confidence": "Tinggi",
            "factors": [
                factor("demand", "D", "Permintaan", 93, 20, 18.62),
                factor("fit", "F", "Kecocokan pelanggan", 59, 20, 11.72),
                factor("purchasing", "P", "Daya beli", 22, 10, 2.2),
                factor("competition", "K", "Persaingan", 93, 20, 18.62),
                factor("access", "A", "Akses", 56, 15, 8.45),
                factor("attractors", "G", "Penarik keramaian", 72, 15, 10.86)
            ],
            "competitors": 37,
            "competitorsCertain": 28,
            "potentialCustomers": 108_451,
            "reasons": [
                "Potensi permintaan: Calon pelanggan (usia kerja + ½ pelajar/mahasiswa) sekitar 108.451 orang, lebih banyak dari 93% wilayah lain.",
                "Persaingan: 28 pesaing terpetakan ditambah 18 yang belum pasti (dihitung setengah) (0,3 per 1.000 calon pelanggan setelah koreksi kelengkapan; median kota 0,9). Ditambah 8 PKL kopi/warkop terdaftar (2025), tidak dihitung dalam skor.",
                "Pembangkit kunjungan: Pembangkit kunjungan (kampus, kantor, mal, sekolah): 6 kampus, 8 kantor, 6 mal, 56 sekolah."
            ],
            "risks": [
                "Daya beli (proxy) lemah: 12,2% penduduk tamat diploma/sarjana (rata-rata kota 17,0%); warga P3KE 2,24 per 100 penduduk; individu DTKS 77,9 per 100 penduduk; pekerjaan formal 3,25% (proxy daya beli).",
                "Data DTKS wilayah ini memiliki lonjakan antartahun yang tidak wajar."
            ]
        }),
    )
}

fn coblong() -> Value {
    with_detail(
        row(COBLONG),
        &json!({
            "population": 118_834,
            "confidence": "Tinggi",
            "factors": [
                factor("demand", "D", "Permintaan", 83, 20, 16.55),
                factor("fit", "F", "Kecocokan pelanggan", 17, 20, 3.45),
                factor("purchasing", "P", "Daya beli", 52, 10, 5.17),
                factor("competition", "K", "Persaingan", 10, 20, 2.07),
                factor("access", "A", "Akses", 76, 15, 11.38),
                factor("attractors", "G", "Penarik keramaian", 100, 15, 15.0)
            ],
            "competitors": 263,
            "competitorsCertain": 223,
            "potentialCustomers": 96890,
            "reasons": [
                "Pembangkit kunjungan: Pembangkit kunjungan (kampus, kantor, mal, sekolah): 20 kampus, 150 kantor, 4 mal, 78 sekolah.",
                "Potensi permintaan: Calon pelanggan (usia kerja + ½ pelajar/mahasiswa) sekitar 96.890 orang, lebih banyak dari 83% wilayah lain.",
                "Aksesibilitas: 63 halte terpetakan, 21,3 km jalan utama, pusat wilayah 199 m dari jalan utama."
            ],
            "risks": [
                "Kecocokan konsumen lemah: Porsi Usia 15–34 31,1% (rata-rata kota 31,5%).",
                "Persaingan lemah: 223 pesaing terpetakan ditambah 80 yang belum pasti (dihitung setengah) (2,7 per 1.000 calon pelanggan setelah koreksi kelengkapan; median kota 0,9). Ditambah 32 PKL kopi/warkop terdaftar (2025), tidak dihitung dalam skor."
            ]
        }),
    )
}

fn lengkong() -> Value {
    with_detail(
        row(LENGKONG),
        &json!({
            "population": 72211,
            "confidence": "Tinggi",
            "factors": [
                factor("demand", "D", "Permintaan", 24, 20, 4.83),
                factor("fit", "F", "Kecocokan pelanggan", 45, 20, 8.97),
                factor("purchasing", "P", "Daya beli", 88, 10, 8.84),
                factor("competition", "K", "Persaingan", 7, 20, 1.38),
                factor("access", "A", "Akses", 69, 15, 10.34),
                factor("attractors", "G", "Penarik keramaian", 90, 15, 13.45)
            ],
            "competitors": 206,
            "competitorsCertain": 174,
            "potentialCustomers": 59102,
            "reasons": [
                "Pembangkit kunjungan: Pembangkit kunjungan (kampus, kantor, mal, sekolah): 9 kampus, 21 kantor, 4 mal, 58 sekolah.",
                "Daya beli (proxy): 27,9% penduduk tamat diploma/sarjana (rata-rata kota 17,0%); warga P3KE 2,14 per 100 penduduk; individu DTKS 18,9 per 100 penduduk; pekerjaan formal 7,13% (proxy daya beli).",
                "Aksesibilitas: 112 halte terpetakan, 17,5 km jalan utama, pusat wilayah 315 m dari jalan utama."
            ],
            "risks": [
                "Potensi permintaan lemah: Calon pelanggan (usia kerja + ½ pelajar/mahasiswa) sekitar 59.102 orang, lebih banyak dari 24% wilayah lain.",
                "Persaingan lemah: 174 pesaing terpetakan ditambah 63 yang belum pasti (dihitung setengah) (3,5 per 1.000 calon pelanggan setelah koreksi kelengkapan; median kota 0,9)."
            ]
        }),
    )
}

pub fn list() -> Value {
    json!({
        "data": [
            row(KIARACONDONG),
            row(BOJONGLOA_KALER),
            row(BANDUNG_KULON),
            row(CIDADAP)
        ]
    })
}

pub fn detail() -> Value {
    json!({ "data": kiaracondong() })
}

pub fn comparison() -> Value {
    json!({
        "data": {
            "profile": "coffee",
            "areas": [coblong(), lengkong()],
            "winner": { "id": 1, "name": "Coblong", "score": 54 },
            "strongest": { "key": "attractors", "code": "G", "label": "Penarik keramaian", "value": 100 },
            "weakest": { "key": "competition", "code": "K", "label": "Persaingan", "value": 10 },
            "summary": "Coblong unggul dengan skor 54. Paling kuat di penarik keramaian (100), paling lemah di persaingan (10)."
        }
    })
}
