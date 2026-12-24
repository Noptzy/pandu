use std::time::Duration;

use super::api_error::ApiError;

const SEVERAL_ISSUES_DETAIL: &str =
    "Beberapa isian belum benar. Periksa daftar di bawah lalu coba lagi.";
const SECONDS_PER_MINUTE: u64 = 60;

fn wait_text(wait: Duration) -> String {
    let seconds = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
    if seconds <= SECONDS_PER_MINUTE {
        format!("{} detik", seconds.max(1))
    } else {
        format!("{} menit", seconds.div_ceil(SECONDS_PER_MINUTE))
    }
}

impl ApiError {
    pub(super) fn detail(&self) -> String {
        match self {
            Self::Invalid(issues) => match issues.as_slice() {
                [only] => only.detail.clone(),
                _ => SEVERAL_ISSUES_DETAIL.to_owned(),
            },
            Self::Unauthenticated => {
                "Kamu belum masuk atau sesi sudah berakhir. Masuk lagi untuk melanjutkan."
                    .to_owned()
            }
            Self::InvalidCredentials => {
                "Email atau kata sandi salah. Periksa lagi lalu coba masuk kembali.".to_owned()
            }
            Self::Forbidden => "Permintaan ini tidak diizinkan.".to_owned(),
            Self::AreaNotFound(id) => {
                format!("Area dengan nomor {id} tidak ditemukan. Pilih area dari daftar.")
            }
            Self::BusinessNotFound => {
                "Usaha tidak ditemukan. Masuk lagi, atau hubungi kami bila terus terjadi."
                    .to_owned()
            }
            Self::MenuItemNotFound => {
                "Menu ini tidak ada lagi. Muat ulang halaman untuk melihat daftar terbaru."
                    .to_owned()
            }
            Self::SaleNotFound => {
                "Penjualan ini tidak ada lagi. Muat ulang halaman untuk melihat daftar terbaru."
                    .to_owned()
            }
            Self::Missing(detail) => (*detail).to_owned(),
            Self::RouteNotFound => {
                "Alamat yang diminta tidak ada. Periksa kembali alamat yang dipakai.".to_owned()
            }
            Self::MethodNotAllowed => {
                "Cara akses ini tidak didukung untuk alamat tersebut.".to_owned()
            }
            Self::UnsupportedMediaType => {
                "Permintaan tidak bisa dibaca. Muat ulang halaman lalu coba lagi.".to_owned()
            }
            Self::MalformedBody => {
                "Isi permintaan tidak terbaca. Muat ulang halaman lalu coba lagi.".to_owned()
            }
            Self::PayloadTooLarge => "Isi permintaan terlalu besar.".to_owned(),
            Self::Conflict(issue) => issue.detail.clone(),
            Self::RateLimited(wait) => {
                format!(
                    "Terlalu banyak percobaan. Coba lagi dalam {}.",
                    wait_text(*wait)
                )
            }
            Self::Unavailable => {
                "Data sedang tidak bisa dijangkau. Coba lagi sebentar lagi.".to_owned()
            }
            Self::TimedOut => {
                "Permintaan memakan waktu terlalu lama. Coba lagi sebentar lagi.".to_owned()
            }
            Self::Internal => "Terjadi masalah di sisi kami. Coba lagi nanti.".to_owned(),
        }
    }
}
