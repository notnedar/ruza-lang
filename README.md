# Ruza-Lang (`v0.10.0`)

🌐 **Language:** **English** | [Bahasa Indonesia (`README_ID.md`)](README_ID.md)

[![Build & Release](https://github.com/notnedar/ruza-lang/actions/workflows/release.yml/badge.svg)](https://github.com/notnedar/ruza-lang/actions/workflows/release.yml) [![Security Checks](https://github.com/notnedar/ruza-lang/actions/workflows/security.yml/badge.svg)](https://github.com/notnedar/ruza-lang/actions/workflows/security.yml) [![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/notnedar/ruza-lang/badge)](https://scorecard.dev/viewer/?uri=github.com/notnedar/ruza-lang)

> [!IMPORTANT]
> **Tested & Working In-Game (PC & Android) · Vibe-Coded Educational Project**
> - Confirmed **tested and working in-game** on both PC and Android clients (standalone APK & PC/ADB).
> - This is a **vibe-coded educational project** — future client updates or hotfixes may still cause quirks or breaking changes. Always keep automatic backups (`_ENPatchBackup\` / local APK backups) and use at your own risk.
> - **About the OpenSSF Scorecard badge:** All core security checks (`SAST/CodeQL`, `Token-Permissions`, `Pinned-Dependencies`, `Dangerous-Workflow`, `Dependency-Update-Tool`, `Security-Policy`, `License`) score **10/10** — the aggregate score is lowered mainly by new solo-repo criteria (repo age < 90 days, single contributor, direct commits, and non-Windows transitive warnings). Click the badge or see [`SECURITY.md`](SECURITY.md) for full details.

An educational localization & asset-repacking suite demonstrating exact-size string patching (**English**, **Bahasa Indonesia**, and **Bring Your Own Custom Language Packs**) for **Windows PC** and **Android** (both a **standalone zero-PC Android APK** and **PC-to-Android ADB**), SHA-256 verification, and safe one-click rollback.

> **Pre-built official binaries:** download **`RuzaLangPatcher.exe`** (Windows PC) or **`RuzaLangPatcher.apk`** (Standalone Android — 100% no PC, no root!) from [Releases](https://github.com/notnedar/ruza-lang/releases).

---

## What's New in `v0.10.0`

- **Bilingual Translated UI Images (`UI images · EN` / `Gambar UI · ID` · Optional PC Feature):** Graduated from the Test Channel into Stable! Replaces **`158` Japanese UI textures** each for **English (`EN`)** (`ui_images_en.bin.gz`) and **Bahasa Indonesia (`ID`)** (`ui_images_id.bin.gz`) across **`26` PC bundles** (`240` sub-bundles / `265` texture slots, exact `0 B` byte delta, automatic `_ENPatchBackup\*.original` backups & clean one-click **Rollback JP**):
  - **Automatic Language Matching:** Checking **`UI images · EN`** (or **`Gambar UI · ID`**) directly above **Install Patch** automatically applies the **English** or **Indonesian** texture pack matching your chosen patch language (or custom pack base language), with clean automatic JP rollback when switching `EN ↔ ID` or unchecking.
  - **Comprehensive Coverage (`144` Source PNGs → `158` Packed Textures each):** Includes **in-combat floating status text** (`DODGE/HINDAR`, `TAUNT/PROVOKASI`, `INVINCIBLE/KEBAL`, `CD DOWN/CD SINGKAT`, `ARMOR`, `FROZEN/BEKU`, `IMMUNE/IMUN`, `POISON/RACUN`, `SHIELD/PERISAI`, `STUN`, `BIND/IKAT`, `HEAL/PULIH`, `BLEED/BERDARAH`), all major event/gacha/story title logos (*Ashes of Evanescence*, *Kibo Scout Squad*, *War Songs of Elder Spirits*, *Sprouting Journey*, *Peach Jade / Scented Breeze*, *Festival of Spirits*, *Blades Ring Out!*, *Gift of the Star Sea*, *Shaman's Notes*, *Sozanka Mythology*, *Legend of the Great Wolf*, *Fleece Street News*, *Lumi's Guidance*, *Companion Quest: Dreams & Treasures*), *AZUR PROMILIA* login atlas logo, *Bond Up!* / `Favorability`, curved World Difficulty badges, Raising/Settlement vertical brush titles & `0–5` brush day numerals, `SpriteAtlas` UI stamps (`PetGene`, `PetEvo`, `PlayerCardPage`, `EntrustTask`, `HomeDormitory`, `ActivityMain`, `AGE ADVISORY`), and animated event-intro FX tiles.
  - **Official Indonesian Terminology Parity:** Every Indonesian event logo, combat popup, chapter header, SpriteAtlas label, toast banner, and stamp aligns with the official in-game Indonesian glossary (*Pengintai Kibo*, *Perjalanan Tunas*, *Catatan Perjalanan Bintang*, *Hadiah Lautan Bintang*, *Sisa Debu Jalan Surgawi*, *Nyanyian Perang Roh Tetua*, *Festival Roh*, *Giok Persik*, *Kantin Kibo*, *Mutasi Gen!*, *Ubah Skill!*, *Batas Usia*, etc.).
- **Built-In Update Channel Selector (`Stable` / `Test`):** Optional channel toggle inside **Files → Update Channel** (defaults to **Stable**) for users who also want early access to future experimental prereleases.

## What's New in `v0.9.11`

- **Client Update `r3330236` Support & `+148` New Translations (`EN` & `ID` · `PC` & `Android`):** Audited the `r3330236` client update (`jyr8qxgmluy9lgtxnza8jw.r` `VStringPool`, `1,667,468` entries; `qdfevq5hs3qgubrgdwoyua.r` `Static UI KeyConfig`, `sub=83,011 B`), translated all **`148`** newly added Japanese strings into English and Indonesian (`Gear Dungeon` / `Commission` domains, `Gunblade Synergy`, `Mystic Paint`, `Favorability Support`, `Hunting Pass`, *Abby's Dining Guide*, and new quest/story lines — raising total coverage to **`76,329` `VStringPool` strings** / **`79,935` PC** / **`79,464` Android**), synced `EXPECTED_RES_REVISION` to **`r3330236`**, and registered known original/`EN`/`ID` SHA-256 hashes alongside cross-engine bit-identical Rust & Kotlin tests.
- **Clean Auto-Rollback JP Before Re-Patching (`PC`, `Android ADB`, & `Android APK` · `v0.9.10`):** Clicking **Install Patch** on an already-patched client automatically restores backed-up targets (and Compact Font packages on PC) to **Original JP** first before reinstalling, fixes Android/APK re-installs that previously skipped re-patching when the same language was already installed, and refreshes stale backups cleanly if a game update changed file sizes.
- **New In-Game Announcements Translated & Incremental News Backup Safeguard (`EN` & `ID` · `v0.9.9`):** Added bilingual translations for 4 newly posted announcements (`20` cached announcements total — Nov 27–29 data update patch notes, compensation notice, & Profile Card notice) plus automatic incremental backup tracking whenever new announcements arrive in `HTTPCache`.
- **Client Hotfix `r3299062` Verification & Sync (`PC` · `v0.9.8`):** Audited the `r3299062` resource hotfix (`2sgfgjqifruezn3teloqq.r`, `1,667,310` `VStringPool` entries; +7 internal audio/UI-FX tail entries cleanly preserved, zero new untranslated JP strings), synced `EXPECTED_RES_REVISION` to **`r3299062`**, and registered known original/`EN`/`ID` SHA-256 hashes alongside cross-engine verification tests.
- **Dynamic Time-of-Day Launcher Sky (`PC` & `Android APK` · `v0.9.7`):** Automatically transitions between 4 pixel-aligned painted scenes matching your local system clock — **Morning** (`05:00–10:59`), **Day** (`11:00–15:59`), **Evening** (`16:00–18:59`), and **Night** (`19:00–04:59`) — with smooth `0.75s` crossfade transitions, time-aware readability scrims, live 30-second clock sync, and a bilingual **`Auto · Morning · Day · Evening · Night`** selector inside **Files** so you can preview or lock any sky anytime (`+0.10 MB` total WebP footprint).
- **Major `EN` & `ID` Terminology Standardization (`1,200+` Strings Cleaned · `v0.9.6`):**
  - **Character Tabs & Core Progression (`EN` & `ID`):** Unified **`Star Blessing`** (replacing `Starblessing`, `Astral Blessing`, `Star Celebration`, `Star Benediction`, `Star-Zhu`, `Perayaan Bintang`, and misattributed `Starborn`/`Star Resonance` entries), **`Equipment`** (changing noun tab `Equip` → `Equipment` while preserving action verb `Equip`, and unifying all `Gear`/`Perlengkapan`/`Peralatan` noun entries + `Equipment Sync`), and **`Attunement`** (unifying `Tuning`, `Resonance`, `Penyelarasan`, `Penyetelan`, and fixing an Arabic typo + dropped unlock lines).
  - **Mounts vs. Vehicles Split (`EN` & `ID`):** Fixed the duplicate `Mounts | Mounts` wheel tabs by cleanly separating living Kibo **`Mounts`** (`Tunggangan`) from hoverboards/rides **`Vehicles`** (`Kendaraan`) across tabs, wheels, tooltips, and prompts.
  - **Farm Professions & Untranslated `元素` Fix (`EN` & `ID`):** Unified **`Profession`** (`Profesi`) and all 9 farm professions (**`Kindling`**, **`Crafting`**, **`Logging`**, **`Elemental`**, **`Farming`**, **`Watering`**, **`Mining`**, **`Caretaking`**, **`Forging`**), and added the missing interned **`元素`** (`Elemental` / `Elemen`) string via a new **VStringPool Slack Allocator** (raising universal coverage to **`76,181` VStringPool strings** / **`79,787` PC** / **`79,316` Android**).
- **Hotfix `r3283940` Sync & Delta-Update Backup Safeguard (`PC`):** Synced expected resource revision to **`r3283940`** (`l6id5lhgpsnucovamff5a.r`) and added automatic recovery of the genuine original JP `Static UI` sub-bundle when the client's delta updater carries over a previously patched sub-bundle into a new container — keeping **Rollback JP** 100% intact across hotfixes.
- **Dedicated Android `Shizuku` Menu & Live Status (`v0.9.5` · `RuzaLangPatcher.apk`):** Added a direct **`Shizuku`** tab in the Android navigation bar with a live status dot (Green = Connected, Amber = Needs Permission / Blocked, Red = Stopped / Not Installed), 1-tap **Open Shizuku** & **Authorize** controls, a built-in FAQ explaining Shizuku is only needed while patching, and automatic live status refresh when switching back from the Shizuku app.
- **Compact Font `?` Info Tooltip & Security CI Suite (`v0.9.4`):** Added a `?` help icon next to `Compact font (PC Only)` with a plain-language tooltip (`EN` & `ID`), plus **GitHub CodeQL**, **Dependabot**, **OpenSSF Scorecard**, automated **ClamAV** release scans, direct **VirusTotal** links, [`SECURITY.md`](SECURITY.md), and `node tools/verify-resources.mjs`.
- **Raw `<size=...%>` Tag Hotfix (`EN` & `ID` · `v0.9.3`):** Removed all `167` injected percentage `<size=NN%>` tags across `Static UI` and `VStringPool` (`EN` & `ID`) that rendered literally on non-RichText controls (such as the Gacha `10x Observe` / `10x Observasi` buttons), and fixed a duplicated Indonesian label (`Pemeliharaan`).
- **Optional Compact PC UI Font (`Compact font (PC Only)` · `v0.9.2`):** Toggleable checkbox directly above **Install Patch** on Home. Swaps Latin UI glyphs across all active PC font packages to **Barlow Semi Condensed** (~15% narrower for tighter English/Indonesian UI fit) while keeping all original CJK glyphs intact (zero `□□□` missing boxes), exact `0 B` file size delta, automatic original backups, and automatic restore when unchecked or on **Rollback JP**.
- **Loading Screen Tip Wrapping (`EN` & `ID` · `v0.9.2`):** Wrapped all long loading-screen tips onto 2 balanced lines so text no longer overflows off-screen horizontally, and aligned official terms (`Astral Insight`, `Star Journey Record`).
- **Gacha UI Fit Fixes & Android HyperOS Shizuku Improvements (`v0.9.1`):** Fixed truncated Gacha buttons (`1x Observe`, `10x Observe`, `Exchange`, `Details` in `EN` & `ID`), added `2s` Shizuku `UserService` polling + HyperOS/ColorOS guidance, and published [`README_ID.md`](README_ID.md).
- **Hotfix-Proof Universal Engine & Full `r3273853` / `r3273851` Support (`v0.9.0`):**
  - **Dynamic Bundle Auto-Discovery:** Automatically locates the active `VStringPool` (`raw_base_package`) and `Static UI KeyConfig` (`default_package`, via constant Unity CAB signature) `.r` files on both PC and Android (Shizuku, SAF, Direct, and ADB) — zero hardcoded `.r` filenames or sub-bundle byte offsets!
  - **Universal Content-Hash Matching (`RZV2`):** Matches all **`76,180`** `VStringPool` strings by `FNV-1a64` content hash + byte length with dynamic contiguous span repacking across builds (`r3219596`, `r3219598`, `r3273851`, `r3273853`, and future resource hotfixes!) — removing the legacy platform remap table completely.
  - **Smart Hotfix Version Sync:** Automatically syncs compatible resource hotfixes (eliminating false `Client Version Mismatch` popups on `r3273851` / `r3273853` and future minor hotfixes) while preserving per-bundle state tracking (`_ruza_state.json`) and `<bundle>.original` backups.
- **Full `r3273853` / `r3273851` Hotfix Localization (`+2,125` New Strings in `EN` & `ID`):**
  - Translated all **`2,125`** new strings introduced in the latest hotfix into both **English (`EN`)** and **Bahasa Indonesia (`ID`)**, raising total coverage to **`79,786` strings on PC** and **`79,315` strings on Android (`99.4%`)**.
  - Tightened `Static UI KeyConfig` Indonesian labels to fit cleanly inside the tighter `r3273853` LZ4HC exact-size budget with verified free slack on both `EN` and `ID`.
- **Previous Highlights (`v0.8.1` & `v0.8.0`):**
  - **Live Process-Guard Button Locking (`v0.8.1`):** Automatically disables **Install Patch**, **Translate News**, and **Rollback JP** (showing `Close Game First` / `Tutup Game Dulu`) while the target game or launcher is running on PC, Android ADB, and Standalone APK.
  - **Bring Your Own Language Pack (`BYOL` · `v0.8.0`):** Load any custom `.json` language pack directly inside **Files → Custom Language Pack → Load JSON** (with `Custom OK` state tracking, base inheritance `en`/`id`/`jp`, flat dictionary drop-ins, and [`CONTRIBUTING.md`](CONTRIBUTING.md) + `node tools/validate-pack.mjs`).
  - **Combat Timing Terminology & Official Glossary (`v0.8.0` / `v0.7.1`):** Natural action-RPG timing terms (`Perfect Guard`, `Perfect Parry`, `Perfect Dodge`, `Parry Window / Celah Parry`), `3,362` official global terms, and `100%` non-root standalone Android APK.

---

## Preview & Usage Demo

### Translated UI Images Showcase (`EN & ID · 158 Textures across 26 PC Bundles`)

![Translated UI Images Showcase](docs/sample-ui-images.jpg)

### Standalone Android APK (`RuzaLangPatcher.apk`)

| Portrait Phone (Home) | Portrait Phone (Files & Sync) |
| :---: | :---: |
| ![Android APK Home](docs/screenshot-apk-home.png) | ![Android APK Files](docs/screenshot-apk-files.png) |

### Desktop Live Usage Walkthrough (`EN` ↔ `ID` + Rewrite Progress)

![Ruza-Lang Usage Demo](docs/usage.webp)

### Dynamic Time-of-Day Launcher Sky (`Auto · Morning · Day · Evening · Night`)

![Dynamic Time-of-Day Launcher Sky](docs/launcher-sky-4x.jpg)

### Desktop Interface Screenshots

| English (`EN`) | Bahasa Indonesia (`ID`) |
| :---: | :---: |
| ![English UI](docs/screenshot-en.png) | ![Indonesian UI](docs/screenshot-id.png) |

![Android ADB Tab](docs/screenshot-android.png)

### In-Game Samples (`EN`) — Original Font vs. Compact Font (PC Only)

| Original Font (Default) | Compact Font (`Barlow Semi Condensed` · PC Only) |
| :---: | :---: |
| ![Character Screen — Original Font](docs/sample-ingame-character.jpg) | ![Character Screen — Compact Font](docs/sample-ingame-character-barlow.jpg) |
| ![Settings Menu — Original Font](docs/sample-ingame-en.jpg) | ![Settings Menu — Compact Font](docs/sample-ingame-settings-barlow.jpg) |
| ![Star Journey Record — Original Font](docs/sample-ingame-journey.jpg) | ![Star Journey Record — Compact Font](docs/sample-ingame-journey-barlow.jpg) |

---

## Features / Fitur

- **Bilingual Switch (`EN` / `ID`):** Toggle between **English** and **Bahasa Indonesia** directly inside the GUI (Windows & Android) — switches both the app interface and the target localization pack.
- **PC 4-Store Localization Pipeline (`79,935` strings):**
  - `VStringPool` — `76,329` strings (dialogue, quests, skills, items, settings — hotfix-proof content-hash matched)
  - `Static UI KeyConfig` — `3,135` strings (prefab labels, buttons, headers, notices — dynamically discovered)
  - `StaticPackage CSV` — `113` strings (startup & updater messages)
  - `resources.assets` — `358` strings (fallback startup & SDK UI)
- **Bilingual Translated UI Images (`158` textures each in `EN` & `ID` · Optional PC Feature):** Exact `0 B` delta BC7/DXT5/RGBA32 texture repacking across `26` PC bundles (`240` sub-bundles / `265` texture slots) for event logos, combat floating status text, gacha banners, chapter headers, and UI atlases — toggleable anytime with automatic JP rollback.
- **Android 2-Bundle Pipeline (`79,464` strings · `99.4%` coverage):** `VStringPool` (`76,329`) + `Static UI KeyConfig` (`3,135`) + Android Cached News (`EN` / `ID`) — zero root, zero APK re-signing, and automatic hotfix sync.
- **Dedicated Translate News (`EN` / `ID`) Button:** Translates cached in-game announcement HTML pages (`20` pages in `HTTPCache` + `Library v3`) with automatic backup restore on Rollback.
- **Process Guard:** Checks whether target client/launcher processes are running (PC & Android) and blocks patching, news translation, or rollback until closed.
- **One-Click Rollback:** Saves verified original backups automatically before patching and restores exact original SHA-256 hashes anytime.
- **Exact-Size Asset Repacking:** Preserves identical file byte sizes across all targets using exact-size LZ4HC tuning and round-trip integrity checks.

---

## Usage / Cara Pakai

### Option A — Standalone Android Phone (No Laptop, No Root!)
1. Finish downloading the in-game additional data on Android, then **completely close (Force Stop) the game**.
2. Download and install **`RuzaLangPatcher.apk`** from [Releases](https://github.com/notnedar/ruza-lang/releases).
3. **Grant `Android/data` access (Android 11–17, zero PC, zero root):**
   - **Recommended — Shizuku via Wireless Debugging:**
     1. Install official **[Shizuku](https://shizuku.rikka.app/download/)** (Google Play or GitHub).
     2. Enable **Developer Options → Wireless Debugging** on your phone.
     3. Open Shizuku → tap **Pairing** → enter the 6-digit code in the notification → tap **Start**.
     4. Open **Ruza-Lang** → tap **Setup Access** → tap **Authorize Shizuku** → choose **Allow all the time**.
   - **Alternative — Folder Picker (SAF) / Direct Storage:** Works directly on Android 8–12 or compatible emulators without Shizuku (100% non-root). *(Note: Android 13–17 blocks SAF from accessing `Android/data`, so use Shizuku or Option C below.)*
   - **Xiaomi / POCO / Redmi (HyperOS) & OPPO / Realme Shizuku Tip:** If Shizuku is running but Ruza-Lang still shows *Authorize Storage Access First*:
     - **Xiaomi / POCO (HyperOS):** Enable **USB debugging (Security settings)** in Developer Options, set **Battery → No restrictions** + **Autostart ON** for both **Shizuku** and **Ruza-Lang**, and lock Shizuku in Recent Apps.
     - **OPPO / OnePlus / Realme:** Enable **Disable permission monitoring** near the bottom of Developer Options.
4. Choose **`EN`** (English) or **`ID`** (Bahasa Indonesia) in the top bar (or left rail on tablets/landscape).
5. Tap **Install Patch (`EN` / `ID`)** — takes ~3 seconds with automatic local backups and full SHA-256 verification.
6. Tap **Rollback JP** anytime to restore original files (including cached News if backed up).

### Option B — Windows PC Client
1. Make sure the target client and launcher are completely closed.
2. Download and run **`RuzaLangPatcher.exe`** from [Releases](https://github.com/notnedar/ruza-lang/releases).
3. Check the auto-detected target folder in the bottom dock (or click the path / open **Files** to browse manually).
4. Choose **`EN`** or **`ID`** at the bottom of the left rail and click **Install Patch**.
5. *(Optional)* After opening the in-game News/Announcements screen once, close the client and click **Translate News (`EN` / `ID`)**.
6. Click **Rollback JP** anytime to restore original files.

### Option C — Patch Android from Windows PC (ADB: USB / Wi-Fi / Emulator)
Works on any real Android phone (USB or Android 11+ Wireless Debugging) or Windows Android emulator (BlueStacks, LDPlayer, MuMu, MEmu, Nox):
1. Finish downloading in-game data and **completely close the game** on Android.
2. Enable **USB Debugging** (or **Wireless Debugging** / Emulator ADB setting) and connect to your PC.
3. Open `RuzaLangPatcher.exe`, switch the bottom dock toggle to **Android** (or click **ADB Guide `?`** for step-by-step setup & Wireless `IP:Port` connect), choose **`EN`** or **`ID`**, and click **Install Patch**.

### Option D — Bring Your Own Language Pack (BYOL) & Language Contributions
Want to play in another language (Spanish, Portuguese, French, Vietnamese, Thai, Russian, etc.), tweak wording yourself, or help improve `EN` / `ID`?
- **Tell Your AI Agent / Gemini / ChatGPT to Do It:** We live in the present age where LLMs are actually good at this — **use it.** Don't suffer hand-translating 77,000 lines in Notepad like it's 2009; just point your coding agent, **Gemini**, or **ChatGPT** at this repo (`https://github.com/notnedar/ruza-lang`), use the copy-paste prompt in **[`CONTRIBUTING.md`](CONTRIBUTING.md)**, and let it generate & validate your `.json` pack with `node tools/validate-pack.mjs`.
- **Load in 1 Click (PC & Android):** Open **Files → Custom Language Pack → Load JSON** on **Windows PC** or **Android APK**, then click **Install Patch (`<CODE>`)**! One `.json` pack works across both PC and Android automatically (set `"base": "en"`, `"id"`, or `"jp"` for untranslated keys).
- **Contribute Back:** Open a Pull Request with your `EN`/`ID` fixes or community language pack — see **[`CONTRIBUTING.md`](CONTRIBUTING.md)** for full details.

---

## Glossary, Vocabulary & Consistency Index

To ensure consistent naming across skills, items, UI buttons, stats, elements, and dialogue (for example, `アイテム` stays **`Item`** across UI labels and shop quests, and `ファイアボール` stays **`Fireball`** / **`Bola Api`** across standalone skill names and skill descriptions), all **`79,464` trilingual strings** (`76,329` `VStringPool` + `3,135` `Static UI KeyConfig`) have been indexed and audited directly against the raw dictionaries.

- **Full Glossary & Raw Vocabulary Tables:** **[`GLOSSARY.md`](GLOSSARY.md)** (`78` canonical terms across `9` categories · `27,201` total occurrences · weighted **`98%` EN** / **`97%` ID** consistency, plus repeated standalone UI vocabulary and raw JP/EN/ID string examples with String IDs)
- **Machine-Readable Raw Index:** **[`patches/glossary-index.json`](patches/glossary-index.json)** (verify anytime via `node tools/index-glossary.mjs --verify`)

---

## Repository Layout

- `src/` — Standalone Windows desktop launcher & frameless WebView2 UI (`src/ui/index.html`, `src/ui/hero.webp`)
- `android/` — Standalone universal Android APK project (Kotlin + Shizuku AIDL + responsive WebView UI)
- `resources/` — Shared compressed bilingual localization payloads (`EN` + `ID`, used by both PC and Android builds)
- `patches/` — Human-readable JSON translation dictionaries (`EN` + `ID`) and [`glossary-index.json`](patches/glossary-index.json)
- `tools/` — Node.js scripts for payload packing, asset repacking research, and glossary indexing (`tools/index-glossary.mjs`)
- [`GLOSSARY.md`](GLOSSARY.md) — Complete categorized glossary tables and raw trilingual string examples

---

## Security, Build Transparency & Verification

Official release binaries (`RuzaLangPatcher.exe` and `RuzaLangPatcher.apk`) are compiled directly on **GitHub Actions** (`windows-latest` & `ubuntu-latest`) from this public source tree via [`.github/workflows/release.yml`](.github/workflows/release.yml), scanned with **ClamAV**, published with `SHA256SUMS.txt` + **VirusTotal** links, and signed with **GitHub Artifact Build Provenance Attestation**.

- **100% Offline Patching & Zero Telemetry:** The only network call is an optional GitHub Releases update check restricted to a hardcoded HTTPS allowlist (`github.com` / `api.github.com` / `objects.githubusercontent.com` / `release-assets.githubusercontent.com`).
- **No Admin/UAC, No Root, No Injection:** Does not require Administrator privileges or root, installs no drivers/services, and never injects DLLs or modifies process memory.
- **Automated Continuous Security CI:** Protected by **GitHub CodeQL**, **Dependabot**, **dependency advisory audits**, **OpenSSF Scorecard**, and automated payload verification ([`.github/workflows/security.yml`](.github/workflows/security.yml)). See [`SECURITY.md`](SECURITY.md) for the full breakdown (including Android permissions and SmartScreen details).

Verify official binaries and embedded payloads locally:

```bash
# 1. Verify cryptographic GitHub Actions build provenance
gh attestation verify RuzaLangPatcher.exe --owner notnedar
gh attestation verify RuzaLangPatcher.apk --owner notnedar

# 2. Audit all compressed payloads in resources/ against open JSON dictionaries & OFL fonts
node tools/verify-resources.mjs
```

---

## Build from Source

### Windows PC Executable
Requires Windows 10/11 (x64), MSVC build tools, and Edge WebView2 Runtime:

```powershell
cargo build --release
```

Output: `target\release\RuzaLangPatcher.exe`

### Standalone Android APK
Requires JDK 17 and Android SDK (Platform 36):

```bash
cd android
./gradlew testDebugUnitTest assembleRelease
```

Output: `android/app/build/outputs/apk/release/app-release.apk`

---

## Disclaimer

This repository is strictly an **educational project** created to study binary serialization, compression, and localization tooling. No copyrighted or proprietary assets are distributed here.
