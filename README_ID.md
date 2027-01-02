# Ruza-Lang (`v0.10.17`)

🌐 **Bahasa:** [English (`README.md`)](README.md) | **Bahasa Indonesia**

[![Build & Release](https://github.com/notnedar/ruza-lang/actions/workflows/release.yml/badge.svg)](https://github.com/notnedar/ruza-lang/actions/workflows/release.yml) [![Security Checks](https://github.com/notnedar/ruza-lang/actions/workflows/security.yml/badge.svg)](https://github.com/notnedar/ruza-lang/actions/workflows/security.yml) [![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/notnedar/ruza-lang/badge)](https://scorecard.dev/viewer/?uri=github.com/notnedar/ruza-lang)

> [!IMPORTANT]
> **Sudah Dites & Jalan di Dalam Game (PC & Android) · Proyek Edukasi Vibe-Coded**
> - Sudah **dites langsung dan berjalan normal di dalam game** pada klien PC maupun Android (APK standalone & PC/ADB).
> - Ini adalah **proyek edukasi vibe-coded** — update besar atau hotfix game di masa depan tetap bisa saja menimbulkan quirk atau perubahan struktur. Selalu simpan backup otomatis (`_ENPatchBackup\` / backup lokal APK) dan gunakan dengan risiko masing-masing.
> - **Soal badge OpenSSF Scorecard:** Seluruh cek keamanan inti (`SAST/CodeQL`, `Token-Permissions`, `Pinned-Dependencies`, `Dangerous-Workflow`, `Dependency-Update-Tool`, `Security-Policy`, `License`) bernilai **10/10** — skor agregat tertahan terutama karena kriteria proyek solo baru (umur repo < 90 hari, kontributor tunggal, commit langsung, dan warning dependensi transitif non-Windows). Klik badge atau baca [`SECURITY.md`](SECURITY.md) untuk detail lengkapnya.

Suite lokalisasi & asset-repacking edukasional dengan ukuran byte identik (**Bahasa Inggris**, **Bahasa Indonesia**, serta **Bring Your Own Custom Language Pack**) untuk **Windows PC** dan **Android** (tersedia **APK Android standalone tanpa PC** maupun lewat **PC-to-Android ADB**), lengkap dengan verifikasi SHA-256 dan rollback sekali klik.

> **Download binary resmi siap pakai:** ambil **`RuzaLangPatcher.exe`** (Windows PC) atau **`RuzaLangPatcher.apk`** (Android Standalone — 100% tanpa PC & tanpa root!) di halaman [Releases](https://github.com/notnedar/ruza-lang/releases).

---

## Yang Baru di `v0.10.17`

- **Audit & Konsolidasi Mendalam 7-Agent Seluruh Korpus (`21.733` Perbaikan String VStringPool & Static UI + `20` Cached News + `6` Builtin Startup):** Menjalankan swarm 7 agent paralel lintas seluruh `84.108` string, `46` halaman Cached News, dan `113` string startup `StaticPackage`:
  - **Kibo, World Boss, Eggs, Saddles & Factors (`13.581` rule hit):** Menyelaraskan `42` Kibo showcase resmi + `165` Kibo HideoutGacha + `25` World Boss (`Uru`/`Serigala Agung Uru`, `Gadu`, `Rubygrub`, `Doolu`, `Jadefox`, `Scareclaw`, `Treef`, `Leafox`, `Leaf`, `Sheepuff`, `Phantomfly`, `Downybrinny`, `Mokoon`, `Krisha`, `Mellowmy`, `Royray`, `Seacliff`, `Menghua Ninetails`), ke-`6` taksonomi Kibo (`100%`), `48` Pelana, Telur, dan `71` Faktor Kibo (`Biasa`/`Unggul`/`Luar Biasa`).
  - **Karakter, NPC, Ras & Lokasi (`4.228` rule hit):** Menyeragamkan `Lirika` (`215`), `Wingfolk` (`566`), `Dragonkin` (`128`), `Furrian`, `Aeolian` (`169`), `Yekuu` (`102`), `Chiruru`, `Shalle`, `Uni`, `Paipai`, `Xiaoyu` (bereskan `84+` baris `Koby`), `Sunya` (bereskan `14` baris klimaks `Kibo`), `Lembah Tunas` (`382/382`), `Karang Pelindung Angin` (`153/153`), `Kapal Udara` (`248/248`), `Danau Melt` (hapus `24x` `Danau Danau Melt`), `Guild Petualang` (`146/146`), dan `70` wilayah/lokasi.
  - **Combat, Item, Homestead, Masakan & Sapu Bersih Bug Struktural (`2.314` rule hit + `153` Dialog Tergeser/Hilang):** Memulihkan **`66` dialog hidup ID** yang sempat terisi `[Tidak Digunakan]` (`1532625..1532713`), **`47` dialog EN tergeser/halusinasi** (`1550716..1550790`), `3` kebocoran catatan LLM, `16` karakter asing non-Latin (Thai/Persia/Sirilik/Devanagari/Korea/Polandia/Portugis), `12/12` tag mismatch, `20/20` ejaan British→US, `71` skill Kibo EN yang elemennya hilang, bentrok mata uang `Astral Rainbow` vs `Astral Gem`, `143` aksesoris HideoutGacha, `34` pasangan Soul Essence, `508/508` baris buff makanan, serta `20` Cached News + `6` string startup Builtin.
- **Glosarium `206` Istilah (`99,0%` EN / `98,2%` ID) & Paritas 13 Revisi:** Memperluas **[`GLOSSARY.md`](GLOSSARY.md)** menjadi **`206` istilah kanonis di `12` kategori (`41.325` kemunculan · konsistensi tertimbang `99,0%` EN / `98,2%` ID)**, me-repack seluruh `8` payload terdampak (`vstring`, `static_ui`, `news`, `builtin`) dengan delta tepat `0 B`, bump APK Android (`versionCode = 1017`), serta memverifikasi paritas SHA-256 bit-identik Rust ↔ Kotlin di seluruh **`13` revisi historis**.

> Mau lihat riwayat lengkap tiap versi & detail teknis per bundle? Cek **[Changelog Teknis ↓](#changelog-teknis)** di bagian paling bawah.

---

## Preview & Demo Pemakaian

### Showcase Gambar UI Terjemahan (`EN & ID · 185 Tekstur di 45 Bundle PC`)

![Showcase Gambar UI Terjemahan](docs/sample-ui-images.jpg)

### APK Android Standalone (`RuzaLangPatcher.apk`)

| HP Portrait (Utama) | HP Portrait (Paket & Sinkron) |
| :---: | :---: |
| ![Android APK Home](docs/screenshot-apk-home.png) | ![Android APK Files](docs/screenshot-apk-files.png) |

### Demo Pemakaian Desktop (`EN` ↔ `ID` + Progres Rewrite)

![Ruza-Lang Usage Demo](docs/usage.webp)

### Latar Langit Launcher Dinamis (`Auto · Pagi · Siang · Sore · Malam`)

![Latar Langit Launcher Dinamis](docs/launcher-sky-4x.jpg)

### Tampilan Antarmuka Desktop

| English (`EN`) | Bahasa Indonesia (`ID`) |
| :---: | :---: |
| ![English UI](docs/screenshot-en.png) | ![Indonesian UI](docs/screenshot-id.png) |

![Android ADB Tab](docs/screenshot-android.png)

### Contoh Tampilan di Dalam Game (`EN`) — Font Bawaan vs. Compact Font (PC Only)

| Font Bawaan (Default) | Compact Font (`Barlow Semi Condensed` · PC Only) |
| :---: | :---: |
| ![Menu Karakter — Font Bawaan](docs/sample-ingame-character.jpg) | ![Menu Karakter — Compact Font](docs/sample-ingame-character-barlow.jpg) |
| ![Menu Pengaturan — Font Bawaan](docs/sample-ingame-en.jpg) | ![Menu Pengaturan — Compact Font](docs/sample-ingame-settings-barlow.jpg) |
| ![Catatan Perjalanan Bintang — Font Bawaan](docs/sample-ingame-journey.jpg) | ![Catatan Perjalanan Bintang — Compact Font](docs/sample-ingame-journey-barlow.jpg) |

---

## Fitur Utama

- **Ganti Bahasa Instan (`EN` / `ID`):** Pilih **English** atau **Bahasa Indonesia** langsung di dalam aplikasi (Windows & Android) — mengubah bahasa antarmuka aplikasi sekaligus bahasa patch target.
- **Pipeline 4-Store PC (`84.579` string):**
  - `VStringPool` — `80.973` string (dialog, quest, skill, item, pengaturan — dicocokkan lewat content-hash anti-hotfix)
  - `Static UI KeyConfig` — `3.135` string (tombol prefab, tab, header, notifikasi — dideteksi dinamis)
  - `StaticPackage CSV` — `113` string (pesan boot & updater)
  - `resources.assets` — `358` string (fallback startup & SDK UI)
- **Gambar UI Terjemahan Bilingual (`185` tekstur masing-masing `EN` & `ID` · Opsional Khusus PC):** Repacking tekstur BC7/DXT5/DXT1/RGBA32 dengan ukuran identik `0 B` delta di `45` bundle PC terdaftar untuk logo event, teks status combat, banner gacha, judul chapter, dan atlas UI — bisa dinyalakan/dimatikan kapan saja dengan rollback JP otomatis.
- **Pipeline 2-Bundle Android (`84.108` string · cakupan `99,4%`):** `VStringPool` (`80.973`) + `Static UI KeyConfig` (`3.135`) + Cache Berita Android (`EN` / `ID`) — tanpa root, tanpa re-sign APK game, dan sinkron otomatis terhadap hotfix.
- **Tombol Translate News (`EN` / `ID`):** Menerjemahkan halaman HTML pengumuman in-game yang tersimpan di cache (`46` halaman di `HTTPCache` + `Library v3`), ikut kembali ke asli saat Rollback.
- **Process Guard Aktif:** Mendeteksi apakah game atau launcher sedang berjalan (PC & Android) lalu mengunci tombol patch, news, dan rollback sampai game ditutup penuh.
- **Rollback Sekali Klik:** Backup file asli otomatis disimpan sebelum patch pertama dan dapat dikembalikan ke Original JP kapan saja dengan verifikasi SHA-256.
- **Repacking Ukuran Byte Identik:** Menjaga ukuran file aset 100% sama persis menggunakan kompresi LZ4HC exact-size dan verifikasi round-trip.

---

## Cara Pakai

### Opsi A — HP Android Standalone (Tanpa Laptop, Tanpa Root!)
1. Pastikan download data tambahan di dalam game sudah selesai, lalu **tutup paksa (Force Stop) game sampai benar-benar berhenti**.
2. Download dan install **`RuzaLangPatcher.apk`** dari [Releases](https://github.com/notnedar/ruza-lang/releases).
3. **Berikan izin akses `Android/data` (Android 11–17, tanpa PC, tanpa root):**
   - **Disarankan — Shizuku via Wireless Debugging:**
     1. Install aplikasi resmi **[Shizuku](https://shizuku.rikka.app/download/)** (Play Store atau GitHub).
     2. Aktifkan **Opsi Pengembang → Wireless Debugging (Proses debug nirkabel)** di HP kamu (harus terhubung ke Wi-Fi).
     3. Buka Shizuku → ketuk **Pairing** → masukkan kode 6 digit di notifikasi → ketuk **Start** sampai muncul status **"Shizuku is running"**.
     4. Buka **Ruza-Lang** → ketuk **Atur Akses** → ketuk **Izinkan Shizuku** → pilih **Izinkan sepanjang waktu (Allow all the time)**.
   - **Alternatif — Pilih Folder (SAF) / Direct Storage:** Berjalan langsung di Android 8–12 atau emulator yang kompatibel tanpa Shizuku (100% non-root). *(Catatan: Android 13–17 memblokir SAF dari folder `Android/data`, jadi gunakan Shizuku atau Opsi C di bawah.)*
   - **Tips Khusus HP Xiaomi / POCO / Redmi (HyperOS) & OPPO / Realme:** Jika Shizuku sudah jalan tapi Ruza-Lang masih menampilkan *Berikan Izin Akses Storage Dulu*:
     - **Xiaomi / POCO / Redmi (HyperOS):** Di *Opsi Pengembang*, wajib aktifkan **USB debugging (Security settings / Pengaturan keamanan)**. Lalu buka *Pengaturan → Aplikasi → Kelola aplikasi* untuk **Shizuku** dan **Ruza-Lang**: ubah **Baterai → Tanpa pembatasan (No restrictions)**, aktifkan **Autostart**, dan kunci **Shizuku** di Recent Apps agar tidak dimatikan HyperOS.
     - **OPPO / OnePlus / Realme:** Aktifkan **Nonaktifkan pemantauan izin (Disable permission monitoring)** di bagian bawah *Opsi Pengembang*.
4. Pilih **`EN`** (English) atau **`ID`** (Bahasa Indonesia) di bar atas (atau rail kiri pada mode tablet/landscape).
5. Ketuk **Pasang Patch (`EN` / `ID`)** — selesai dalam ~3 detik lengkap dengan backup lokal dan verifikasi SHA-256.
6. Ketuk **Rollback JP** kapan saja untuk mengembalikan file asli (termasuk cache Berita jika ada backup).

### Opsi B — Klien Windows PC
1. Pastikan game dan launcher sudah ditutup sepenuhnya.
2. Download dan jalankan **`RuzaLangPatcher.exe`** dari [Releases](https://github.com/notnedar/ruza-lang/releases).
3. Cek folder game yang terdeteksi otomatis di dock bawah (atau klik path / buka tab **Paket** untuk memilih folder instalasi game secara manual).
4. Pilih **`EN`** atau **`ID`** di pojok kiri bawah, lalu klik **Pasang Patch**.
5. *(Opsional)* Setelah membuka menu Berita/Pengumuman di dalam game minimal sekali, tutup game lalu klik **Translate News (`EN` / `ID`)**.
6. Klik **Rollback JP** kapan saja untuk kembali ke bahasa Jepang asli.

### Opsi C — Patch HP Android dari PC Windows (ADB: USB / Wi-Fi / Emulator)
Cocok untuk HP Android apa pun (termasuk jika HyperOS memblokir Shizuku) atau emulator Android di PC (BlueStacks, LDPlayer, MuMu, MEmu, Nox):
1. Selesaikan download data in-game dan **tutup game sepenuhnya** di Android.
2. Aktifkan **USB Debugging** (atau **Wireless Debugging** / pengaturan ADB emulator), lalu hubungkan ke PC.
3. Buka `RuzaLangPatcher.exe`, ubah toggle di dock bawah ke **Android** (atau klik tombol **Panduan ADB `?`** untuk panduan lengkap & konek Wi-Fi `IP:Port`), pilih **`EN`** atau **`ID`**, lalu klik **Pasang Patch**.

### Opsi D — Bawa Paket Bahasa Sendiri (BYOL) & Kontribusi Bahasa
Mau main pakai bahasa lain (Spanyol, Portugis, Prancis, Vietnam, Thailand, Rusia, bahasa daerah, atau ubah istilah sendiri), atau mau bantu perbaiki terjemahan `EN` / `ID`?
- **Suruh AI Agent / Gemini / ChatGPT yang Kerjain:** Kita hidup di zaman LLM udah jago banget buat ini — **pakai aja.** Enggak perlu nyiksa diri menerjemahkan 79.000 baris manual di Notepad; tinggal kasih link repo ini (`https://github.com/notnedar/ruza-lang`) ke AI agent, **Gemini**, atau **ChatGPT** pakai prompt copy-paste di **[`CONTRIBUTING.md`](CONTRIBUTING.md)**, lalu validasi hasilnya pakai `node tools/validate-pack.mjs`.
- **Langsung Pasang 1 Klik (PC & Android):** Buka **Paket → Paket Bahasa Kustom → Muat JSON** di **Windows PC** maupun **APK Android**, lalu klik **Pasang Patch (`<KODE>`)**! Satu file `.json` otomatis jalan di PC dan Android (atur `"base": "en"`, `"id"`, atau `"jp"` untuk string yang belum diterjemahkan).
- **Ikut Kontribusi:** Kirim Pull Request untuk perbaikan `EN`/`ID` atau paket bahasa komunitas — baca detail lengkapnya di **[`CONTRIBUTING.md`](CONTRIBUTING.md)**.

---

## Indeks Glosarium, Kosakata & Konsistensi Istilah

Untuk memastikan istilah tetap konsisten di skill, item, tombol UI, statistik, elemen, dan dialog (misalnya `アイテム` konsisten memakai **`Item`** di UI maupun teks quest/toko, dan `ファイアボール` konsisten memakai **`Fireball`** / **`Bola Api`** baik di judul skill maupun deskripsi skill), seluruh **`84.108` string trilingual** (`80.973` `VStringPool` + `3.135` `Static UI KeyConfig`) telah diindeks dan diaudit langsung dari file kamus mentah.

- **Tabel Glosarium & Kosakata Lengkap:** **[`GLOSSARY.md`](GLOSSARY.md)** (`206` istilah inti di `12` kategori · `41.325` kemunculan lintas korpus · konsistensi tertimbang **`99,0%` EN** / **`98,2%` ID**, plus kosakata tombol UI berulang & contoh raw string JP/EN/ID lengkap dengan ID-nya)
- **Raw Data JSON:** **[`patches/glossary-index.json`](patches/glossary-index.json)** (bisa diverifikasi ulang kapan saja lewat `node tools/index-glossary.mjs --verify`)

---

## Struktur Repositori

- `src/` — Aplikasi launcher desktop Windows & antarmuka frameless WebView2 (`src/ui/index.html`, `src/ui/hero.webp`)
- `android/` — Proyek APK Android universal standalone (Kotlin + Shizuku AIDL + WebView responsif HP & tablet)
- `resources/` — Payload lokalisasi terkompresi bersama (`EN` + `ID`, dipakai bersama oleh build PC dan Android)
- `patches/` — Kamus terjemahan JSON yang mudah dibaca dan diedit (`EN` + `ID`) serta [`glossary-index.json`](patches/glossary-index.json)
- `tools/` — Skrip Node.js untuk packing payload, validasi paket bahasa, riset repacking aset, dan indexing glosarium (`tools/index-glossary.mjs`)
- [`GLOSSARY.md`](GLOSSARY.md) — Tabel lengkap glosarium terindeks dan contoh raw string trilingual

---

## Keamanan, Transparansi Build & Verifikasi

Semua binary resmi (`RuzaLangPatcher.exe` dan `RuzaLangPatcher.apk`) dikompilasi langsung di server **GitHub Actions** (`windows-latest` & `ubuntu-latest`) dari source code publik di repositori ini lewat [`.github/workflows/release.yml`](.github/workflows/release.yml), dipindai dengan **ClamAV**, dirilis bersama `SHA256SUMS.txt` + tautan **VirusTotal**, dan ditandatangani dengan **GitHub Artifact Build Provenance Attestation**.

- **Patching 100% Offline & Tanpa Telemetri:** Satu-satunya akses internet hanyalah cek update opsional ke GitHub Releases dengan allowlist HTTPS ketat (`github.com` / `api.github.com` / `objects.githubusercontent.com` / `release-assets.githubusercontent.com`).
- **Tanpa Admin/UAC, Tanpa Root, Tanpa Injeksi:** Tidak meminta izin Administrator maupun root, tidak memasang driver/service, dan tidak menyuntikkan DLL atau menyentuh memori proses game.
- **Audit Keamanan CI Otomatis:** Dilengkapi **GitHub CodeQL**, **Dependabot**, **audit celah dependensi**, **OpenSSF Scorecard**, serta verifikasi integritas payload otomatis ([`.github/workflows/security.yml`](.github/workflows/security.yml)). Baca detail lengkap (termasuk izin APK Android & penjelasan Windows SmartScreen) di [`SECURITY.md`](SECURITY.md).

Verifikasi keaslian binary dan seluruh payload secara lokal:

```bash
# 1. Verifikasi bukti build kriptografis dari GitHub Actions
gh attestation verify RuzaLangPatcher.exe --owner notnedar
gh attestation verify RuzaLangPatcher.apk --owner notnedar

# 2. Audit seluruh payload terkompresi di resources/ terhadap kamus JSON terbuka & font OFL
node tools/verify-resources.mjs
```

---

## Build dari Source Code

### Executable Windows PC
Membutuhkan Windows 10/11 (x64), MSVC build tools, dan Edge WebView2 Runtime:

```powershell
cargo build --release
```

Output: `target\release\RuzaLangPatcher.exe`

### APK Android Standalone
Membutuhkan JDK 17 dan Android SDK (Platform 36):

```bash
cd android
./gradlew testDebugUnitTest assembleRelease
```

Output: `android/app/build/outputs/apk/release/app-release.apk`

---

## Changelog Teknis

<details>
<summary><b>Lihat riwayat versi lengkap &amp; detail teknis (<code>v0.7.0</code> – <code>v0.10.17</code>)</b></summary>

- **`v0.10.17`:** Audit mendalam 7-agent & konsolidasi seluruh `84.108` string (`9.832` EN + `11.587` ID `VStringPool`, `137` EN + `177` ID `Static UI` = `21.733` perbaikan teks, ditambah `13` EN + `20` ID halaman Cached News dan `2` EN + `4` ID string startup `StaticPackage`). Menyelaraskan `42` Kibo showcase + `165` Kibo HideoutGacha + `25` World Boss (`Uru`/`Serigala Agung Uru`, `Gadu`, `Rubygrub`, `Doolu`, `Jadefox`, `Scareclaw`, `Treef`, `Leafox`, `Leaf`, `Sheepuff`, `Phantomfly`, `Krisha`, `Mellowmy`, `Royray`, `Seacliff`, `Menghua Ninetails`), `6` taksonomi Kibo (`100%`), `48` Pelana, Telur, `71` Faktor, `70` wilayah/lokasi (`Lembah Tunas` `382/382`, `Karang Pelindung Angin` `153/153`, `Kapal Udara` `248/248`, `Danau Melt`, `Guild Petualang`), `55` karakter/NPC/ras (`Lirika`, `Wingfolk`, `Dragonkin`, `Aeolian`, `Yekuu`, `Xiaoyu` `84+` perbaikan `Koby`, `Sunya` `14` perbaikan `Kibo`), combat/skill/elemen (`71` skill Kibo EN hilang elemen, `Starvein`/`Star Sense`/`Konstelasi`/`Penaklukan Krisis` → `99–100%`), `143` aksesoris, `34` pasangan Soul Essence, perbaikan bentrok mata uang `Astral Rainbow` vs `Astral Gem`, `508/508` baris buff makanan, serta fasilitas Homestead. Memulihkan `66` dialog hidup ID yang terisi `[Tidak Digunakan]` (`1532625..1532713`), `47` dialog EN tergeser/halusinasi (`1550716..1550790`), `3` kebocoran catatan LLM, `16` karakter asing non-Latin, `12/12` tag mismatch, `20/20` ejaan British→US, serta `24x` typo ganda `Danau Danau Melt`. Memperluas `GLOSSARY.md` menjadi `206` istilah kanonis di `12` kategori (`41.325` kemunculan · `99,0%` EN / `98,2%` ID), me-repack seluruh `8` payload dengan delta tepat `0 B`, bump APK Android (`versionCode = 1017`), dan memverifikasi paritas SHA-256 bit-identik Rust ↔ Kotlin di seluruh `13` revisi historis.

- **`v0.10.16`:** Konsolidasi terminologi komunitas menyeluruh di seluruh `84.108` string (`3.523` EN + `4.151` ID `VStringPool`, `84` EN + `87` ID `Static UI`, dan `16` halaman Cached News) selaras dengan **HideoutGacha**, **EOG.GG**, **Ennead**, **AzuProHub**, serta nama resmi publisher — menyeragamkan seluruh `14` tanaman, benih, kain & material Homestead (`Moonflax` / `Moonflax Cloth` / `Rami Bulan`, `Cloudcotton` / `Kapas Awan`, `Goldwheat`, `Bountiful Corn`, `Crispheart Redroot`, `Crescent Yam`, `Wolf Pepper`, `Red Tomato`, `Sugarheart Cabbage`, `Paipai`, `Waterspirit Melon`, `Goldsand Pumpkin`, `Dust Stone`, `Hard Rock`, `Softwood`/`Hardwood`, `Windcopper`/`Glinttin`/`Mirroriron`/`Voidiron`/`Flashnitre`/`Starglow Ore`, `Bronze Ingot`, `Spinning Wheel` / `Roda Pemintal`), combat & sistem inti (`Soul Essence`, `Starbless`, `Heavy Attack`, `Starcall/Stardecree/Starlink Art`, `Kibo Art`, `Overlimit DMG/Power/CRIT Rate`, `Stance Break Efficiency`, `Starflow Crystal`, `Starlink Card`, `Sigil`, `Factor`, `Ascension`, `Sacred Tree Wedge`), `20+` bangunan Homestead, `46` masakan (5 tingkat kualitas + `410` baris buff), `13+` nama karakter yang tertukar, serta `21+` nama Kibo & bos resmi. Memperbaiki `15` string ID korup berpotongan JSON `id_text`, `30` escape mentah `\xB7` di `Static UI`, baris dialog yang tergeser, dan typo tersisa; memperluas `GLOSSARY.md` / `glossary-index.json` menjadi `175` istilah kanonis di `12` kategori (`38.058` kemunculan · `96,5%` EN / `93,7%` ID); me-repack seluruh `6` payload dengan delta tepat `0 B`; bump APK Android (`versionCode = 1016`); serta memverifikasi paritas SHA-256 bit-identik Rust ↔ Kotlin di seluruh `13` revisi historis.

- **`v0.10.15`:** Update klien `r36941668` (`x9b7yzhh5iiwkv5v6y2cpq.r` `VStringPool`, `1.696.005` entri, `0` ubahan tengah, `+4` string JP aktif baru `#1696001`–`#1696004` untuk notifikasi Pra-Unduh Ver. 1.1 & hadiah ★5 Pilihan; `Static UI KeyConfig` tidak berubah; `+5` pengumuman Cached News resmi baru → `46` halaman di `news_{en,id}.bin.gz` mencakup catatan lengkap Maintenance & Penyeimbangan Ver. 1.1 5 Jan, Surat Tim Pengembang Tahun Baru berhadiah ★5 pilihan `Undangan Rekan Perjalanan - Kilau Bintang`, event login *Kisah Malam Penyambut Berkah*, Update Data 29 Des, dan info layanan Tahun Baru; `42` bundle `default_package` diaudit dengan `0` banner UI JP baru). Mendaftarkan bundle UI Kultivasi relokasi `owotfw8k5eldf7b2egka.r` di `PC_UI_IMAGE_SPECS` (total `45` bundle PC terdaftar, `185` tekstur EN/ID dengan delta tepat `0 B`), sinkronisasi `EXPECTED_RES_REVISION = "36941668"`, menaikkan total terverifikasi menjadi `80.973` `VStringPool` / `84.579` PC / `84.108` Android (`147` istilah glosarium, `35.993` kemunculan), bump APK Android (`versionCode = 1015`), serta verifikasi paritas SHA-256 bit-identik Rust ↔ Kotlin di seluruh `13` revisi historis.

- **`v0.10.14`:** Update klien `r36345835` (`c3rqbbhyn3opcm5hhykd0q.r` `VStringPool`, `1.695.978` entri, `0` ubahan tengah, `+7` string JP aktif baru `#1695969`–`#1695974` & `#1695976` untuk preview Ver. 1.1 *Perjalanan Baru* / *Adventures Ahead*; `Static UI KeyConfig` tidak berubah; `+3` pengumuman Cached News baru → `41` halaman di `news_{en,id}.bin.gz`; `75` bundle `default_package` diaudit). Menerjemahkan kedua banner baru Preview Ver. 1.1 di `ybizsajhbzee2nq8x5niw.r` (`tex_gameevents_preview01_charaname` *丁香* → *Dingxiang* `#8273`, `tex_gameevents_preview01_tltle` *新たな旅路* → *Perjalanan Baru* / *Adventures Ahead* `#8274`), menaikkan `ui_images_{en,id}.bin.gz` menjadi `185` tekstur (`244/244` sub-bundle terverifikasi dengan delta tepat `0 B`). Mendaftarkan `3` bundle PC baru/relokasi `r36345835` (`ybizsajhbzee2nq8x5niw.r`, `axxoz4cxbdeldy4d5l1fq.r`, `umhifbjegqjd6kqf8vyxua.r`; total `44` bundle PC terdaftar), sinkronisasi `EXPECTED_RES_REVISION = "36345835"`, menaikkan total terverifikasi menjadi `80.969` `VStringPool` / `84.575` PC / `84.104` Android (`147` istilah glosarium, `35.993` kemunculan), bump APK Android (`versionCode = 1014`), serta verifikasi paritas SHA-256 bit-identik Rust ↔ Kotlin di seluruh `12` revisi historis.

- **`v0.10.13`:** Update klien `r36073714` (`vloposkmugjanwktsvtwa.r` `VStringPool`, `1.695.888` entri, `0` ubahan tengah, `+35` string JP aktif baru `#1695853`–`#1695887` + penyelarasan EN `#1691982`; `tn6gmjhd75nmmsa0ib5exa.r` `Static UI KeyConfig`, `off=420062`, `size=82990`: `10` kunci JP diperbarui diterjemahkan EN/ID; `+8` pengumuman Cached News baru → `38` halaman di `news_{en,id}.bin.gz`; `72` bundle `default_package` diaudit). Menerjemahkan judul event 3 hari baru `tex_attendance2d_3day_350003_text_01` (*迎福の宵語り* → *Kisah Malam Berkah* / *Fortune's Eve Tales* `#8269`) dan memperbarui ke-`3` SpriteAtlas yang berubah hash (`HomeProduct-42d7d5dd` `#8270`, `MainCity-b4ab9041` `#8271`, `Common-f16215bc` `#8272`), menaikkan `ui_images_{en,id}.bin.gz` menjadi `183` tekstur (`242/242` sub-bundle terverifikasi dengan delta tepat `0 B`). Mendaftarkan `6` bundle PC baru/relokasi `r36073714` (`tn6gmjhd75nmmsa0ib5exa.r`, `jilibz9vxifkvnxlt7zala.r`, `ui91u0vmgmha1xh9mzylw.r`, `rzrw053jvbyjafdm5udybg.r`, `j7ywacu4kr7pbeoipe4xg.r`, `rcht05l8lypcpapmdzoh4q.r`; total `41` bundle PC terdaftar), sinkronisasi `EXPECTED_RES_REVISION = "36073714"`, menaikkan total terverifikasi menjadi `80.962` `VStringPool` / `84.568` PC / `84.097` Android (`147` istilah glosarium, `35.991` kemunculan), bump APK Android (`versionCode = 1013`), serta verifikasi paritas SHA-256 bit-identik Rust ↔ Kotlin di seluruh `11` revisi historis.

- **`v0.10.12`:** Update klien `r35620693` (`futodiwdymk1u5kszj6w.r` `VStringPool`, `1.695.781` entri, `0` ubahan tengah, `+4` UUID internal di ekor `#1695777`–`#1695780`, `0` string JP baru; `sftfl1t09wdbld0ftsz5eq.r` `table_data.bytes`: `21` byte angka/ID berubah, `0` string JP baru; `Static UI KeyConfig`, `StaticPackage`, `resources.assets`, dan `30` halaman Cached News tidak berubah; `73` bundle `default_package` / `931` Texture2D dipindai dengan `0` grafis UI JP baru). Mendaftarkan hash SHA-256 asli/terpatch `futodiwdymk1u5kszj6w.r`, sinkronisasi `EXPECTED_RES_REVISION = "35620693"`, mendaftarkan `2` bundle UI Kultivasi relokasi di `PC_UI_IMAGE_SPECS` (`mqkebdtyzkgjscgwc3rhka.r` menggantikan `lhj2ipjcrxigsn1vjfrgng.r` & `zr75k3hncyt5gaqtyt3w.r` menggantikan `rj33ghqrzprt095o8qu58w.r`; `179` tekstur EN/ID di `35` bundle PC terdaftar dengan delta tepat `0 B`), bump APK Android (`versionCode = 1012`), serta verifikasi paritas SHA-256 bit-identik Rust ↔ Kotlin di seluruh `10` revisi historis.

- **`v0.10.11`:** Update hotfix klien `r35381908` / `r3538223` (`0release_raw_base_package_35381908.bytes` / `0release_default_package_3538223.bytes`: `VStringPool`, `table_data.bytes`, `Static UI KeyConfig`, `StaticPackage`, dan `resources.assets` tidak berubah; `43` bundle `default_package` / `859` Texture2D dipindai dengan `0` grafis UI JP baru). Mendaftarkan bundle UI Kultivasi relokasi `lhj2ipjcrxigsn1vjfrgng.r` di `PC_UI_IMAGE_SPECS` (menggantikan `bp3a6oozlibqzuxba8g.r`, menjaga `tex_cul104001_main_word_01` & `tex_cul101010_startpage01_hz_yuanqi`; `179` tekstur EN/ID di `33` bundle PC terdaftar dengan delta tepat `0 B`), sinkronisasi `EXPECTED_RES_REVISION = "35381908"`, menerjemahkan `+10` pengumuman resmi Cached News baru (`news_en.bin.gz` / `news_id.bin.gz`: `20` → `30` halaman mencakup banner Minamoto Chiyo, Surat Tim Pengembang roadmap `Ver.1.1`, Perbaikan Skill & Kompensasi, Pengintai Kibo, Kartu Profil, dan catatan update 30 Nov – 9 Des), serta bump APK Android (`versionCode = 1011`).

- **`v0.10.10`:** Update konten besar klien `r35107087` / `r3510740` (`ncyzlg8lnuikgnj4o9zwtw.r`, `1.695.777` entri, `0` ubahan tengah; `Static UI KeyConfig` tetap) + audit forensik penuh `table_data.bytes` (`361` tabel `jp`) + cross-check database komunitas **HideoutGacha** + sapu bersih akhir grafis UI aktif. Menerjemahkan `+3.955` string aktif baru `r35107087` `EN`/`ID` (cerita & event Kultivasi Minamoto Chiyo, skin & kereta luncur Natal, grade karakter, skill, achievement, item) dan menyelamatkan ke-`43` string JP *CN-interned* (`#652757 演奏家` → `Performer`/`Pemusik`, `#669737 岩甲` → `Rock Plating`/`Lapisan Batu`, `#669804 幽火` → `Ghostfire`, `#1036322 鬼火` → `Oni Fire`/`Api Oni` + penyelarasan `9` deskripsi skill `Oni Fire`/`Ghostfire`, `#1024432 爆裂火球` → `Bursting Fireball`, `#1032214 投石` → `Stone Throw`, `#1032657 落石` → `Falling Rock`, `#1035888 暗星` → `Darkstar`, `#1048042 音波` → `Sound Wave`, `#932999 星臨者` → `Starborn`, `#668792 物理防御` → `Physical DEF`/`DEF Fisik`, `#986691 辰王朝` → `Chen Dynasty`/`Dinasti Chen`, `#956050 白英石` → `White Quartz`, `#669802 心眼` → `Mind's Eye`, `#1073857 禁呪` → `Forbidden Spell`, ward elemen `耐火..耐光`, `防御弱化`, `反震`, gen `pet_dna`, serta hari `一/二/三`) + `#1658194` dan memperbaiki `5` string nama hari Indonesia (`#1559968..1559972`), menaikkan total teks terverifikasi menjadi `80.927` `VStringPool` / `84.533` PC / `84.062` Android (`0` string teks JP aktif tersisa; `147` istilah glosarium, `35.968` kemunculan, `95,8%` EN / `92,5%` ID). Menerjemahkan `7` grafis UI JP aktif terakhir (`BSBattle` `#0266`/`#6158`, `MultiCoopTask` `#7100`/`#1678`, `StarLevel` `#1662`, `4` VFX hover Kultivasi `DXT1/BC1` `#0097`–`#0100`), mendaftarkan bundle UI `r3510740` baru (`6pf3lsgguo3afs5wpexj2a.r` `HomeProduct` & `w8ovnhnfqac4q9sf64o89a.r` `BSBattle`; `179` tekstur EN/ID di `32` bundle PC, tepat `0 B` delta), sinkronisasi `EXPECTED_RES_REVISION = "35107087"`, bump APK Android (`versionCode = 1010`), dan verifikasi paritas SHA-256 bit-identik Rust ↔ Kotlin di seluruh `9` revisi historis.

- **`v0.10.9`:** Sapu bersih bilingual atlas UI Kultivasi, `Common` & `MainCity` (`27` slot UI di `9` tekstur): menerjemahkan ke-`13` label `Scenario_Cul104001` Chiyo (`#0363`/`#7110`: `DESTINY`/`TAKDIR`, `GOOD FRIEND`/`SAHABAT`, `DEPARTURE`/`BERANGKAT`, `STREET SHOW`/`PENTAS`, `TRIAL`/`UJIAN`, `JOURNEY ENDED`/`PERJALANAN SELESAI`, `MEMORIES`/`KENANGAN`, `SCORE`/`SKOR`, `NEW`/`BARU`, `LEFT`/`SISA`, `SORTIE 1–3`/`MISI 1–3`), sisa `5` label `Scenario` Terara (`#7349`/`#5288`: `BLOSSOM BOND`/`IKATAN BUNGA`, `MUNCH`/`NYAM!`, `TRIAL 1–3`/`UJIAN 1–3`), judul awal mandiri (`bp3a6oozlibqzuxba8g.r` `#7079`/`#7080`: `DEPARTURE`/`BERANGKAT`, `ORIGINS`/`FIRASAT`), ke-`5` lencana `Common` (`#0267`/`#6159`: `OBTAINED!`/`DIPEROLEH!`, `TRIAL`/`COBA`, `RARE`/`LANGKA`, `EPIC`/`EPIK`, `LEGEND`/`LEGENDA`), serta kedua label `MainCity` (`#7099`/`#1677`: `ADVENTURE MAP`/`PETA PETUALANGAN`, `OBTAINED`/`DIPEROLEH`). Menaikkan `ui_images_{en,id}.bin.gz` menjadi `170` tekstur di `30` bundle PC (`252` sub-bundle / `278` slot, tepat `0 B` delta) serta bump APK Android (`versionCode = 1009`).

- **`v0.10.8`:** Memperbaiki pemotongan batas UV vertikal pada `TRAINING`/`LATIHAN` (`#2424` Terara & `#8186` Chiyo) dan `TRIAL`/`UJIAN` (`#2423` & `#8185`) dengan tipografi vertikal proporsional baru tepat di dalam batas UV asli JP. Menambahkan terjemahan `10` label SpriteAtlas `Scenario` Terara pada `#7349` (`waqs7vmxzht4xiobwlcyw.r`) & `#5288` (`8ju3gnhu2r6xexlriz5w.r`): `休憩` (`REST`/`REHAT`), `縁起` (`ORIGINS`/`FIRASAT`), `試練` (`TRIAL`/`UJIAN`), `邂逅` (`ENCOUNTER`/`PERTEMUAN`), `巡り合わせ` (`DESTINY`/`TAKDIR`), `遊歴終了` (`JOURNEY ENDED`/`PERJALANAN SELESAI`), `終・了` (`ENDED`/`SELESAI`), `確・定` (`CONFIRM`/`KONFIRMASI`), `得点` (`SCORE`/`SKOR`), dan `新` (`NEW`/`BARU`), menaikkan gambar UI PC bilingual menjadi `162` tekstur di `29` bundle PC (`245` sub-bundle / `270` slot, tepat `0 B` delta) serta bump APK Android (`versionCode = 1008`).

- **`v0.10.7`:** Update resource klien `r3421686` (`sz51p396fgnnjrwmhx9tyq.r` `VStringPool`, `1.668.120` entri, `0` ubahan tengah; `Static UI KeyConfig` tidak berubah) — menerjemahkan `+16` string ekor baru `EN`/`ID` (`#1668104`–`#1668119`: Pratinjau Observasi Chiyo 17 Des & dialog intro penantang/Grandmaster Maple Kibo Fight), menaikkan total terverifikasi menjadi `76.928` `VStringPool` / `80.534` PC / `80.063` Android (`147` istilah glosarium, `35.085` kemunculan, `95,8%` EN / `92,4%` ID). Menambahkan terjemahan SpriteAtlas `HomeScience` (`#7097` / `#1675`: `習得完了` & `习得成功` → `MASTERED` / `DIKUASAI`), menaikkan gambar UI PC bilingual menjadi `160` tekstur di `27` bundle (`243` sub-bundle / `268` slot, tepat `0 B` delta), bump APK Android (`versionCode = 1007`), dan verifikasi paritas SHA-256 bit-identik Rust ↔ Kotlin di seluruh `8` revisi historis.

- **`v0.10.6`:** Update resource klien `r3386147` (`2ehfsggkj5zn2ax4j3za.r` `VStringPool`, `1.668.079` entri, `0` ubahan tengah; `Static UI KeyConfig` `qdfevq5hs3qgubrgdwoyua.r` tidak berubah) — menerjemahkan `+562` string ekor baru `EN`/`ID` (`#1667517`–`#1668078`: event Latihan Teknik Balasan Chiyo, rekap chapter & quest cerita, telur Kibo baru & info penetasan, label UI), menaikkan total terverifikasi menjadi `76.912` `VStringPool` / `80.518` PC / `80.047` Android (`147` istilah glosarium, `35.084` kemunculan, `95,8%` EN / `92,4%` ID). Mendaftarkan bundle hotfix UI baru `rj33ghqrzprt095o8qu58w.r` di `PC_UI_IMAGE_SPECS` (`27` bundle / `241` sub-bundle / `266` slot), sinkronisasi `EXPECTED_RES_REVISION = "3386147"`, bump APK Android (`versionCode = 1006`), dan verifikasi paritas SHA-256 bit-identik Rust ↔ Kotlin di seluruh `7` revisi historis.

- **`v0.10.5`:** Menerapkan ronde review database komunitas 12 kategori (`1.689` ID unik: `1.595` `vstring_en`, `1.424` `vstring_id`, `34` `static_ui_en`, `36` `static_ui_id`) mencakup Kibo Codex/Factors (`207` EN / `161` ID), Skill Kibo & Karakter (`310` EN / `296` ID), Eggs & Saddles (`61` EN / `10` ID), Soul Essences (`142` EN / `134` ID), Accessories & Set/Efek (`85` EN / `98` ID), Combat Keywords & Buff (`199` EN / `159` ID), Food & Dishes (`305` EN / `305` ID), Fishing & Bacaan (`8` EN / `6` ID), Items (`172` EN / `174` ID), Homestead (`31` EN / `25` ID), Achievements (`75` EN / `56` ID), dan Static UI (`34` EN / `36` ID). Repack ulang `vstring_{en,id}.bin.gz` (`RZV2`, `76.350` entri) & `static_ui_{en,id}.bin.gz` (`3.135` entri) dengan delta tepat `0 B` dan paritas SHA-256 bit-identik Rust ↔ Kotlin terverifikasi di seluruh `6` revisi.

- **`v0.10.4`:** Menyelamatkan `21` string UI Jepang yang ter-intern di blok CN `VStringPool` (`id < 1.495.181`): label filter Equipment/Kibo (`#637676` `紫`, `#637680` `金`, `#650942` `火`, `#636364` `地`, `#636362` `木`, `#650946` `水`, `#636357` `雷`, `#650947` `光`) + `13` istilah UI terkait (`#1000602` `加工`, `#668666` `物理`, `#668668` `魔法`, `#704537` `小`, `#704539` `大`, `#857649` `武器`, `#854085` `表情`, `#886288` `特殊`, `#924270` `耐性`, `#637721` `免疫`, `#616992` `中毒`, `#1061566` `追加`, `#646334` `15秒`), menaikkan total menjadi `76.350` `VStringPool` / `79.956` PC / `79.485` Android. Menambahkan fallback Small-Span Slack Relocation deterministik (`<= 64` ID cocok) di Rust (`patch_engine.rs`) & Kotlin (`PatchEngine.kt`) dengan paritas SHA-256 bit-identik terverifikasi di semua `6` revisi.

- **`v0.10.3`:** Perombakan UI dock desktop — mengganti kotak `.dock-cta-card` yang sebelumnya melebihi tinggi dock (`99px` di dalam `96px`) dengan frosted-glass floating pill bar `#pcOptsFloat` (badge `PC` + `Gambar UI · ID`/`UI images · EN ?` + pemisah + `Compact font ?`, otomatis tersembunyi di mode Android dan aman dari drag window) di kanan-bawah `.hero-canvas`; merampingkan `--dock-h` menjadi `84px`, menyamakan tinggi tombol `Translate News` & `Pasang Patch` (`42px`), serta memperlebar `.path-strip` (`max-width: 264px`).

- **`v0.10.2`:** Penerapan penuh audit bilingual 80.113 entri di seluruh 5 store (`VStringPool`: `5.088` EN + `3.409` ID diperbarui; `Static UI`: `95` EN + `34` ID diperbarui; `Cached news` EN/ID; `PC SDK` `resources_diff.bin.gz`; `PC UI textures` EN/ID). Memperbaiki `183` dialog tergeser/hilang `<ruby>`, `248` EN / `295` ID escape rusak, angka/skala/bocoran elemen skill, tag `<color=#ffa200>`, batas SDK `2–16` & `Contact Support`, serta `5` tekstur/banner UI (`#5474` `LACERATION`/`LUKA ROBEK`, `#8158`/`#8161` `OUTFIT PICK!`/`KOSTUM PILIHAN`, `#0121` `D O N E`/`U S A I`, `#7098` penghapusan `NEXON`/Hangul). Menyeragamkan nama resmi publisher (karakter, `21` Kibo, `14` wilayah/faksi, `6` taksonomi Kibo), `49` label peta, dan istilah gameplay inti. Memperluas `glossary-index.json` & `GLOSSARY.md` dari `78` → `147` istilah kanonis (`98,0%` EN / `93,5%` ID) beserta sinkronisasi hash SHA-256 bit-identik Rust & Kotlin di semua `6` revisi.
- **`v0.10.1`:** Menambahkan popup konfirmasi fitur eksperimental bilingual (`EN` & `ID`) saat mencentang `Gambar UI · ID` / `UI images · EN` (Batal membatalkan centang; Aktifkan menyimpan preferensi; lepas centang langsung nonaktif), menyelaraskan teks tooltip `?`, dan meringkas dokumentasi serta catatan rilis.
- **`v0.10.0`:** Mempromosikan **Gambar UI Terjemahan Bilingual** (`ui_images_en.bin.gz` `15,60 MB`, `ui_images_id.bin.gz` `15,42 MB` — `144` PNG sumber → `158` tekstur `RZIMG2` BC7/DXT5/RGBA32 masing-masing di `26` bundle PC / `240` sub-bundle / `265` slot tekstur, `0 B` delta dengan backup `_ENPatchBackup\*.original` & `Rollback JP`) dari Kanal Test ke Stable. Mencakup teks status combat melayang (`#5474`), logo event/gacha/cerita (*Mengejar Senja*, *Pengintai Kibo*, *Nyanyian Perang Roh Tetua*, *Perjalanan Tunas*, *Giok Persik*, *Festival Roh*, *Pedang Berdering!*, *Hadiah Lautan Bintang*, *Catatan Dukun*, *Mitologi Sozanka*, *Legenda Serigala Agung*, *Berita Jalan Bulu Domba*, *Panduan Lumi*, *Quest Pendamping*), logo login *AZUR PROMILIA* (`#7098`), *Ikatan Naik!* / `Favorability`, badge lengkung *TINGKAT AKTIF* (`#0368`), kaligrafi Raising & angka kuas `0–5`, stempel `SpriteAtlas` (`PetGene`, `PetEvo`, `PlayerCardPage`, `EntrustTask`, `HomeDormitory`, `ActivityMain`, `Batas Usia`), dan potongan animasi intro event. Menambahkan pemilih kanal update `Stable` / `Test` (default `Stable`).
- **`v0.9.11`:** Dukungan update klien `r3330236` (`jyr8qxgmluy9lgtxnza8jw.r` `VStringPool`, `1.667.468` entri; `qdfevq5hs3qgubrgdwoyua.r` `Static UI KeyConfig`, `sub=83.011 B`) — `+148` string baru `EN`/`ID` (`76.329` `VStringPool` / `79.935` PC / `79.464` Android), sinkronisasi `EXPECTED_RES_REVISION`, dan uji paritas SHA-256 bit-identik Rust & Kotlin.
- **`v0.9.10`:** Otomatis Rollback JP sebelum patch ulang di PC, Android ADB, dan APK Android (termasuk Compact Font & penyegaran backup lama saat update klien).
- **`v0.9.9`:** Tambahan `4` pengumuman cache baru (total `20` halaman HTML di `HTTPCache` + `Library v3`) dengan pengaman backup inkremental.
- **`v0.9.8`:** Verifikasi & sinkronisasi hotfix klien `r3299062` (`2sgfgjqifruezn3teloqq.r`, `1.667.310` entri) beserta uji paritas SHA-256.
- **`v0.9.7`:** Latar langit launcher dinamis ikut jam sistem (`Pagi` `05–10`, `Siang` `11–15`, `Sore` `16–18`, `Malam` `19–04`, crossfade `0,75 dtk`, pemilih manual di **Paket**).
- **`v0.9.6`:** Standarisasi istilah (`1.200+` string: `Star Blessing`, `Equipment`, `Attunement`, pemisahan `Mounts`/`Tunggangan` vs `Vehicles`/`Kendaraan`, 9 Profesi Farm), `VStringPool` Slack Allocator untuk `元素` (`Elemental`/`Elemen`), dan sinkronisasi hotfix `r3283940` + pemulihan backup delta-update.
- **`v0.9.5`:** Tab navigasi `Shizuku` khusus di APK Android dengan indikator titik status live, tombol 1-ketuk Buka/Izinkan, FAQ, dan auto-refresh.
- **`v0.9.4`:** Tooltip `?` Compact Font (`EN` & `ID`), GitHub CodeQL, Dependabot, OpenSSF Scorecard, scan ClamAV otomatis, tautan VirusTotal, `SECURITY.md`, dan `node tools/verify-resources.mjs`.
- **`v0.9.3`:** Pembersihan `167` tag mentah `<size=NN%>` di `Static UI` & `VStringPool` (`EN`/`ID`) dan perbaikan label ganda.
- **`v0.9.2`:** Opsi `Compact font (PC Only)` (`Barlow Semi Condensed`, aman CJK, `0 B` delta) dan pembagian 2 baris tips loading screen.
- **`v0.9.1`:** Perbaikan tombol Gacha satu baris, polling `2 dtk` `UserService` Shizuku + panduan HyperOS/ColorOS, dan `README_ID.md`.
- **`v0.9.0`:** Engine Universal Anti-Hotfix — auto-discovery `.r` dinamis (`VStringPool` + Unity CAB `Static UI`), `RZV2` `FNV-1a64` dynamic span repacking, smart hotfix sync, dan `+2.125` string `r3273853`/`r3273851`.
- **`v0.8.1` / `v0.8.0` / `v0.7.x`:** Process-guard kunci tombol otomatis, Paket Bahasa Kustom (`BYOL` `.json` + `validate-pack.mjs`), pembenahan istilah timing combat (`Perfect Guard`/`Perfect Parry`/`Perfect Dodge`), `3.362` istilah glosarium resmi, dan APK Android `100%` non-root (Shizuku / SAF / Direct).

</details>

---

## Disclaimer

Repositori ini dibuat murni sebagai **proyek edukasi** untuk mempelajari serialisasi biner, kompresi aset, dan perkakas lokalisasi. Tidak ada aset berhak cipta atau file proprietary yang didistribusikan di sini.
