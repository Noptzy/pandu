use serde_json::{Value, json};

#[derive(Clone, Copy)]
pub struct Row {
    id: u16,
    name: &'static str,
    score: u8,
    rank: u8,
    class: u8,
    density: u16,
    density_rank: u8,
    area_km2: f64,
    counts: [u32; 3],
}

pub const KIARACONDONG: Row = Row {
    id: 15,
    name: "Kiaracondong",
    score: 70,
    rank: 1,
    class: 4,
    density: 15,
    density_rank: 19,
    area_km2: 5.67,
    counts: [29, 45, 12],
};

pub const BOJONGLOA_KALER: Row = Row {
    id: 3,
    name: "Bojongloa Kaler",
    score: 68,
    rank: 2,
    class: 4,
    density: 28,
    density_rank: 13,
    area_km2: 3.07,
    counts: [15, 61, 11],
};

pub const BANDUNG_KULON: Row = Row {
    id: 14,
    name: "Bandung Kulon",
    score: 67,
    rank: 3,
    class: 4,
    density: 9,
    density_rank: 28,
    area_km2: 6.9,
    counts: [15, 39, 6],
};

pub const COBLONG: Row = Row {
    id: 1,
    name: "Coblong",
    score: 54,
    rank: 12,
    class: 3,
    density: 105,
    density_rank: 3,
    area_km2: 7.19,
    counts: [223, 475, 60],
};

pub const LENGKONG: Row = Row {
    id: 12,
    name: "Lengkong",
    score: 48,
    rank: 19,
    class: 1,
    density: 81,
    density_rank: 4,
    area_km2: 5.79,
    counts: [174, 271, 23],
};

pub const CIDADAP: Row = Row {
    id: 7,
    name: "Cidadap",
    score: 28,
    rank: 30,
    class: 0,
    density: 22,
    density_rank: 17,
    area_km2: 7.7,
    counts: [55, 107, 9],
};

pub fn row(entry: Row) -> Value {
    let Row {
        id,
        name,
        score,
        rank,
        class,
        density,
        density_rank,
        area_km2,
        counts: [cafe, restaurant, snack],
    } = entry;
    let (verdict, label) = match score {
        80.. => ("very_promising", "Sangat potensial"),
        65..=79 => ("promising", "Potensial"),
        50..=64 => ("needs_field_check", "Perlu cek lapangan"),
        _ => ("not_promising", "Kurang potensial"),
    };
    json!({
        "id": id, "name": name, "score": score, "rank": rank, "scoreClass": class,
        "verdict": verdict, "verdictLabel": label,
        "densityPerKm2": density, "densityRank": density_rank,
        "areaKm2": area_km2,
        "counts": {
            "cafe": cafe, "restaurant": restaurant, "snack": snack,
            "total": cafe + restaurant + snack
        }
    })
}
