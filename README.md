# LokaWeb

Builder website otomatis yang sederhana, bersih, dan ramah pengguna non-teknis untuk UMKM, penyedia jasa lokal, serta eksportir Indonesia. Dibangun sebagai arsitektur produksi untuk **Web Application Competition Techcomfest 2027** (Sub-Tema 2: *Economy & Digital Empowerment* / SDG 8) dengan kesiapan pengembangan jangka panjang menjadi layanan SaaS nyata.

Berbeda dari builder bergaya developer seperti Lovable atau v0 yang menuntut pemahaman istilah teknis, LokaWeb dirancang agar siapa pun cukup menulis cerita singkat tentang usahanya (atau memilih salah satu gaya desain), mengubah teks, foto, dan harga langsung di atas pratinjau halaman, lalu langsung mendapatkan situs katalog WhatsApp, profil jasa, atau etalase ekspor dwibahasa ID/EN lengkap dengan formulir penawaran (RFQ).

**Tautan Produksi Aktif:**
- **Aplikasi Utama:** `https://lokaweb.rivaldigunawanyusuf.com`
- **Contoh Halaman Publik Pelanggan (`/s/<slug>`):**
  - `https://lokaweb.rivaldigunawanyusuf.com/s/senja-atelier` (Lookbook 2 Kolom Fashion)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/aroma-nusantara` (Galeri Gelap Atelier & Parfum)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/karya-rasa-pantry` (Etalase Pantry & Bumbu)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/karsa-ceramics` (Minimalis Kyoto & Keramik)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/kopi-gayo-nusantara` (Editorial Bento Kopi)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/dapur-kue-sari` (Katalog & Menu Kuliner UMKM)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/rempah-maluku-jaya` (Katalog Ekspor B2B & Formulir RFQ)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/tenun-timor-karya` (Galeri Kriya & Geser Samping)
  - `https://lokaweb.rivaldigunawanyusuf.com/s/kilau-shoe-care` (Studio Jasa & Tabel Tarif)
- **Akun Demo UMKM (login 1-klik di `/masuk`):** `demo@lokaweb.id` / `demo1234`

## Dampak untuk UMKM (Sub-Tema 2 / SDG 8)

Setiap fitur inti LokaWeb diarahkan langsung untuk menjawab tiga pilar Sub-Tema 2:

1. **Memperluas akses pasar:** Etalase publik ringan (`/s/<slug>`) yang siap ditempel di bio Instagram, Google Maps, kartu QR meja ukuran A6, maupun dibagikan ke pembeli luar negeri dalam bahasa Inggris.
2. **Meningkatkan efisiensi operasional:** Keranjang belanja otomatis menyusun rincian pesanan dan total Rupiah langsung ke WhatsApp (`wa.me/62...`), serta merapikan permintaan penawaran B2B (RFQ) di satu kotak masuk `/dashboard` dengan ekspor CSV yang aman dari formula injection.
3. **Mendorong pertumbuhan ekonomi lokal yang inklusif:** Tanpa coding, ringan dibuka di jaringan seluler luar Jawa, memahami penulisan harga lokal (`15rb`, `15k`, `1,5 juta`), dan menghitung status buka tutup otomatis sesuai zona waktu `WIB`, `WITA`, serta `WIT`.

## Arsitektur Monorepo

Seluruh kode tersusun dalam satu monorepo yang memisahkan backend **Rust** dan frontend **SvelteKit**:

- **Backend (`apps/api`)**: Rust (edition 2024), Axum 0.8, **SQLx 0.8 + PostgreSQL 16** (native `JSONB`, indeks **GIN** pada `spec_json`, `TIMESTAMPTZ`, foreign key `ON DELETE CASCADE`, `PgPoolOptions`), Tokio, Argon2id (autentikasi sesi cookie `HttpOnly`), `tower-http`, dan `reqwest` pure-Rust (`rustls-tls`).
- **Frontend (`apps/web`)**: SvelteKit 2, Svelte 5 runes, Tailwind CSS v4, **GSAP 3 + ScrollTrigger** (`gsap`), `lucide-svelte`, `qrcode`, dan `@sveltejs/adapter-node`.
- **Reverse Proxy Same-Origin**: Di lingkungan lokal, `apps/web/src/hooks.server.ts` meneruskan `/api/*` dan `/uploads/*` ke backend Rust (`API_INTERNAL_URL`). Di server produksi VPS, Nginx mengarahkan `/api/*` dan `/uploads/*` langsung ke port Rust API sementara SvelteKit Node (`127.0.0.1:47312`) menangani rendering halaman sehingga cookie sesi tetap same-origin.
- **Database Produksi**: PostgreSQL 16 dapat dijalankan secara lokal (`docker-compose.yml` atau Homebrew `postgresql@16`), di VPS Ubuntu (`postgresql` dengan role `lokaweb`), maupun layanan managed PostgreSQL (Supabase, Neon, Google Cloud SQL, Railway, AWS RDS) cukup dengan menyesuaikan `DATABASE_URL`. Skema dan data contoh dibuat secara idempoten saat backend mulai berjalan.
- **Penyimpanan Media**: Gambar hasil generator AI (Meta AI `muse-image-1.0`) dikompresi ke WebP melalui `cwebp` di server dan disimpan pada `data/uploads/`.

```text
Techcomfest/
├── apps/
│   ├── api/                        # Backend Rust (Axum 0.8 + SQLx 0.8 PostgreSQL)
│   │   ├── Cargo.toml
│   │   ├── migrations/
│   │   │   └── 0001_initial.sql    # Skema PostgreSQL (JSONB, GIN, TIMESTAMPTZ, CASCADE)
│   │   └── src/
│   │       ├── config.rs
│   │       ├── error.rs
│   │       ├── lib.rs              # Router REST API & unit tests
│   │       ├── main.rs
│   │       ├── state.rs
│   │       ├── db/                 # PgPool, migrasi, seed & backfill demo idempoten
│   │       ├── models/             # User, Inquiry, SiteSpec v2 & normalisasi
│   │       ├── routes/             # health, auth, public, sites, inquiries
│   │       └── services/           # nlp, presets, generator, meta_ai, html_export, auth, rate_limit
│   └── web/                        # Frontend SvelteKit 2 (Svelte 5 + Tailwind v4 + GSAP 3)
│       ├── package.json
│       ├── svelte.config.js
│       ├── tsconfig.json
│       ├── vite.config.ts
│       ├── static/
│       │   ├── apple-touch-icon.png
│       │   ├── favicon.ico
│       │   ├── favicon.png
│       │   ├── favicon.svg
│       │   └── images/
│       │       ├── landing/        # 4 ilustrasi editorial Meta AI (WebP terkompresi)
│       │       └── showcase/       # Foto contoh usaha Nusantara (WebP)
│       └── src/
│           ├── app.html            # Favicon suite, theme-color, font Newsreader italic & skrip anti-FOUC
│           ├── app.css             # Design token Light/Dark + dialog center/Safari + container layout + print A6
│           ├── hooks.server.ts
│           ├── lib/
│           │   ├── components/
│           │   │   ├── renderer/   # SiteRenderer, HeroSection, CatalogSection, ContentSections, CartAndReportModals
│           │   │   ├── studio/     # ImageCropper, MediaPicker, ProductManager, ProductListContent,
│           │   │   │               # SectionEditModal, SectionManagerModal, SectionEditor, DesignPanel, AiAssistPanel, PublishModals
│           │   │   └── ui/         # Navbar, Footer, LokaLogo, LokaIcon, LayoutWireframePreview,
│           │   │                   # ModalDialog, ConfirmDialog, QrStandeeCard, ToastHost
│           │   ├── stores/         # theme.svelte.ts, toast.svelte.ts
│           │   ├── types/          # site.ts (9 tata letak, 9 palet warna, 8 gaya katalog)
│           │   └── utils/          # format.ts (Rupiah, slug, WA URL, WIB/WITA/WIT), imageCrop.ts, landingMotion.ts
│           └── routes/
│               ├── +layout.svelte
│               ├── +page.server.ts
│               ├── +page.svelte         # Landing page + Hero triptych + sidebar 9 contoh usaha + GSAP ScrollTrigger
│               ├── desain/+page.svelte  # Galeri 10 desain siap pakai & pratinjau interaktif
│               ├── mulai/+page.svelte   # Wizard 3 langkah + wireframe bersama & pratinjau langsung
│               ├── studio/[id]/         # Studio visual mode ganda (Kanvas klik-langsung | Sidebar opsional)
│               ├── s/[slug]/            # Halaman publik SSR pelanggan + SEO + JSON-LD + keranjang WA/RFQ
│               ├── dashboard/           # Situs Saya, Pesanan & RFQ, Pengaturan tema
│               ├── masuk/               # Login email + tombol 1-klik Akun Demo UMKM
│               └── daftar/              # Registrasi & klaim otomatis draf tamu
├── data/
│   └── uploads/                    # Gambar WebP/PNG unggahan atau hasil Meta AI (runtime)
├── deploy/
│   └── deploy-ubuntu22.sh          # Skrip deploy otomatis Ubuntu 22.04/24.04 (PostgreSQL + Nginx + Certbot)
├── docs/
│   └── api-contract.md             # Kontrak REST API lengkap
├── docker-compose.yml              # PostgreSQL 16 Alpine lokal/portabel
├── Cargo.toml
├── Cargo.lock
├── package.json
├── pnpm-lock.yaml
├── pnpm-workspace.yaml
└── .env.example
```

## Referensi Produk Nyata & Keputusan UX

Alur kerja dan tata letak LokaWeb dirancang dengan mempelajari produk nyata di Indonesia maupun luar negeri:

- **Durable (`durable.co`)**: Keterbacaan yang tenang, kanvas hangat, kartu rounded, dan penyajian opsi bertahap melalui pil kategori yang ringkas.
- **Hostinger Website Builder ID (`hostinger.co.id/website-builder`)**: Bagian pembuka yang langsung meminta cerita usaha tanpa form rumit, dilengkapi contoh pratinjau hasil jadi dan pesan manfaat yang jelas.
- **Berdu (`berdu.id`)**: Kedekatan konteks jualan UMKM Indonesia (pesan WhatsApp, QR meja, info lokasi), disederhanakan agar tampilan toko tetap rapi.
- **Web Ekspor (`webekspor.com`)**: Kebutuhan kredibilitas B2B/ekspor (bahasa ID/EN, MOQ, HS Code, lencana legalitas NIB/Halal/ISO, formulir RFQ) yang bisa dicoba langsung tanpa harus membayar sebelum melihat pratinjau.
- **Squarespace, Wix, Canva & Shopify Online Store**: Pola edit klik langsung di atas pratinjau (modal terfokus dan dock bawah ringkas) pada `/studio/[id]`, sehingga pengguna awam cukup mengetuk bagian yang ingin diubah alih-alih bingung menghadapi sidebar penuh formulir.
- **Referensi Variasi Katalog Nyata**: `SaintP` (lookbook 2 kolom yang rapi di ponsel), `Vanilla Vieny-Su` & `Indcocopro` (etalase ekspor lengkap dengan tab foto dan tabel spesifikasi), `Telepati.che` (editorial terpusat), `Oaken Lab` (galeri gelap berlatar tenang), `Graza` (pantry cerah dengan label dan harga di kartu kemasan), serta `Kurasu Kyoto` & `SukkhaCitta` (tampilan minimalis dengan bingkai shoji bening dan garis pembatas halus).

## Sistem Desain: Identitas Brand, Light/Dark Mode & Animasi

LokaWeb membangun sistem identitas visual terpadu dengan dukungan penuh **Mode Terang** dan **Mode Gelap** di seluruh platform (sakelar cepat di Navbar dan Studio, serta pemilih 3 mode `Terang / Gelap / Ikuti Sistem` di `/dashboard` via `@custom-variant dark (&:where([data-theme="dark"], [data-theme="dark"] *));`):

- **Logo & Favicon Baru (`LokaLogo.svelte`, `app.html`, `apps/web/static/`)**: Logo memakai monogram huruf `L` berwarna Warm Ivory (`#FAF9F6`) yang membingkai ubin bento melengkung Ice-Blue (`#BFDBFE` ke `#93C5FD`) di atas squircle Cobalt (`#2563EB` ke `#1D4ED8`), dipadukan dengan wordmark `Loka` (`Plus Jakarta Sans` semibold) dan *Web* (`Newsreader` italic). Disertai ikon duotone `LokaIcon.svelte` (16 ikon konsisten) serta rangkaian favicon lengkap (`favicon.svg`, `favicon.png`, `favicon.ico`, `apple-touch-icon.png`) dengan ID gradient unik per instance (`$props.id()`).
- **Light Mode**: Latar kanvas hangat (`#faf9f6`), kartu putih (`#ffffff`), aksen tonal (`#f3f2ee`), teks arang lembut (`#1f2328`), dan biru utama (`#2563eb`).
- **Dark Mode**: Slate gelap lembut (`#0e1117` / `#161b26` / `#1c2331`), teks putih lembut (`#f1f4f8`), nyaman dibaca tanpa latar hitam pekat maupun warna menyilaukan.
- **9 Tata Letak, 9 Palet Warna & 8 Gaya Katalog (`SiteRenderer`)**: Setiap situs pelanggan memakai susunan halaman dan katalog sesuai jenis usahanya (`Lookbook Butik`, `Galeri Gelap Atelier`, `Pantry Kemasan`, `Minimalis Kyoto`, `Etalase Ekspor B2B`, `Galeri Kriya`, `Kuliner Hangat`, `Studio Jasa`, dan `Editorial Bento`) bersama 9 palet warna (`Biru Bersih`, `Terakota Hangat`, `Hijau Alami`, `Navy Ekspor`, `Espresso & Emas`, `Abu Minimalis`, `Galeri Gelap (Noir)`, `Pantry Zaitun & Krem`, dan `Kertas Pasir Kyoto`).
- **Animasi Halaman Utama (`landingMotion.ts`)**: `GSAP 3 + ScrollTrigger` dimuat secara browser-only dengan `ignoreMobileResize: true` untuk kemunculan Hero, perpindahan contoh pratinjau, dan reveal antarbagian halaman, dibungkus `gsap.matchMedia('(prefers-reduced-motion: no-preference)')` agar tetap ramah bagi pengaturan *reduced motion*.

## Fitur Utama

1. **Landing Page Interaktif (`/`)**:
   - **Hero Story Bar & Triptych**: Judul `Plus Jakarta Sans` + *Newsreader* italic dengan input cerita 1 baris (`#hero-story-input` yang mengirim teks langsung ke `/mulai?story=...`), 3 contoh cepat (`Parfum Atelier`, `Kopi Gayo`, `Pantry & Bumbu`), serta tampilan bertumpuk 3 etalase (`Aroma Nusantara Lab`, `Kopi Gayo Nusantara`, `Karya Rasa Pantry`) yang bisa diklik untuk bertukar posisi ke kartu utama.
   - **Showcase 9 Gaya Website (`#contoh`)**: Sidebar kiri sejajar tinggi berisi 9 contoh usaha di desktop (serta strip horizontal di ponsel/tablet) yang langsung memuat pratinjau `<SiteRenderer />` dalam mode Desktop maupun Ponsel, dilengkapi 4 ilustrasi editorial buatan Meta AI, perbandingan sebelum/sesudah WhatsApp, dampak SDG 8, dan rincian biaya.
2. **Wizard 3 Langkah (`/mulai`)**: Cukup tulis cerita singkat usaha atau pilih 1 dari 10 desain / 9 gaya tata letak yang sudah dilengkapi thumbnail wireframe (`LayoutWireframePreview.svelte`) dan modal pratinjau langsung. Kategori usaha, kota, provinsi, dan zona waktu (`WIB` / `WITA` / `WIT`) terdeteksi otomatis.
3. **Studio Visual Mode Ganda (`/studio/[id]`)**:
   - **Mode Kanvas (Default)**: Menampilkan website penuh di tengah layar; pemilik cukup mengetuk judul, foto, produk, atau bagian mana pun untuk langsung mengubahnya lewat modal terpusat yang sederhana (`SectionEditModal`, `ProductManager`, `SectionManagerModal`).
   - **Dock Bawah Mengambang**: Tombol cepat untuk **Produk**, **Tampilan** (tema, warna, layout, info bisnis), **Bagian Halaman**, dan **Asisten AI** dengan panel non-blocking di desktop.
   - **Mode Sidebar Opsional**: Tombol sakelar **Kanvas | Sidebar** di top bar desktop (dan panel geser di ponsel/tablet) bagi pengguna yang lebih terbiasa mengedit lewat daftar sidebar klasik.
   - **Alat Potong & Atur Foto (`ImageCropper.svelte`, `imageCrop.ts`)**: Crop foto interaktif langsung di `MediaPicker` untuk Hero maupun produk (rasio `4:5`, `1:1`, `3:2`, `16:9`, geser, zoom, putar, serta mode penuh atau foto utuh tanpa terpotong) dengan kompresi WebP/JPEG ringan.
   - **Kompatibilitas Mobile & Riwayat**: `ModalDialog` menggunakan pola *block-scroll* dengan header dan footer *sticky* agar isi modal tidak terpotong di Safari iOS maupun layar pendek, disertai *Undo/Redo*, simpan otomatis, riwayat versi (`POST /api/sites/:id/restore`), dan pratinjau dwibahasa ID/EN.
4. **Katalog Pelanggan Berfilter, Label Promo & 3 Rak (`CatalogSection.svelte`)**:
   - Etalase publik dilengkapi filter satu baris (`Cari`, popover `Filter & Urutkan`), label produk (`Diskon`, `Paling Laris`, `Baru`, `Stok Terbatas`, `Rekomendasi`) dengan harga coret & persentase hemat otomatis, serta penyusunan otomatis 3 rak katalog (`Sedang Diskon`, `Paling Laris`, dan `Semua Produk`).
5. **Pembuat Foto Ilustrasi Awal (Meta AI `muse-image-1.0`)**: Lewat `POST /api/sites/:id/generate-image`, pengguna bisa menekan tombol **Buat Foto dengan AI** di `MediaPicker` (disertai catatan untuk menggantinya dengan foto produk asli bila sudah siap). Backend mengompresi hasil gambar ke WebP lewat `cwebp` dan menyimpannya ke `data/uploads/`.
6. **Publikasi Aman, Kartu QR A6 & Ekspor HTML Mandiri**: Situs katalog lokal/jasa memblokir publikasi jika masih ada produk tampil tanpa harga (`0`), sementara mode `export_b2b` tetap mengizinkan permintaan RFQ. Dilengkapi cek ketersediaan slug, Kartu QR meja ukuran A6 siap cetak, dan unduhan file HTML mandiri yang bersih.
7. **Dasbor Pemilik (`/dashboard`)**: Ringkasan kunjungan, klik WhatsApp, dan pesanan masuk; kartu daftar situs yang sejajar rapi; kotak masuk pesanan & RFQ dengan filter status dan ekspor CSV aman; serta pengaturan tema antarmuka.

## Cara Akses Pelanggan (`/s/<slug>`) & Keamanan Sesi Saat Update Server

### Akses Website oleh Pelanggan
Setiap website usaha memiliki tautan publik `/s/<slug>`:
1. **Selama berstatus `Draf`**: Website hanya dapat dibuka pemilik di `/studio/[id]`. Pengunjung publik yang mengakses `/s/<slug>` akan menerima halaman tidak ditemukan (`404`) hingga pemilik menekan **Tayangkan** (`POST /api/sites/:id/publish`).
2. **Setelah berstatus `Tayang`**: Pelanggan bisa membuka langsung dari ponsel maupun laptop lewat `https://lokaweb.rivaldigunawanyusuf.com/s/<slug>` (atau `http://localhost:5173/s/<slug>` saat dev lokal / `http://localhost:3005/s/<slug>` saat preview build lokal), memindai **Kartu QR Meja A6**, dan langsung memesan ke WhatsApp atau mengirim RFQ tanpa perlu login.

### Dampak Update Server Terhadap Pengguna yang Sedang Mengedit
- **Tidak ada refresh paksa otomatis**: Restart layanan frontend (`systemctl restart lokaweb-web.service`) saat update tidak me-reload tab browser yang sedang dibuka pengguna, sehingga pengeditan di Studio (`/studio/[id]`) tidak terganggu.
- **Data tersimpan di PostgreSQL & sesi tetap aman**: Setiap simpan di Studio langsung tersimpan di PostgreSQL (`PATCH /api/sites/:id`), sedangkan sesi login pengguna tersimpan aman di tabel `sessions` melalui cookie `HttpOnly`.
- **Kapan perubahan tampil**: Pengunjung baru atau pengguna yang melakukan refresh manual (`F5` / `Cmd+R`) langsung menerima versi antarmuka terbaru.

## Kepatuhan Aturan Lomba (Techcomfest 2027)

### Dibangun dari Kode Sendiri (Aturan G.3)
Meskipun LokaWeb menghasilkan situs untuk UMKM, **seluruh aplikasi LokaWeb ditulis sendiri dari kode sumber** memakai Rust (Axum + SQLx PostgreSQL) dan SvelteKit 2 (Svelte 5 + Tailwind CSS v4 + GSAP 3), bukan dirakit memakai platform builder seperti Wix atau WordPress. Arsitekturnya mengikuti pola *AI membantu menyusun data JSON (`SiteSpec`), lalu kode buatan tim merender dan melayani seluruh halaman*.

### Penggunaan AI & Kepatuhan Privasi (Aturan G.6 & UU PDP)
- **Konten & Struktur:** Generator bawaan bekerja deterministik tanpa bergantung ke layanan AI luar agar tetap cepat dan konsisten. Jika kunci LLM opsional diaktifkan, nomor telepon, email, dan data sensitif disamarkan otomatis (`redact_pii_for_ai`) sebelum teks dikirim keluar.
- **Gambar Ilustrasi Studio:** Fitur **Buat Foto dengan AI** (Meta AI `muse-image-1.0`) dipanggil khusus dari server dengan kunci yang tersimpan di `.env.local` / `.env` produksi, disertai pengingat agar pemilik memakai foto produk asli ketika sudah tersedia.
- **Verifikasi Pemilik:** Lencana legalitas (Halal, P-IRT, BPOM, NIB, ISO) hanya tampil apabila pemilik mengisi nomor izinnya. Footer situs publik menyertakan tanggal pembaruan serta tombol **Laporkan situs**.
- **Pengembangan:** Asisten AI digunakan dalam proses penulisan dan peninjauan kode; seluruh arsitektur, skema database, keamanan, dan pengujian dijalankan langsung pada repositori.

### Sumber & Lisensi Aset (Aturan G.4)
- **Logo, Favicon & Ikon:** Dirancang dan ditulis langsung dalam kode SVG/raster (`LokaLogo.svelte`, `LokaIcon.svelte`, `favicon.svg`, `favicon.png`, `favicon.ico`, `apple-touch-icon.png`).
- **Tipografi:** Plus Jakarta Sans, Newsreader, Fraunces, dan DM Sans (lisensi SIL Open Font License / OFL).
- **Ikon Antarmuka:** `lucide-svelte` (lisensi ISC) untuk kontrol antarmuka sekunder.
- **Ilustrasi Editorial Landing (`apps/web/static/images/landing/`):** 4 gambar WebP (`step-1-cerita.webp`, `step-2-studio.webp`, `step-3-tayang.webp`, `sdg8-empowerment.webp`) dibuat dengan Meta AI (`muse-image-1.0`), dikonversi ke WebP secara lokal, serta diperiksa bebas watermark maupun teks cacat.
- **Foto Showcase Demo:** Aset lokal di `apps/web/static/images/showcase/` khusus untuk contoh usaha fiktif yang bersifat ilustratif.

## Kontrak REST API

Rincian payload setiap endpoint tersedia di [docs/api-contract.md](docs/api-contract.md). Endpoint utama:

- `GET /api/health` (`{"db":"postgresql-connected","engine":"rust-axum-sqlx-postgres","status":"ok"}`)
- `GET /api/templates`, `GET /api/public/showcase`, `GET /api/public/sites/:slug`
- `POST /api/public/:slug/inquiries`, `POST /api/public/:slug/track`, `POST /api/public/:slug/report`
- `GET /api/auth/me`, `POST /api/auth/register`, `POST /api/auth/login`, `POST /api/auth/demo`, `POST /api/auth/logout`
- `GET /api/sites`, `POST /api/sites/generate`, `GET/PATCH/DELETE /api/sites/:id`, `POST /api/sites/:id/duplicate`
- `POST /api/sites/:id/ai-assist`, `POST /api/sites/:id/generate-image`, `POST /api/sites/:id/publish`, `GET /api/sites/:id/versions`, `POST /api/sites/:id/restore`, `GET /api/sites/:id/export-html`
- `GET /api/inquiries`, `PATCH /api/inquiries/:id`, `GET /api/inquiries/export`

## Konfigurasi & Menjalankan Lokal

### Prasyarat
- Rust (`cargo` + `rustc`, edition 2024)
- Node.js 20+ dan `pnpm`
- **PostgreSQL 16** (lokal via Homebrew `postgresql@16`, Docker via `docker-compose.yml`, atau managed PostgreSQL)
- Opsional: `cwebp` untuk kompresi gambar WebP otomatis di server

### 1. Siapkan PostgreSQL

Menggunakan Docker Compose:

```bash
docker compose up -d postgres
```

Atau menggunakan PostgreSQL lokal:

```bash
createdb lokaweb
```

### 2. Salin Environment

```bash
cp .env.example .env.local
```

Sesuaikan `DATABASE_URL` (contoh lokal: `postgres://postgres:postgres@127.0.0.1:5432/lokaweb` atau `postgres://<user>@127.0.0.1:5432/lokaweb`), `DB_MAX_CONNECTIONS`, dan `META_AI_API_KEY` (opsional, untuk fitur **Buat Foto dengan AI**). File `.env.local` masuk `.gitignore`; jangan pernah memasukkan API key ke dalam kode sumber, `.env.example`, atau bundel frontend.

### 3. Instal Dependensi Frontend

```bash
pnpm install
```

### 4. Jalankan Backend Rust dan Frontend SvelteKit

Terminal 1 (Backend Rust pada port `8080`, menjalankan migrasi & seed otomatis ke PostgreSQL):

```bash
set -a && source .env.local && set +a
pnpm dev:api
```

Terminal 2 (Frontend SvelteKit dev server pada port `5173`):

```bash
pnpm dev:web
```

Atau untuk menjalankan hasil build produksi secara lokal pada port `3005`:

```bash
pnpm build
API_INTERNAL_URL=http://127.0.0.1:8080 PORT=3005 ORIGIN=http://localhost:3005 node apps/web/build
```

## Deploy & Update Produksi di VPS Ubuntu (22.04 / 24.04 LTS)

Skrip deploy otomatis tersedia di [`deploy/deploy-ubuntu22.sh`](deploy/deploy-ubuntu22.sh) dan dirancang ringan untuk VPS bersama (RAM 4 GB, storage 20 GB, tanpa Docker):

- **Alokasi Port Default (non-bentrok):** Rust API `127.0.0.1:47311`, SvelteKit Node `127.0.0.1:47312` (dapat diatur lewat `API_PORT` dan `WEB_PORT`).
- **Direktori Aplikasi:** `/var/www/lokaweb`
- **Layanan `systemd`:** `lokaweb-api.service` & `lokaweb-web.service` (batas `MemoryMax=512M` per layanan).
- **Reverse Proxy & SSL:** Nginx `/etc/nginx/sites-available/lokaweb.rivaldigunawanyusuf.com` + Let's Encrypt Certbot.

### 1. Deploy Awal di VPS Baru

Pastikan DNS A record domain (`lokaweb.rivaldigunawanyusuf.com`) sudah mengarah ke IP VPS, lalu jalankan:

```bash
git clone https://github.com/rivaldigunawanyusuf/lokaweb.git /var/www/lokaweb
bash /var/www/lokaweb/deploy/deploy-ubuntu22.sh
```

Jika ingin mengganti port atau domain saat setup awal:

```bash
DOMAIN="lokaweb.rivaldigunawanyusuf.com" API_PORT=47311 WEB_PORT=47312 \
  bash /var/www/lokaweb/deploy/deploy-ubuntu22.sh
```

*(Opsional: tambahkan kunci AI ke `/var/www/lokaweb/.env` lalu `systemctl restart lokaweb-api.service` bila ingin mengaktifkan generator AI eksternal di server produksi.)*

### 2. Cek Perubahan Sebelum Update Rutin

```bash
cd /var/www/lokaweb
git fetch origin main
git log -1 --oneline
git diff --stat HEAD..origin/main
```

### 3. Update Rutin Frontend-Only (SvelteKit)

Gunakan saat `git diff` hanya menyentuh `apps/web/` tanpa perubahan backend Rust maupun penambahan paket baru:

```bash
cd /var/www/lokaweb
git pull --ff-only origin main
NODE_OPTIONS="--max-old-space-size=1536" pnpm --filter @lokaweb/web build
systemctl restart lokaweb-web.service
sleep 2
systemctl is-active lokaweb-web.service lokaweb-api.service
curl -sfI https://lokaweb.rivaldigunawanyusuf.com/ | head -n 5
curl -sf https://lokaweb.rivaldigunawanyusuf.com/api/health && echo ""
```

*(Jika `package.json` atau `pnpm-lock.yaml` ikut berubah, jalankan `(pnpm install --frozen-lockfile || pnpm install)` sebelum `pnpm --filter @lokaweb/web build`.)*

### 4. Update Full Stack (Backend Rust + Frontend SvelteKit)

Gunakan saat pembaruan menyentuh `apps/api/` (atau migrasi SQL) sekaligus `apps/web/`:

```bash
cd /var/www/lokaweb
git pull --ff-only origin main
source "$HOME/.cargo/env"
CARGO_BUILD_JOBS=2 CARGO_PROFILE_RELEASE_STRIP=symbols \
  cargo build --release --manifest-path apps/api/Cargo.toml
cp target/release/lokaweb-api bin/lokaweb-api
chmod +x bin/lokaweb-api
cargo clean
rm -rf "$HOME/.cargo/registry/cache" "$HOME/.cargo/git/checkouts"
(pnpm install --frozen-lockfile || pnpm install)
NODE_OPTIONS="--max-old-space-size=1536" pnpm --filter @lokaweb/web build
pnpm store prune
systemctl restart lokaweb-api.service lokaweb-web.service
sleep 3
systemctl is-active lokaweb-api.service lokaweb-web.service
curl -sf https://lokaweb.rivaldigunawanyusuf.com/api/health && echo ""
curl -sfI https://lokaweb.rivaldigunawanyusuf.com/ | head -n 5
```

### 5. Pemeriksaan Log & Troubleshooting Singkat

```bash
systemctl status lokaweb-api.service lokaweb-web.service --no-pager -l
journalctl -u lokaweb-api.service -n 50 --no-pager
journalctl -u lokaweb-web.service -n 50 --no-pager
curl -sf http://127.0.0.1:47311/api/health && echo ""
```

## Pengujian & Verifikasi

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
pnpm --filter @lokaweb/web check
pnpm --filter @lokaweb/web build
```

Cakupan verifikasi sistem:
- **Backend Rust:** Unit tests (`cargo test --workspace`) dan linter (`cargo clippy --workspace --all-targets -- -D warnings`) mencakup skema PostgreSQL 16 (`users`, `sessions`, `sites`, `site_versions`, `inquiries`, `reports`), indeks GIN `spec_json`, seed serta backfill demo idempoten, validasi harga sebelum publish, dan `ON DELETE CASCADE`.
- **Frontend SvelteKit:** Pemeriksaan tipe (`svelte-check`), kompilasi produksi `@sveltejs/adapter-node`, pemindaian kebocoran rahasia, serta audit browser lintas perangkat (Desktop Light/Dark Mode `1440x900`, Tablet `768x1024`, HP `390x844` termasuk kompatibilitas modal `<dialog>` di Safari iOS, verifikasi *ScrollTrigger*, dan pemeriksaan aset WebP/SVG/ICO/PNG).
