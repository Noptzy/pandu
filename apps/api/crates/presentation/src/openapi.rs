use utoipa::OpenApi;

use crate::{
    api_routes::api_routes, openapi_security::SessionCookieScheme, problem::ProblemDetails,
};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "PANDU API",
        description = "Peta F&B Kota Bandung: skor kecamatan untuk usaha kedai kopi dan warung makan, titik usaha dan penarik keramaian, serta akun dan profil usaha pemiliknya. Endpoint peta dan skor publik dan hanya membaca; skor, peringkat, dan angka lain dihitung di server. Akun memakai cookie sesi HttpOnly; setiap permintaan yang mengubah data harus membawa header Origin yang sama dengan alamat aplikasi dan Content-Type application/json."
    ),
    servers((url = "/api")),
    components(schemas(ProblemDetails)),
    modifiers(&SessionCookieScheme),
    tags(
        (name = "health", description = "Pemeriksaan kesehatan layanan"),
        (name = "areas", description = "Skor, peringkat, rincian, dan perbandingan kecamatan"),
        (name = "map", description = "Data GeoJSON untuk peta: titik usaha dan batas kecamatan"),
        (name = "auth", description = "Daftar, masuk, keluar, lupa dan atur ulang kata sandi, dan pengguna yang sedang masuk"),
        (name = "business", description = "Profil usaha, jawaban layar sambutan, dan penghapusan usaha milik pengguna"),
        (name = "approvals", description = "Permintaan persetujuan sebelum data usaha diubah atas nama pemilik"),
        (name = "watchlist", description = "Area yang disimpan pemilik sebagai incaran"),
        (name = "menu", description = "Daftar menu usaha: harga, modal, stok, dan masa simpan"),
        (name = "sales", description = "Catatan penjualan, impor file, dan data ganda"),
        (name = "production", description = "Bobot, prioritas, dan rencana produksi yang dihitung server"),
        (name = "assistant", description = "Asisten lokasi yang merencanakan langkah, memakai data PANDU, dan meminta persetujuan sebelum menyimpan")
    )
)]
pub struct ApiDoc;

pub fn openapi_json() -> Result<String, serde_json::Error> {
    api_routes().1.to_pretty_json()
}
