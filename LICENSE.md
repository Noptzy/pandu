# Atribusi dan lisensi pihak ketiga

PANDU memakai data, layanan, dan perangkat lunak pihak ketiga berikut. Daftar ini wajib ikut ke mana pun salinan proyek atau datanya disebarkan.

## Data wilayah

Berkas di `apps/api/crates/bootstrap/seed/` dan salinannya di database. Data dibekukan pada 11 Desember 2026 (OpenStreetMap 10 Desember 2026, Overture rilis 2026-11-18.0).

| Sumber | Dipakai untuk | Lisensi dan syarat |
|---|---|---|
| [OpenStreetMap](https://www.openstreetmap.org/copyright), © kontributor OpenStreetMap | batas 30 kecamatan, titik usaha F&B, penarik keramaian, jalan | Open Database License (ODbL) 1.0. Wajib atribusi; basis data turunan tetap ODbL |
| [Overture Maps Foundation](https://overturemaps.org) | titik usaha tambahan | Community Data License Agreement, Permissive 2.0 (CDLA-Permissive-2.0) |
| Badan Pusat Statistik (BPS) | statistik penduduk | sebutkan BPS sebagai sumber |
| Open Data Kota Bandung | statistik penduduk dan wilayah | hanya untuk penggunaan non-komersial pribadi, kecuali ada izin Diskominfo Kota Bandung |

**Batasan non-komersial.** Karena memuat turunan data Open Data Kota Bandung, PANDU disediakan gratis. Sebelum dipublikasikan luas atau dipakai untuk tujuan komersial, minta izin tertulis dari Diskominfo Kota Bandung atau keluarkan turunan data tersebut.

## Peta dasar

| Layanan | Atribusi |
|---|---|
| [OpenFreeMap](https://openfreemap.org) | OpenFreeMap © [OpenMapTiles](https://openmaptiles.org), data dari [OpenStreetMap](https://www.openstreetmap.org/copyright) |

## Perangkat lunak yang disalin atau diport ke repo ini

### SmoothUI: AI Orb Face dan Orb

Komponen `apps/web/src/components/features/orb/` diport dari [SmoothUI](https://github.com/educlopez/smoothui) dan disesuaikan untuk PANDU. Salinan lisensi ada di `apps/web/src/components/features/orb/license-smoothui-orb.txt`.

```
MIT License

Copyright (c) 2024 Eduardo Calvo

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Konversi warna OkLab (Björn Ottosson) dan finalizer MurmurHash3 (Austin Appleby) yang dipakai shader orb berada di domain publik.

## Foto menu

Berkas di `apps/web/public/menu/` dipotong persegi dan diperkecil dari foto berikut. Foto muncul di samping menu yang namanya sama; menu lain memakai ikon.

| Berkas | Foto oleh | Lisensi |
|---|---|---|
| `croffle.webp` | [Andy Li](https://commons.wikimedia.org/w/index.php?curid=167365244) | CC0 1.0 |
| `dessert-box.webp` | [Tohm Brigitte](https://stocksnap.io/photo/flower-white-FW9PFJKEY9) | CC0 1.0 |
| `dimsum.webp` | [afterdog](https://commons.wikimedia.org/w/index.php?curid=79321048) | CC0 1.0 |
| `es-kopi-susu.webp` | [rawpixel](https://www.rawpixel.com/image/5928100/photo-image-background-public-domain-glass) | CC0 1.0 |
| `kopi-susu-gelas.webp` | [Firzafp](https://commons.wikimedia.org/w/index.php?curid=107281541) | CC BY-SA 4.0 |
| `pisang-goreng.webp` | [AndriFB](https://commons.wikimedia.org/w/index.php?curid=157885411) | CC0 1.0 |
| `rice-bowl-ayam.webp` | [Wide Awake!](https://commons.wikimedia.org/w/index.php?curid=156989903) | CC BY 4.0 |
| `seblak.webp` | [Raflinoer32](https://commons.wikimedia.org/w/index.php?curid=163228192) | CC BY-SA 4.0 |

## Huruf

[Figtree](https://fonts.google.com/specimen/Figtree), © The Figtree Project Authors, SIL Open Font License 1.1. Disajikan dari server PANDU sendiri lewat paket `@fontsource-variable/figtree`.

## Pustaka utama

Dipasang lewat pnpm dan Cargo, tidak disalin ke repo. Teks lisensi lengkap ikut di masing-masing paket.

| Pustaka | Lisensi |
|---|---|
| React, React DOM, TanStack (Router, Query, Form, Store), Tailwind CSS, tailwind-merge, clsx, Motion, Zod, Vite, Vitest, MSW, Testing Library, DialKit, openapi-typescript | MIT |
| React Aria Components, class-variance-authority, TypeScript, Playwright | Apache-2.0 |
| MapLibre GL JS | BSD-3-Clause |
| Axum, Tokio, Tower, tower-http, tracing, fred, calamine, zip | MIT |
| SeaORM, Serde, serde_json, reqwest, utoipa, Scalar (utoipa-scalar), argon2, chrono, uuid, rand, sha2, base64, futures, thiserror | MIT atau Apache-2.0 |
| csv | Unlicense atau MIT |
| Biome | MIT atau Apache-2.0 |
| moon | MIT |

## Layanan

Asisten memakai Google Gemini API bila `GEMINI_API_KEY` diisi; tanpa kunci, asisten berjalan dalam mode lokal. Email lupa kata sandi dikirim lewat layanan email yang dikonfigurasi pemilik. Keduanya tunduk pada syarat penyedia masing-masing.
