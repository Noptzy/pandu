# Deploy PANDU

Satu VPS, Docker Compose, hanya environment production. Semua perintah dijalankan dari root repo.

| Berkas | Isi |
|---|---|
| `compose.yml` | edge Nginx (satu-satunya yang membuka port), web, api, worker email, postgres 17, valkey, job `migrate`, `bootstrap`, `roles`, jaringan `app` dan `data` (internal) |
| `compose.production.yml` | batas sumber daya, log JSON dengan rotasi, layanan `backup` dan `offsite` |
| `edge/` | image Nginx: TLS, header keamanan, batas unggahan, kompresi, batas laju, halaman galat berbahasa Indonesia |
| `env/production.env.example` | semua variabel aplikasi; salinannya `env/production.env` tidak pernah di-commit |
| `env/offsite.env.example` | tujuan dan kunci enkripsi salinan backup di luar server |
| `deploy.sh`, `lib.sh`, `preflight.sh` | periksa, ambil image, role, migrasi, bootstrap, restart, cek kesiapan, rollback otomatis |
| `roles.sql` | role Postgres dengan hak minimal |
| `backup/` | `pg_dump` harian, salinan terenkripsi di luar server, restore |

## Persiapan sekali

1. Pasang Docker Engine dengan plugin compose, `git`, `curl`, `openssl`, dan `certbot`. Firewall host hanya membuka 22, 80, dan 443. Docker melewati aturan UFW, jadi hanya edge yang boleh punya `ports`.
2. Arahkan DNS domain ke IP VPS (catatan A, dan AAAA bila VPS punya IPv6). Jaringan `app` memakai IPv6 agar edge melihat alamat asli klien IPv6; ini butuh Docker Engine 27 atau lebih baru.
3. Salin dan isi env. Semua kata sandi minimal 24 karakter, hanya huruf dan angka, agar aman di dalam URL. Buat satu per satu, jangan dipakai ulang.

   ```
   cp deploy/env/production.env.example deploy/env/production.env
   chmod 600 deploy/env/production.env
   openssl rand -hex 24
   ```

   Ganti semua nilai `GANTI-DENGAN-...`. `GEMINI_API_KEY` boleh kosong (asisten memakai mode lokal). Email dikirim lewat salah satu saja: `EMAIL_API_URL` (harus `https://`) dan `EMAIL_API_KEY`, atau `SMTP_URL`. SMTP di sini tanpa enkripsi dan tanpa login, jadi host publik ditolak kecuali `EMAIL_ALLOW_PLAIN_SMTP=true`; worker menolak menyala bila keduanya terisi. `PANDU_PUBLIC_ORIGIN` berisi `https://` dan domain tanpa path; API menolak permintaan yang mengubah data bila header Origin-nya berbeda dari nilai ini. `PANDU_COOKIE_SECURE=true` wajib di production dan `PASSWORD_HASHING_SLOTS=1` membatasi hash kata sandi yang jalan bersamaan.

   Biarkan `PANDU_IMAGE_PREFIX=pandu`; image dibangun di mesin itu sendiri.

4. Sertifikat sementara agar edge bisa menyala, lalu deploy pertama:

   ```
   sudo mkdir -p /srv/pandu/tls /srv/pandu/acme
   sudo openssl req -x509 -newkey rsa:2048 -nodes -days 7 -subj "/CN=domain-anda" \
     -keyout /srv/pandu/tls/privkey.pem -out /srv/pandu/tls/fullchain.pem
   sudo chown -R 100:101 /srv/pandu/tls
   bash deploy/deploy.sh
   ```

   Edge berjalan sebagai uid 100 dan gid 101, jadi kedua berkas harus bisa dibaca pengguna itu. Kunci `privkey.pem` cukup mode 600 atau 640 milik `100:101`; user deploy tidak perlu bisa membacanya, tetapi harus bisa masuk ke folder `/srv/pandu/tls`. `deploy.sh` mengujinya dari dalam container sebelum mengganti apa pun.

5. Tukar dengan sertifikat Let's Encrypt. Hook ini juga jalan di setiap pembaruan otomatis dari timer certbot dan memuat ulang Nginx tanpa putus:

   ```
   sudo certbot certonly --webroot -w /srv/pandu/acme -d domain-anda \
     --deploy-hook 'install -o 100 -g 101 -m 640 "$RENEWED_LINEAGE/fullchain.pem" /srv/pandu/tls/fullchain.pem && install -o 100 -g 101 -m 640 "$RENEWED_LINEAGE/privkey.pem" /srv/pandu/tls/privkey.pem && docker exec pandu-production-edge-1 nginx -e /dev/stderr -s reload'
   ```

## Deploy

```
git pull
bash deploy/deploy.sh
```

Tag image memakai commit HEAD (12 karakter); skrip menolak jalan bila ada perubahan yang belum di-commit.

Urutannya: periksa env (nilai contoh, kata sandi lemah, origin, email), sertifikat, dan konfigurasi compose; unduh atau bangun tiga image; pastikan edge bisa membaca sertifikat dan api serta worker menerima konfigurasinya; nyalakan postgres dan valkey; siapkan role; `pandu-migration up`; berikan hak akses; `pandu-bootstrap`; `compose up --wait`; lalu cek `/api/readyz` (Postgres dan Valkey harus menjawab) dan halaman depan lewat edge. Aman dijalankan ulang.

Bila tahap peralihan atau cek kesiapan gagal, versi sebelumnya (dibaca dari tag image api yang sedang berjalan) dinyalakan lagi dan diperiksa dengan cara yang sama. Migrasi database tidak dibatalkan otomatis; image lama tidak dihapus supaya rollback bisa jalan. Gagal sebelum peralihan tidak mengubah versi aplikasi yang sedang berjalan.

## Batas laju di edge

Dihitung per alamat IPv4, atau per jaringan /64 untuk IPv6.

| Jalur | Batas |
|---|---|
| `/api/auth/` (masuk, daftar, lupa kata sandi) | 10 per menit, lonjakan 10 |
| `/api/auth/me`, `/api/auth/activity` | mengikuti batas umum API, supaya banyak orang di satu jaringan tidak saling memblokir |
| `/api/assistant/` | 30 per menit, lonjakan 15 |
| semua `/api/` | 50 per detik, lonjakan 100, 50 koneksi bersamaan |

## Role database

| Role | Dipakai oleh | Hak |
|---|---|---|
| `POSTGRES_USER` | container postgres, job `roles`, restore | superuser; tidak dipakai aplikasi |
| `pandu_migrator` | `migrate`, `bootstrap` | pemilik skema `public` dan semua tabel |
| `pandu_api` | `api` | baca tulis data pengguna; data wilayah hanya baca; tidak bisa mengubah struktur |
| `pandu_worker` | `worker` | antrean email, token atur ulang kata sandi, dan membaca akun; tidak melihat data usaha lain |
| `pandu_backup` | `backup` | hanya baca, melewati Row-Level Security supaya dump lengkap |

`roles.sql` aman dijalankan ulang di setiap deploy. Ganti kata sandi role dengan mengubah nilainya di env lalu menjalankan `deploy.sh`. Kata sandi `POSTGRES_PASSWORD` hanya dipakai saat database pertama kali dibuat; menggantinya sesudah itu perlu `ALTER ROLE` manual.

Variabel opsional skrip: `PANDU_ENV_FILE` (default `deploy/env/production.env`), `PANDU_OFFSITE_ENV_FILE` (default `deploy/env/offsite.env`), `PANDU_PROJECT` (default `pandu-production`), `GIT_SHA` (dipakai apa adanya, melewati cek commit).

Alias untuk perintah di bawah (`exec`, `logs`, `ps`). Jangan menjalankan `dc up` langsung: `GIT_SHA` di env hanya penanda, tag image yang benar hanya diatur `deploy.sh`.

```
alias dc='docker compose --project-name pandu-production --env-file deploy/env/production.env -f deploy/compose.yml -f deploy/compose.production.yml'
```

## Backup

Layanan `backup` membuat dump saat start lalu tiap 24 jam ke volume `pandu-production_backup-data` sebagai `pandu-<UTC>.dump`, memeriksanya dengan `pg_restore --list`, dan menghapus yang lebih tua dari 7 hari. Bila gagal, kontainer keluar dengan kode non-nol dan Docker menjalankannya lagi.

```
dc exec backup ls -lh /backups
dc exec backup sh /backup/backup.sh
```

### Salinan terenkripsi di luar server

```
cp deploy/env/offsite.env.example deploy/env/offsite.env
chmod 600 deploy/env/offsite.env
bash deploy/deploy.sh
```

Isi tujuan penyimpanan dan `BACKUP_ENCRYPTION_PASSPHRASE`. Bila berkasnya ada, layanan `offsite` ikut menyala dan tiap jam menyalin dump baru dengan `rclone crypt`: isi dan nama berkas terenkripsi sebelum keluar dari server. Contohnya untuk penyimpanan S3-compatible; tipe rclone lain memakai pola variabel `RCLONE_CONFIG_TUJUAN_...` yang sama. Layanan hanya menambah berkas, tidak pernah menghapus, jadi atur masa simpan di sisi penyimpanan dan beri kredensial tanpa izin hapus.

**Simpan kata sandi enkripsi di luar server.** Tanpanya salinan tidak bisa dibuka.

Mengambil kembali sebuah dump dari salinan luar ke volume backup:

```
dc run --rm --no-deps -T --entrypoint sh offsite /backup/fetch-offsite.sh pandu-20261218T011657Z.dump > pandu-20261218T011657Z.dump
dc cp pandu-20261218T011657Z.dump backup:/backups/
```

### Restore

```
bash deploy/backup/restore.sh pandu-20261218T011657Z.dump
```

Skrip menghentikan `api` dan `worker`, menyimpan keadaan sekarang sebagai dump baru di volume yang sama (namanya dicetak, bisa dipakai untuk membatalkan restore), mengganti isi skema `public` dengan isi dump dalam satu transaksi, menjalankan migrasi yang lebih baru, memberikan ulang hak akses, lalu menyalakan keduanya dan mengecek kesiapannya. Bila tahap pemulihan gagal, database tidak berubah dan keduanya dinyalakan lagi.

## Uptime eksternal

Endpoint: `GET https://domain-anda/api/readyz` mengembalikan 200 dan `{"status":"ready"}` hanya bila API, Postgres, dan Valkey menjawab; selain itu 503. `GET /api/health` hanya menandakan proses API hidup.

Pasang pemeriksaan dari luar VPS ini (monitor di VPS yang mati tidak bisa melapor): Uptime Kuma di mesin lain, atau layanan hosted seperti UptimeRobot atau Better Stack. Tidak ada dependensi proyek yang ditambah.

1. Monitor HTTP(s) ke URL di atas, interval 60 detik, jenis keyword `"status":"ready"`, notifikasi setelah gagal 2 kali berturut-turut.
2. Aktifkan peringatan sertifikat TLS kedaluwarsa kurang dari 14 hari.
3. Monitor Push dengan interval 24 jam dan toleransi 12 jam; tempel URL push ke `BACKUP_HEARTBEAT_URL` di env, lalu `bash deploy/deploy.sh`. Backup yang berhenti jalan akan memicu peringatan. `BACKUP_OFFSITE_HEARTBEAT_URL` di `offsite.env` melakukan hal yang sama untuk salinan luar.

Log: semua kontainer menulis JSON ke stdout dengan rotasi 10 MB x 5 berkas. Lihat dengan `dc logs -f api edge`; setiap baris edge dan api membawa `request_id` yang sama.

## Uji lokal tanpa domain

Salin env ke luar repo, isi nilai nyata, set `PANDU_IMAGE_PREFIX=pandu`, `HTTP_PORT=8091`, `HTTPS_PORT=8491`, `PANDU_PUBLIC_ORIGIN=https://localhost:8491`, `TLS_DIR` dan `ACME_DIR` ke folder lokal berisi sertifikat self-signed, lalu:

```
PANDU_ENV_FILE=/jalur/ke/uji.env PANDU_PROJECT=pandu-prod-test bash deploy/deploy.sh
```
