# Ruza-Lang (`v0.10.0`)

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

## Yang Baru di `v0.10.0`

- **Gambar UI Terjemahan Bilingual (`UI images · EN` / `Gambar UI · ID` · Opsional Khusus PC):** Resmi lulus dari Kanal Test ke rilis Stable! Mengganti **`158` tekstur UI Jepang** masing-masing untuk **Bahasa Inggris (`EN`)** (`ui_images_en.bin.gz`) dan **Bahasa Indonesia (`ID`)** (`ui_images_id.bin.gz`) di **`26` bundle PC** (`240` sub-bundle / `265` slot tekstur, ukuran byte identik `0 B` delta, backup otomatis `_ENPatchBackup\*.original` & **Rollback JP** bersih):
  - **Otomatis Ikut Pilihan Bahasa:** Centang **`Gambar UI · ID`** (atau **`UI images · EN`**) tepat di atas tombol **Pasang Patch** untuk otomatis memasang paket tekstur **Bahasa Indonesia** atau **Bahasa Inggris** sesuai bahasa patch yang dipilih (atau bahasa dasar paket kustom), lengkap dengan rollback JP otomatis saat berganti `EN ↔ ID` atau melepas centang.
  - **Cakupan Lengkap (`144` PNG Sumber → `158` Tekstur Masing-Masing):** Mencakup **teks status melayang saat combat** (`HINDAR`, `PROVOKASI`, `KEBAL`, `CD SINGKAT`, `ARMOR`, `BEKU`, `IMUN`, `RACUN`, `PERISAI`, `STUN`, `IKAT`, `PULIH`, `BERDARAH` + versi EN), seluruh logo event/gacha/cerita utama (*Mengejar Senja*, *Pengintai Kibo*, *Nyanyian Perang Roh Tetua*, *Perjalanan Tunas*, *Giok Persik / Semerbak Harum*, *Festival Roh*, *Pedang Berdering!*, *Hadiah Lautan Bintang*, *Catatan Dukun*, *Mitologi Sozanka*, *Legenda Serigala Agung*, *Berita Jalan Bulu Domba*, *Panduan Lumi*, *Quest Pendamping: Mimpi & Harta*), logo login *AZUR PROMILIA*, *Ikatan Naik!* / `Favorability`, badge melengkung *TINGKAT AKTIF*, judul kaligrafi vertikal & angka hari `0–5` mode Raising, stempel `SpriteAtlas` (`PetGene`, `PetEvo`, `PlayerCardPage`, `EntrustTask`, `HomeDormitory`, `ActivityMain`, `Batas Usia`), serta potongan animasi intro event.
  - **Selaras Istilah Resmi Bahasa Indonesia:** Seluruh logo event, popup combat, judul chapter, label SpriteAtlas, banner toast, dan stempel mengikuti terjemahan resmi dalam game (*Pengintai Kibo*, *Perjalanan Tunas*, *Catatan Perjalanan Bintang*, *Hadiah Lautan Bintang*, *Sisa Debu Jalan Surgawi*, *Nyanyian Perang Roh Tetua*, *Festival Roh*, *Giok Persik*, *Kantin Kibo*, *Mutasi Gen!*, *Ubah Skill!*, *Batas Usia*, dll.).
- **Pemilih Kanal Update Bawaan (`Stable` / `Test`):** Opsi kanal update di **Paket → Kanal Update** (default **Stable**) bagi pengguna yang ingin mencoba build pra-rilis eksperimental lebih awal.

## Yang Baru di `v0.9.11`

- **Dukungan Update Klien `r3330236` & `+148` Terjemahan Baru (`EN` & `ID` · `PC` & `Android`):** Sudah mengaudit update klien **`r3330236`** (`jyr8qxgmluy9lgtxnza8jw.r` `VStringPool`, `1.667.468` entri; `qdfevq5hs3qgubrgdwoyua.r` `Static UI KeyConfig`, `sub=83.011 B`), menerjemahkan seluruh **`148`** string Jepang terbaru ke bahasa Inggris dan Indonesia (`Dungeon Perlengkapan` / `Misi`, `Sinergi Gunblade`, `Cat Mistis`, `Dukungan Favorabilitas`, `Pass Berburu`, *Panduan Makan Abby*, dan dialog/quest baru — menaikkan cakupan total menjadi **`76.329` string `VStringPool`** / **`79.935` PC** / **`79.464` Android**), menyinkronkan `EXPECTED_RES_REVISION` ke **`r3330236`**, serta mendaftarkan hash SHA-256 original/`EN`/`ID` dan uji paritas bit-identik lintas Rust & Kotlin.
- **Otomatis Rollback JP Sebelum Re-Patch (`PC`, `Android ADB`, & `APK Android` · `v0.9.10`):** Klik **Pasang Patch** pada klien yang sudah ter-patch otomatis mengembalikan target ber-backup (beserta paket Compact Font di PC) ke **Original JP** lebih dulu sebelum memasang ulang patch, memperbaiki masalah Android/APK yang sebelumnya men-skip reinstall bila bahasa yang dipilih sudah terpasang, dan menyegarkan backup lama secara aman jika update game mengubah ukuran file.
- **Terjemahan 4 Pengumuman Baru & Pengaman Backup News Inkremental (`EN` & `ID` · `v0.9.9`):** Menambahkan terjemahan bilingual untuk 4 pengumuman terbaru (total `20` halaman berita — catatan patch 27–29 Nov, pengumuman apresiasi & status update, serta pemberitahuan Kartu Profil) dan memastikan pengumuman baru yang muncul belakangan di `HTTPCache` otomatis ikut ter-backup sebelum dipatch.
- **Verifikasi & Sinkronisasi Hotfix Klien `r3299062` (`PC` · `v0.9.8`):** Sudah mengaudit hotfix resource terbaru **`r3299062`** (`2sgfgjqifruezn3teloqq.r`, `1.667.310` entri `VStringPool`; +7 path internal audio/animasi di ekor pool terjaga utuh, nol string JP baru yang belum diterjemahkan), menyinkronkan revisi klien ke **`r3299062`**, serta menambahkan hash SHA-256 original/`EN`/`ID` dan uji paritas lintas platform.
- **Latar Langit Launcher Dinamis Ikut Jam Sistem (`PC` & `APK Android` · `v0.9.7`):** Otomatis berganti antara 4 lukisan pemandangan yang sejajar piksel sesuai jam sistem lokal — **Pagi** (`05:00–10:59`), **Siang** (`11:00–15:59`), **Sore** (`16:00–18:59`), dan **Malam** (`19:00–04:59`) — lengkap dengan transisi crossfade halus `0,75 dtk`, kontras scrim adaptif, sinkronisasi otomatis tiap 30 detik, serta pemilih **`Auto · Pagi · Siang · Sore · Malam`** di tab **Paket/Files** untuk preview atau mengunci suasana favorit kapan saja (ukuran aset super ringan cuma `+0,10 MB`).
- **Standarisasi Istilah Besar-besaran (`1.200+` String `EN` & `ID` · `v0.9.6`):**
  - **Tab Karakter & Sistem Progresi (`EN` & `ID`):** Menyeragamkan **`Star Blessing`** (menghapus `Starblessing`, `Astral Blessing`, `Star Celebration`, `Star-Zhu`, `Perayaan Bintang`, serta terjemahan keliru `Starborn`/`Star Resonance`), **`Equipment`** (mengubah tab `Equip` → `Equipment` sambil tetap menjaga tombol aksi `Equip`, serta menyatukan `Gear`/`Perlengkapan`/`Peralatan` + `Equipment Sync`), dan **`Attunement`** (menyatukan `Tuning`, `Resonance`, `Penyelarasan`, `Penyetelan`, sekaligus memperbaiki typo karakter Arab & baris unlock yang terpotong).
  - **Pemisahan `Mounts` vs `Vehicles` (`EN` & `ID`):** Memperbaiki tab ganda `Mounts | Mounts` dengan memisahkan tunggangan Kibo **`Mounts`** (`Tunggangan`) dari kendaraan non-Kibo **`Vehicles`** (`Kendaraan`) di tab, roda pemilihan, tooltip, dan notifikasi.
  - **Profesi Farm & Perbaikan `元素` Belum Terjemah (`EN` & `ID`):** Menyeragamkan header **`Profession`** (`Profesi`) dan 9 profesi farm (**`Kindling`**, **`Crafting`**, **`Logging`**, **`Elemental`**, **`Farming`**, **`Watering`**, **`Mining`**, **`Caretaking`**, **`Forging`**), serta menambahkan string interned **`元素`** (`Elemental` / `Elemen`) lewat **VStringPool Slack Allocator** baru (menaikkan total cakupan ke **`76.181` string VStringPool** / **`79.787` PC** / **`79.316` Android**).
- **Sinkronisasi Hotfix `r3283940` & Pengaman Backup Delta-Update (`PC`):** Menyinkronkan revisi resource ke **`r3283940`** (`l6id5lhgpsnucovamff5a.r`) dan menambah pemulihan otomatis sub-bundle JP asli saat updater delta game menyalin sub-bundle `Static UI` yang sudah terpatch ke container baru — memastikan **Rollback JP** tetap 100% utuh melewati hotfix.
- **Tab Menu `Shizuku` & Status Live di APK Android (`v0.9.5` · `RuzaLangPatcher.apk`):** Menambahkan tab **`Shizuku`** langsung di navigasi utama HP/tablet dengan indikator titik status live (Hijau = Aktif & Terhubung, Kuning = Perlu Izin / Terblokir, Merah = Mati / Belum Terpasang), tombol 1-ketuk **Buka Shizuku** & **Izinkan Shizuku**, ringkasan FAQ bahwa Shizuku hanya perlu nyala saat patching, serta auto-refresh saat kembali dari aplikasi Shizuku.
- **Tooltip Info `?` Compact Font & Rangkaian Keamanan CI (`v0.9.4`):** Menambahkan ikon bantuan `?` non-teknis di sebelah `Compact font (PC Only)` (`EN` & `ID`), plus **GitHub CodeQL**, **Dependabot**, **OpenSSF Scorecard**, scan **ClamAV** otomatis di setiap rilis, link **VirusTotal**, [`SECURITY.md`](SECURITY.md), dan `node tools/verify-resources.mjs`.
- **Hotfix Tag `<size=...%>` Mentah (`EN` & `ID` · `v0.9.3`):** Menghapus seluruh `167` tag persentase `<size=NN%>` di `Static UI` & `VStringPool` (`EN` & `ID`) yang sempat tercetak mentah di tombol non-RichText (seperti tombol Gacha `10x Observe` / `10x Observasi`), serta merapikan kata ganda `Pemeliharaan`.
- **Opsi Font UI PC Ringkas (`Compact font (PC Only)` · `v0.9.2`):** Checkbox langsung di atas tombol **Pasang Patch** pada halaman Utama. Mengganti glyph Latin di seluruh paket font UI PC aktif ke **Barlow Semi Condensed** (~15% lebih ramping agar teks Inggris/Indonesia lebih lega di tombol & menu) sambil menjaga seluruh glyph CJK/JP tetap utuh (bebas kotak `□□□`), ukuran file identik (`0 B` delta), backup asli otomatis, dan otomatis kembali ke font bawaan saat centang dimatikan atau saat **Rollback JP**.
- **Perbaikan Loading Screen Tips (`EN` & `ID` · `v0.9.2`):** Membagi seluruh tips loading screen yang terlalu panjang menjadi 2 baris seimbang agar tidak keluar batas layar, serta merapikan istilah resmi (`Astral Insight`, `Star Journey Record`, `Level Astrologi`).
- **Perbaikan Tombol UI Gacha & Koneksi Shizuku HyperOS (`v0.9.1`):** Merapikan tombol Gacha agar tidak terpotong (`1x Observasi`, `10x Observasi`, `Penukaran`, `Detail`), menambah polling `2 detik` + panduan Shizuku HyperOS/ColorOS, dan menambahkan dokumentasi penuh Bahasa Indonesia.
- **Engine Universal Anti-Hotfix (`v0.9.0` · `PC` & `Android`):**
  - **Auto-Discovery Bundle Dinamis:** Otomatis mendeteksi file `.r` aktif untuk `VStringPool` (`raw_base_package`) dan `Static UI KeyConfig` (`default_package`, lewat signature Unity CAB) di PC maupun Android (Shizuku, SAF, Direct, dan ADB) — tidak lagi bergantung pada nama file `.r` atau offset hardcoded!
  - **Matching Berbasis Content-Hash Universal (`RZV2`):** Mencocokkan seluruh **`76.180`** string `VStringPool` menggunakan hash `FNV-1a64` + panjang byte dengan dynamic contiguous span repacking — otomatis jalan mulus di `r3219596`, `r3219598`, `r3273851`, `r3273853`, hingga hotfix resource berikutnya!
  - **Smart Hotfix Version Sync:** Otomatis menyinkronkan hotfix resource yang kompatibel (tidak ada lagi popup palsu *Client Version Mismatch* di `r3273851` / `r3273853`+) sambil menyimpan status per-bundle (`_ruza_state.json`) dan backup `<nama_bundle>.original`.
- **Translasi Penuh Hotfix `r3273853` / `r3273851` (`+2.125` String Baru `EN` & `ID`):**
  - Seluruh **`2.125`** string baru dari hotfix terbaru sudah diterjemahkan ke **Bahasa Inggris (`EN`)** dan **Bahasa Indonesia (`ID`)**, menjadikan total cakupan **`79.786` string di PC** dan **`79.315` string di Android (`99,4%`)**.
  - Label `Static UI KeyConfig` Bahasa Indonesia dirapikan agar muat sempurna di budget LZ4HC exact-size `r3273853` dengan slack aman di `EN` maupun `ID`.
- **Pembaruan Sebelumnya (`v0.8.1` & `v0.8.0`):**
  - **Kunci Tombol Otomatis Saat Game Berjalan (`v0.8.1`):** Otomatis menonaktifkan **Pasang Patch**, **Translate News**, dan **Rollback JP** (menampilkan `Tutup Game Dulu`) selama game atau launcher masih aktif di PC, Android ADB, maupun APK Android.
  - **Paket Bahasa Kustom (`BYOL` · `v0.8.0`):** Muat file `.json` bahasamu sendiri langsung dari **Paket → Paket Bahasa Kustom → Muat JSON** (mendukung status `Custom OK`, fallback bahasa dasar `en`/`id`/`jp`, drop-in kamus flat, plus panduan [`CONTRIBUTING.md`](CONTRIBUTING.md) & validator `node tools/validate-pack.mjs`).
  - **Perbaikan Istilah Timing Combat & Glosarium Resmi (`v0.8.0` / `v0.7.1`):** Istilah action-RPG natural (`Perfect Guard`, `Perfect Parry`, `Perfect Dodge`, `Celah Parry`), `3.362` istilah resmi global, serta APK Android `100%` non-root.

---

## Preview & Demo Pemakaian

### Showcase Gambar UI Terjemahan (`EN & ID · 158 Tekstur di 26 Bundle PC`)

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
- **Pipeline 4-Store PC (`79.935` string):**
  - `VStringPool` — `76.329` string (dialog, quest, skill, item, pengaturan — dicocokkan lewat content-hash anti-hotfix)
  - `Static UI KeyConfig` — `3.135` string (tombol prefab, tab, header, notifikasi — dideteksi dinamis)
  - `StaticPackage CSV` — `113` string (pesan boot & updater)
  - `resources.assets` — `358` string (fallback startup & SDK UI)
- **Gambar UI Terjemahan Bilingual (`158` tekstur masing-masing `EN` & `ID` · Opsional Khusus PC):** Repacking tekstur BC7/DXT5/RGBA32 dengan ukuran identik `0 B` delta di `26` bundle PC (`240` sub-bundle / `265` slot tekstur) untuk logo event, teks status combat, banner gacha, judul chapter, dan atlas UI — bisa dinyalakan/dimatikan kapan saja dengan rollback JP otomatis.
- **Pipeline 2-Bundle Android (`79.464` string · cakupan `99,4%`):** `VStringPool` (`76.329`) + `Static UI KeyConfig` (`3.135`) + Cache Berita Android (`EN` / `ID`) — tanpa root, tanpa re-sign APK game, dan sinkron otomatis terhadap hotfix.
- **Tombol Translate News (`EN` / `ID`):** Menerjemahkan halaman HTML pengumuman in-game yang tersimpan di cache (`20` halaman di `HTTPCache` + `Library v3`), ikut kembali ke asli saat Rollback.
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

Untuk memastikan istilah tetap konsisten di skill, item, tombol UI, statistik, elemen, dan dialog (misalnya `アイテム` konsisten memakai **`Item`** di UI maupun teks quest/toko, dan `ファイアボール` konsisten memakai **`Fireball`** / **`Bola Api`** baik di judul skill maupun deskripsi skill), seluruh **`79.464` string trilingual** (`76.329` `VStringPool` + `3.135` `Static UI KeyConfig`) telah diindeks dan diaudit langsung dari file kamus mentah.

- **Tabel Glosarium & Kosakata Lengkap:** **[`GLOSSARY.md`](GLOSSARY.md)** (`78` istilah inti di `9` kategori · `27.201` kemunculan lintas korpus · konsistensi tertimbang **`98%` EN** / **`97%` ID**, plus kosakata tombol UI berulang & contoh raw string JP/EN/ID lengkap dengan ID-nya)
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

## Disclaimer

Repositori ini dibuat murni sebagai **proyek edukasi** untuk mempelajari serialisasi biner, kompresi aset, dan perkakas lokalisasi. Tidak ada aset berhak cipta atau file proprietary yang didistribusikan di sini.
