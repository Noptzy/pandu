use pandu_domain::area::{FactorKey, Profile};

use super::area_fact::{AreaFact, factor_label};

pub const UNKNOWN_REQUEST: &str = "Aku belum bisa menjawab itu. Yang bisa kubantu: membandingkan kecamatan, menunjukkan peta skor, mencari area yang pesaingnya sedikit, menjelaskan skor, dan menyusun produksi besok.\n\nCoba sebut nama kecamatannya, misalnya Coblong atau Buahbatu.";
pub const UNKNOWN_VISITOR_REQUEST: &str = "Aku belum bisa menjawab itu. Yang bisa kubantu: membandingkan kecamatan, menunjukkan peta skor, mencari area yang pesaingnya sedikit, dan menjelaskan skor.\n\nCoba sebut nama kecamatannya, misalnya Coblong atau Buahbatu.";
pub const WHICH_AREA: &str =
    "Sebutkan kecamatan mana yang ingin disimpan, misalnya \"Simpan Coblong ke daftar incaran\".";
pub const ACCOUNT_NEEDED: &str = "Kamu perlu akun dulu untuk menyimpan ke daftar incaran. Tanpa akun, aku tetap bisa membandingkan dan menjelaskan kecamatan.";
pub const STEP_LIMIT: &str = "Permintaan ini butuh terlalu banyak langkah, jadi aku berhenti di sini. Coba minta satu hal saja, misalnya membandingkan 2 sampai 3 kecamatan.";
pub const DATA_UNREACHABLE: &str = "Data sedang tidak bisa dijangkau. Coba lagi sebentar lagi.";
pub const UNVERIFIED_ANSWER: &str = "Angkanya belum bisa kupastikan dari data PANDU, jadi tidak kutampilkan. Coba sebutkan nama kecamatan atau menunya.";
pub const SIGN_IN_TITLE: &str = "Butuh akun untuk menyimpan";
pub const SIGN_IN_TEXT: &str = "Daftar gratis atau masuk dulu, lalu minta asisten menyimpannya lagi. Tanpa akun tidak ada yang disimpan.";

#[must_use]
pub const fn business(profile: Profile) -> &'static str {
    match profile {
        Profile::Coffee => "kedai kopi",
        Profile::Eatery => "warung makan",
    }
}

#[must_use]
pub const fn rival(profile: Profile) -> &'static str {
    match profile {
        Profile::Coffee => "kafe",
        Profile::Eatery => "restoran",
    }
}

fn reading((key, value): (FactorKey, u8)) -> String {
    format!("{} ({value})", factor_label(key))
}

fn crowded(area: &AreaFact, profile: Profile) -> String {
    format!(
        "karena sudah ada {} {}",
        area.businesses(profile),
        rival(profile)
    )
}

#[must_use]
pub fn listed(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [only] => (*only).to_owned(),
        [first, second] => format!("{first} dan {second}"),
        [rest @ .., last] => format!("{}, dan {last}", rest.join(", ")),
    }
}

#[must_use]
pub fn comparison(best: &AreaFact, compared: usize, profile: Profile) -> String {
    let ranked = best.ranked_factors();
    let (weakest, value) = ranked[ranked.len() - 1];
    let group = if compared > 2 {
        "ketiganya"
    } else {
        "keduanya"
    };
    let cause = if weakest == FactorKey::Competition {
        format!(" {} di sana", crowded(best, profile))
    } else {
        String::new()
    };
    format!(
        "Dari {group}, **{}** paling cocok untuk {}.\n\nKuatnya di {} dan {}. Yang perlu kamu waspadai {}, nilainya cuma {value}{cause}.",
        best.name,
        business(profile),
        reading(ranked[0]),
        reading(ranked[1]),
        factor_label(weakest),
    )
}

#[must_use]
pub fn fewest_rivals(names: &[&str], profile: Profile) -> String {
    format!(
        "Tiga kecamatan dengan pesaing {} paling sedikit adalah **{}**.\n\nPesaing sedikit belum tentu ramai pembeli. Lihat juga skor totalnya sebelum memutuskan.",
        business(profile),
        listed(names),
    )
}

#[must_use]
pub fn overview(names: &[&str], profile: Profile) -> String {
    format!(
        "Ini peta skor **{}** untuk 30 kecamatan di Bandung.\n\nAngka 1 sampai {} menandai yang tertinggi: {}. Klik kecamatan lain untuk melihat skornya.",
        business(profile),
        names.len(),
        listed(names),
    )
}

#[must_use]
pub fn strongest(area: &AreaFact) -> String {
    format!("Terkuat di {}", factor_label(area.ranked_factors()[0].0))
}

#[must_use]
pub fn explanation(area: &AreaFact, profile: Profile) -> String {
    let ranked = area.ranked_factors();
    let weakest = ranked[ranked.len() - 1];
    let cause = if weakest.0 == FactorKey::Competition {
        format!(
            ", {} untuk sekitar {} ribu calon pelanggan",
            crowded(area, profile),
            (area.potential_customers + 500) / 1_000
        )
    } else {
        String::new()
    };
    format!(
        "Skor {} untuk {} **{} dari 100**, peringkat {} dari 30 kecamatan.\n\nYang menaikkan skornya {} dan {}. Yang menahannya {}{cause}.",
        area.name,
        business(profile),
        area.score,
        area.rank,
        reading(ranked[0]),
        reading(ranked[1]),
        reading(weakest),
    )
}

#[must_use]
pub fn save_requested(names: &[&str]) -> String {
    format!(
        "Aku sudah menyiapkan permintaan untuk menyimpan **{}** ke daftar incaran. Belum ada yang disimpan sampai kamu menekan Simpan.",
        listed(names)
    )
}
