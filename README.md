# PANDU

**Platform Analisis Navigasi Dukungan Keputusan UMKM**: peta usaha kuliner Kota Bandung yang membantu pemilik UMKM F&B memilih lokasi dengan data, lalu menentukan menu mana yang perlu diproduksi lebih dulu.

Karya untuk Tech League 2026, cabang Software Development, dengan tema *Agentic Era: Human-AI Collaboration in the Digital Economy*.

- **Tim:** _Antek Antek Async_
- **Aplikasi berjalan:** _[PEMILIK: isi alamat production setelah deploy]_
- **Harga:** gratis

## Masalah

Banyak pemilik usaha kuliner memilih tempat berjualan hanya dari perkiraan. PANDU memberi nilai pada 30 kecamatan Kota Bandung untuk kedai kopi dan warung makan, menjelaskan alasannya dengan bahasa sehari-hari, dan setelah usaha berjalan membantu menyusun prioritas produksi harian.

## Fitur utama (key features)

| Fitur | Isi | Perlu akun |
|---|---|---|
| Peta skor | 30 kecamatan diwarnai menurut skor kedai kopi, warung makan, atau kepadatan usaha; titik usaha dan penarik keramaian | tidak |
| Rincian kecamatan | enam faktor berbobot, alasan, risiko, sumber data | tidak |
| Bandingkan | 2 sampai 3 kecamatan berdampingan | tidak |
| Asisten AI | memecah permintaan menjadi langkah, memanggil alat sungguhan, berhenti di gerbang persetujuan | tidak untuk bertanya, ya untuk menyimpan |
| Daftar incaran | simpan kecamatan yang menarik | ya |
| Menu dan penjualan | harga jual, HPP, stok, masa simpan; catat manual atau impor CSV dan Excel | ya |
| Prioritas produksi | peringkat menu dengan metode SAW dan jumlah yang perlu dibuat besok | ya |

Semua angka (skor lokasi, skor SAW, jumlah produksi) dihitung oleh kode. Model AI hanya merencanakan langkah dan menulis penjelasan.

## Tampilan aplikasi

Data usaha pada gambar bersifat sintetis.

**Halaman depan**

![Halaman depan PANDU dengan kotak tanya asisten](screenshots/landing.jpg)

**Peta skor 30 kecamatan**

![Peta skor kedai kopi Kota Bandung dengan rincian Kiaracondong](screenshots/peta.jpg)

**Ringkasan usaha**

![Ringkasan berisi rencana besok, izin yang menunggu, dan area incaran](screenshots/ringkasan.jpg)

**Prioritas produksi besok**

![Tabel prioritas produksi dengan rincian hitungan skor](screenshots/produksi.jpg)

**Asisten yang meminta izin sebelum menyimpan**

![Asisten membandingkan tiga kecamatan lalu menunggu persetujuan](screenshots/asisten.jpg)

## Arsitektur

```mermaid
flowchart LR
  B[Peramban] -->|HTTPS| E[Edge Nginx]
  E -->|halaman| W[Web: React SPA]
  E -->|/api| A[API: Rust Axum]
  A --> P[(PostgreSQL 17)] & V[(Valkey: cache dan batas laju)]
  A -->|rencana dan penjelasan| G[Gemini API]
  P -->|antrean email| K[Worker email]
  K -->|lupa kata sandi| M[Layanan email]
  B -->|peta dasar| O[OpenFreeMap]
```

Backend memakai arsitektur heksagonal dalam satu workspace Cargo. Folder crate ada di `apps/api/crates/` tanpa awalan `pandu-`:

| Crate | Tugas |
|---|---|
| `pandu-domain` | aturan (skor lokasi, SAW, jumlah produksi, persetujuan) dan port |
| `pandu-application` | use case dan alat asisten |
| `pandu-infrastructure` | Postgres (SeaORM), Valkey, Gemini, email, argon2id |
| `pandu-presentation` | handler Axum, DTO, OpenAPI, galat RFC 9457 |
| `pandu-api`, `pandu-worker`, `pandu-migration`, `pandu-bootstrap` | binari server, pengirim email, migrasi, pemuat data |
| `pandu-testkit` | tiruan dan container untuk tes |

Deploy memakai satu VPS dengan Docker Compose; image dibangun langsung di server. Hanya edge yang membuka port, database dan cache ada di jaringan internal, dan API, worker, migrasi, serta backup memakai role Postgres masing-masing dengan hak minimal. Panduan lengkap: [deploy/README.md](deploy/README.md).

## Alur agen dan kendali manusia

```mermaid
flowchart TD
  Q[Permintaan pengguna] --> R[Asisten menyusun rencana langkah]
  R --> T[Jalankan alat baca] --> N{Perlu mengubah data?}
  N -->|tidak| J[Jawaban dengan angka dari kode]
  N -->|ya| S[Buat permintaan persetujuan]
  S --> K{Keputusan pemilik}
  K -->|Simpan| X[Endpoint approve menjalankan aksi satu kali]
  K -->|Jangan simpan| Y[Data tidak berubah]
  X & Y --> H[Tercatat di riwayat]
```

| Alat baca | Alat tulis (wajib persetujuan) |
|---|---|
| `find_areas`, `score_areas`, `compare_areas`, `explain_area` | `save_watchlist` |
| `read_sales`, `compute_production_priority`, `check_stock` | `save_production_plan`, `delete_duplicate_sales` |

- Alat tulis tidak pernah mengubah data. Alat hanya membuat baris persetujuan berstatus menunggu; perubahan baru terjadi ketika pemilik menekan tombol yang menyebut aksinya, misalnya "Simpan" atau "Pakai rencana".
- Pengunjung tanpa akun tidak mendapat alat tulis dan diajak masuk saat ingin menyimpan.
- Tanpa kunci Gemini, atau saat model tidak menjawab, asisten memakai mode lokal: rencana dan alat tetap dijalankan, penjelasan memakai templat.
- Kunci Gemini hanya ada di server dan tidak pernah dikirim ke peramban.

## Teknologi (tech stack)

| Bagian | Pilihan |
|---|---|
| Web | React 19, TypeScript, Vite 8, TanStack Router, Query, Form, Store, Tailwind CSS 4, React Aria Components, Motion, Zod |
| Peta | MapLibre GL JS 6, OpenFreeMap |
| API | Rust 1.100, Axum 0.8, utoipa (OpenAPI 3.1), SeaORM 1.1, Tokio |
| Data | PostgreSQL 17, Valkey 8.1 |
| AI | Google Gemini API dengan function calling |
| Infrastruktur | Docker Compose, Nginx |
| Mutu | Biome, TypeScript strict, rustfmt, Clippy, Vitest, Testing Library, MSW, Playwright, Storybook, testcontainers |

## Kebutuhan sistem (system prerequisites)

- Node.js 24 atau lebih baru dan pnpm 11.20.0 (lewat `corepack enable`)
- Rust 1.100.1 (dipasang otomatis oleh `rustup` dari `apps/api/rust-toolchain.toml`), ditambah compiler C dan CMake
- Docker Engine atau Docker Desktop dengan plugin Compose
- Git

## Variabel lingkungan

Salin `deploy/env/local.env.example` ke `deploy/env/local.env` untuk pengembangan. Berkas `.env` asli tidak pernah di-commit.

| Variabel | Wajib | Keterangan |
|---|---|---|
| `DATABASE_URL` | ya | alamat PostgreSQL |
| `VALKEY_URL` | ya | alamat Valkey |
| `PANDU_PUBLIC_ORIGIN` | ya | asal situs; permintaan yang mengubah data dari asal lain ditolak |
| `EMAIL_FROM` | ya, untuk worker | alamat pengirim email |
| `SMTP_URL` | salah satu, untuk worker | SMTP tanpa enkripsi (Mailpit saat pengembangan); host publik ditolak kecuali `EMAIL_ALLOW_PLAIN_SMTP=true` |
| `EMAIL_API_URL`, `EMAIL_API_KEY` | salah satu, untuk worker | layanan email lewat HTTPS (`http` hanya untuk loopback); jangan diisi bersama `SMTP_URL` |
| `GEMINI_API_KEY` | tidak | kosong berarti asisten memakai mode lokal |
| `GEMINI_MODELS` | tidak | urutan model cadangan, dipisah koma |
| `PANDU_API_ADDR`, `RUST_LOG` | tidak | alamat dengar API (bawaan `127.0.0.1:8080`) dan tingkat log (bawaan `info`) |
| `PANDU_COOKIE_SECURE`, `PANDU_EXPOSE_DOCS` | tidak | `false` pada yang pertama hanya untuk HTTP lokal; `true` pada yang kedua membuka `/api/docs` |
| `PANDU_SEED_DIR` | tidak | folder data wilayah untuk `pandu-bootstrap` |
| `PASSWORD_HASHING_SLOTS`, `DATABASE_MAX_CONNECTIONS` | tidak | batas hash kata sandi bersamaan dan ukuran pool database (bawaan 5) |

Variabel khusus production ada di `deploy/env/production.env.example` dan dijelaskan di [deploy/README.md](deploy/README.md).

## Mulai (getting started)

Jalankan dari folder repo. Perintah di bawah memakai Bash (Linux, macOS, atau Git Bash di Windows).

```bash
corepack enable
pnpm install
cp deploy/env/local.env.example deploy/env/local.env
docker compose --env-file deploy/env/local.env -f deploy/compose.dev.yml up -d
set -a && . deploy/env/local.env && set +a
(cd apps/api && cargo run -p pandu-migration -- up)
(cd apps/api && cargo run -p pandu-bootstrap)
(cd apps/api && cargo run -p pandu-api)
```

Di terminal kedua, worker pengirim email:

```bash
set -a && . deploy/env/local.env && set +a
(cd apps/api && cargo run -p pandu-worker)
```

Di terminal ketiga:

```bash
pnpm --filter web dev
```

Komponen antarmuka bisa dilihat satu per satu lewat `pnpm --filter web storybook`.

Buka `http://localhost:5180`. Email uji dari fitur lupa kata sandi muncul di Mailpit, `http://localhost:8026`.
Pemeriksaan dan tes (tes integrasi memakai testcontainers, jadi Docker harus menyala):

```bash
pnpm moon run :check
pnpm moon run :test
pnpm moon run :build
(cd apps/api && cargo test --workspace --features integration)
pnpm --filter web exec playwright install chrome
pnpm --filter web exec playwright test
```

## Contoh pemakaian (usage example)

Di aplikasi, buka peta lalu tulis ke asisten:

- "Bandingkan Coblong, Lengkong, dan Sukajadi untuk kedai kopi"
- "Kecamatan mana yang pesaing kedai kopinya paling sedikit?"
- "Simpan Coblong ke incaran" (meminta masuk, lalu meminta persetujuan)

Lewat API, tanpa akun:

```bash
curl "http://localhost:8080/api/areas?profile=coffee"
curl "http://localhost:8080/api/areas/compare?ids=0,1,2&profile=eatery"
curl "http://localhost:8080/api/map/points"
```

Baris pertama `/api/areas?profile=coffee` menjawab peringkat 1 Kiaracondong dengan skor 70 (`"verdictLabel":"Potensial"`). Dengan `PANDU_EXPOSE_DOCS=true`, semua endpoint terdokumentasi di `http://localhost:8080/api/docs`.

## Akun demo (demo credential)

Peta, skor, perbandingan, dan asisten bisa dicoba tanpa akun. Pendaftaran terbuka dan gratis, cukup nama, email, dan kata sandi minimal 12 karakter.

Akun demo untuk juri: _[PEMILIK: buat akun berisi data contoh sintetis di production, lalu tulis cara memperolehnya di sini]_

## Lisensi dan ucapan terima kasih (license & acknowledgments)

Hak cipta kode PANDU dipegang tim. _[PEMILIK: pilih lisensi open source bila diinginkan dan tambahkan berkas `LICENSE`]_

Data dan pustaka pihak ketiga tunduk pada lisensinya masing-masing, dirinci di [LICENSE.md](LICENSE.md):

- Data peta © kontributor [OpenStreetMap](https://www.openstreetmap.org/copyright) (ODbL 1.0)
- [Overture Maps Foundation](https://overturemaps.org) (CDLA-Permissive-2.0)
- Peta dasar [OpenFreeMap](https://openfreemap.org) © OpenMapTiles
- Badan Pusat Statistik dan Open Data Kota Bandung (Open Data hanya untuk penggunaan non-komersial)
- Ikon asisten diport dari [SmoothUI](https://github.com/educlopez/smoothui) (MIT, Eduardo Calvo)

Data menu dan penjualan yang dipakai untuk contoh bersifat sintetis.
