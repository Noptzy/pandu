# Seed wilayah

Dimuat `pandu-bootstrap` ke Postgres. Aman dijalankan berulang.

| Berkas | Isi |
|---|---|
| `areas.geojson` | batas 30 kecamatan Kota Bandung, disederhanakan bersama sehingga rapat tanpa celah |
| `area-facts.json` | per kecamatan dan profil: enam faktor, alasan, risiko, penduduk, luas |
| `fnb-points.geojson` | 5.775 titik usaha F&B |
| `crowd-pullers.geojson` | 2.161 penarik keramaian |

## Sumber dan lisensi

- Batas wilayah dan titik: kontributor OpenStreetMap, ODbL 1.0 (https://www.openstreetmap.org/copyright). Turunannya, termasuk berkas di folder ini, tetap ODbL dan wajib mencantumkan atribusi.
- Titik tambahan: Overture Maps, CDLA-Permissive-2.0.
- Statistik penduduk: BPS dan Open Data Kota Bandung. Open Data Kota Bandung hanya untuk penggunaan non-komersial kecuali ada izin Diskominfo.

Data dibekukan pada 2026-12-11 (OpenStreetMap 2026-12-10, Overture 2026-11-18.0).
