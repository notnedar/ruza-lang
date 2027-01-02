# Ruza-Lang (`v0.10.17`)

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

## What's New in `v0.10.17`

- **7-Agent Deep Full-Corpus Audit & Consolidation (`21,733` String Edits across VStringPool & Static UI + `20` Cached News + `6` Builtin Startup Fixes):** Launched a 7-domain parallel audit swarm across all `84,108` strings, `46` Cached News pages, and `113` `StaticPackage` startup entries:
  - **Kibos, World Bosses, Eggs, Saddles & Factors (`13,581` rule hits):** Aligned `42` official showcase Kibos + `165` HideoutGacha Kibos + `25` World Bosses (`Uru`/`Great Wolf Uru`, `Gadu`, `Rubygrub`, `Doolu`, `Jadefox`, `Scareclaw`, `Treef`, `Leafox`, `Leaf`, `Sheepuff`, `Phantomfly`, `Downybrinny`, `Mokoon`, `Krisha`, `Mellowmy`, `Royray`, `Seacliff`, `Menghua Ninetails`), all `6` taxonomy classes/families (`100%`), all `48` Saddles, Eggs, and `71` Kibo Factors (`Normal`/`Good`/`Excellent`).
  - **Characters, NPCs, Races & Locations (`4,228` rule hits):** Unified `Lirika` (`215`), `Wingfolk` (`566`), `Dragonkin` (`128`), `Furrian`, `Aeolian` (`169`), `Yekuu` (`102`), `Chiruru`, `Shalle`, `Uni`, `Paipai`, `Xiaoyu` (fixed `84+` ID `Koby`), `Sunya` (fixed `14` ID `Kibo` climax lines), `Sprout Valley`/`Lembah Tunas` (`382/382`), `Windbreak Weir`/`Karang Pelindung Angin` (`153/153`), `Airship`/`Kapal Udara` (`248/248`), `Melt Lake`/`Danau Melt` (fixed `24x` `Danau Danau Melt`), `Adventurers' Guild`/`Guild Petualang` (`146/146`), and `70` regions/landmarks.
  - **Combat, Items, Homestead, Dishes & Structural Bug Sweep (`2,314` rule hits + `153` Shifted/Missing Dialogues):** Restored **`66` live ID dialogues** wiped as `[Tidak Digunakan]` (`1532625..1532713`), **`47` shifted/hallucinated EN dialogues** (`1550716..1550790`), `3` LLM meta-commentary leaks, `16` non-Latin script hallucinations (Thai/Persian/Cyrillic/Devanagari/Korean/Polish/Portuguese), `12/12` tag mismatches, `20/20` British→US English spellings, `71` EN Kibo skills with dropped elements, paid `Astral Rainbow` vs free `Astral Gem` currency collision, `143` HideoutGacha accessories, `34` Soul Essence pairs, `508/508` food buff lines, and `20` Cached News + `6` Builtin startup strings.
- **206-Term Glossary (`99.0%` EN / `98.2%` ID) & 13-Revision Bit-Identical Parity:** Expanded **[`GLOSSARY.md`](GLOSSARY.md)** to **`206` canonical terms across `12` categories (`41,325` mentions · weighted `99.0%` EN / `98.2%` ID)**, repacked all `8` modified payloads (`vstring`, `static_ui`, `news`, `builtin`) at exact `0 B` delta (`-185 B` EN / `-232 B` ID Static UI net reduction), bumped Android APK (`versionCode = 1017`), and verified bit-identical Rust ↔ Kotlin SHA-256 parity across all **`13` historical revisions**.

> Want the full version-by-version breakdown and bundle-level details? Jump to the **[Technical Changelog ↓](#technical-changelog)** at the bottom.

---

## Preview & Usage Demo

### Translated UI Images Showcase (`EN & ID · 185 Textures across 45 PC Bundles`)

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
- **PC 4-Store Localization Pipeline (`84,579` strings):**
  - `VStringPool` — `80,973` strings (dialogue, quests, skills, items, settings — hotfix-proof content-hash matched)
  - `Static UI KeyConfig` — `3,135` strings (prefab labels, buttons, headers, notices — dynamically discovered)
  - `StaticPackage CSV` — `113` strings (startup & updater messages)
  - `resources.assets` — `358` strings (fallback startup & SDK UI)
- **Bilingual Translated UI Images (`185` textures each in `EN` & `ID` · Optional PC Feature):** Exact `0 B` delta BC7/DXT5/DXT1/RGBA32 texture repacking across `45` registered PC bundles for event logos, combat floating status text, gacha banners, chapter headers, and UI atlases — toggleable anytime with automatic JP rollback.
- **Android 2-Bundle Pipeline (`84,108` strings · `99.4%` coverage):** `VStringPool` (`80,973`) + `Static UI KeyConfig` (`3,135`) + Android Cached News (`EN` / `ID`) — zero root, zero APK re-signing, and automatic hotfix sync.
- **Dedicated Translate News (`EN` / `ID`) Button:** Translates cached in-game announcement HTML pages (`46` pages in `HTTPCache` + `Library v3`) with automatic backup restore on Rollback.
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

To ensure consistent naming across skills, items, UI buttons, stats, elements, and dialogue (for example, `アイテム` stays **`Item`** across UI labels and shop quests, and `ファイアボール` stays **`Fireball`** / **`Bola Api`** across standalone skill names and skill descriptions), all **`84,108` trilingual strings** (`80,973` `VStringPool` + `3,135` `Static UI KeyConfig`) have been indexed and audited directly against the raw dictionaries.

- **Full Glossary & Raw Vocabulary Tables:** **[`GLOSSARY.md`](GLOSSARY.md)** (`206` canonical terms across `12` categories · `41,325` total occurrences · weighted **`99.0%` EN** / **`98.2%` ID** consistency, plus repeated standalone UI vocabulary and raw JP/EN/ID string examples with String IDs)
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

## Technical Changelog

<details>
<summary><b>View full version history &amp; technical details (<code>v0.7.0</code> – <code>v0.10.17</code>)</b></summary>

- **`v0.10.17`:** 7-agent full-corpus deep audit & consolidation across all `84,108` strings (`9,832` EN + `11,587` ID `VStringPool`, `137` EN + `177` ID `Static UI` = `21,733` text edits, plus `13` EN + `20` ID Cached News pages and `2` EN + `4` ID `StaticPackage` startup entries). Aligned `42` showcase + `165` HideoutGacha Kibos + `25` World Bosses (`Uru`/`Great Wolf Uru`, `Gadu`, `Rubygrub`, `Doolu`, `Jadefox`, `Scareclaw`, `Treef`, `Leafox`, `Leaf`, `Sheepuff`, `Phantomfly`, `Krisha`, `Mellowmy`, `Royray`, `Seacliff`, `Menghua Ninetails`), `6` Kibo taxonomy classes/families (`100%`), `48` Saddles, Eggs, `71` Factors, `70` regions/locations (`Lembah Tunas` `382/382`, `Karang Pelindung Angin` `153/153`, `Kapal Udara` `248/248`, `Danau Melt`, `Guild Petualang`), `55` characters/NPCs/races (`Lirika`, `Wingfolk`, `Dragonkin`, `Aeolian`, `Yekuu`, `Xiaoyu` `84+` `Koby` fixes, `Sunya` `14` `Kibo` fixes), combat/skills/elements (`71` EN Kibo skills with dropped elements, `Starvein`/`Star Sense`/`Constellation`/`Crisis Subjugation` → `99–100%`), `143` accessories, `34` Soul Essence pairs, `Astral Rainbow` vs `Astral Gem` currency fix, `508/508` food buff lines, and Homestead facilities. Restored `66` live ID dialogues wiped as `[Tidak Digunakan]` (`1532625..1532713`), `47` shifted/hallucinated EN dialogues (`1550716..1550790`), `3` LLM meta-commentary leaks, `16` non-Latin script hallucinations, `12/12` tag mismatches, `20/20` British→US English spellings, and `24x` `Danau Danau Melt` stutters. Expanded `GLOSSARY.md` to `206` canonical terms across `12` categories (`41,325` mentions · `99.0%` EN / `98.2%` ID), repacked all `8` modified payloads at exact `0 B` delta, bumped Android APK (`versionCode = 1017`), and verified bit-identical Rust ↔ Kotlin SHA-256 parity across all `13` historical revisions.

- **`v0.10.16`:** Full-corpus community terminology consolidation across all `84,108` strings (`3,523` EN + `4,151` ID `VStringPool`, `84` EN + `87` ID `Static UI`, and `16` Cached News pages) aligned to **HideoutGacha**, **EOG.GG**, **Ennead**, **AzuProHub**, and official publisher proper nouns — unifying all `14` Homestead crops, seeds, fabrics & materials (`Moonflax` / `Moonflax Cloth` / `Rami Bulan`, `Cloudcotton` / `Kapas Awan`, `Goldwheat`, `Bountiful Corn`, `Crispheart Redroot`, `Crescent Yam`, `Wolf Pepper`, `Red Tomato`, `Sugarheart Cabbage`, `Paipai`, `Waterspirit Melon`, `Goldsand Pumpkin`, `Dust Stone`, `Hard Rock`, `Softwood`/`Hardwood`, `Windcopper`/`Glinttin`/`Mirroriron`/`Voidiron`/`Flashnitre`/`Starglow Ore`, `Bronze Ingot`, `Spinning Wheel` / `Roda Pemintal`), combat & core mechanics (`Soul Essence`, `Starbless`, `Heavy Attack`, `Starcall/Stardecree/Starlink Art`, `Kibo Art`, `Overlimit DMG/Power/CRIT Rate`, `Stance Break Efficiency`, `Starflow Crystal`, `Starlink Card`, `Sigil`, `Factor`, `Ascension`, `Sacred Tree Wedge`), `20+` Homestead buildings, `46` dishes (5 quality tiers + `410` buff lines), `13+` playable character mix-ups, and `21+` official Kibo & boss names. Repaired `15` corrupted JSON-fragment `id_text` entries, `30` literal `\xB7` escapes in `Static UI`, shifted dialogue lines, and lingering typos; expanded `GLOSSARY.md` / `glossary-index.json` to `175` canonical terms across `12` categories (`38,058` mentions · `96.5%` EN / `93.7%` ID); repacked all `6` payloads at exact `0 B` delta; bumped Android APK (`versionCode = 1016`); and verified bit-identical Rust ↔ Kotlin SHA-256 parity across all `13` historical revisions.

- **`v0.10.15`:** Client update `r36941668` (`x9b7yzhh5iiwkv5v6y2cpq.r` `VStringPool`, `1,696,005` entries, `0` middle edits, `+4` new active JP strings `#1696001`–`#1696004` for Ver. 1.1 Pre-Download & Selectable ★5 notice; `Static UI KeyConfig` unchanged; `+5` new official Cached News pages → `46` pages in `news_{en,id}.bin.gz` including full Jan 5 Ver. 1.1 Update Maintenance & Balance Patch Notes, New Year Dev Letter w/ free ★5 selector `Companion's Invitation - Starlight`, *Fortune's Eve Tales* login event, Dec 29 Data Update, and Year-End Support Notice; `42` updated `default_package` bundles audited with `0` new JP UI banners). Registered relocated Cultivation UI bundle `owotfw8k5eldf7b2egka.r` in `PC_UI_IMAGE_SPECS` (`45` registered PC bundles, `185` EN/ID textures at exact `0 B` delta), synced `EXPECTED_RES_REVISION = "36941668"`, raised verified totals to `80,973` `VStringPool` / `84,579` PC / `84,108` Android (`147` glossary terms, `35,993` mentions), bumped Android APK (`versionCode = 1015`), and verified bit-identical Rust ↔ Kotlin SHA-256 parity across all `13` historical revisions.

- **`v0.10.14`:** Client update `r36345835` (`c3rqbbhyn3opcm5hhykd0q.r` `VStringPool`, `1,695,978` entries, `0` middle edits, `+7` new active JP strings `#1695969`–`#1695974` & `#1695976` for Ver. 1.1 *Adventures Ahead* / *Perjalanan Baru* preview; `Static UI KeyConfig` unchanged; `+3` new Cached News announcements → `41` pages in `news_{en,id}.bin.gz`; `75` updated `default_package` bundles audited). Translated both new Ver. 1.1 Preview banners in `ybizsajhbzee2nq8x5niw.r` (`tex_gameevents_preview01_charaname` *丁香* → *Dingxiang* `#8273`, `tex_gameevents_preview01_tltle` *新たな旅路* → *Adventures Ahead* / *Perjalanan Baru* `#8274`), raising `ui_images_{en,id}.bin.gz` to `185` textures (`244/244` sub-bundles verified at exact `0 B` delta). Registered `3` new/relocated `r36345835` PC bundles (`ybizsajhbzee2nq8x5niw.r`, `axxoz4cxbdeldy4d5l1fq.r`, `umhifbjegqjd6kqf8vyxua.r`; `44` registered PC bundles total), synced `EXPECTED_RES_REVISION = "36345835"`, raised verified totals to `80,969` `VStringPool` / `84,575` PC / `84,104` Android (`147` glossary terms, `35,993` mentions), bumped Android APK (`versionCode = 1014`), and verified bit-identical Rust ↔ Kotlin SHA-256 parity across all `12` historical revisions.

- **`v0.10.13`:** Client update `r36073714` (`vloposkmugjanwktsvtwa.r` `VStringPool`, `1,695,888` entries, `0` middle edits, `+35` new active JP strings `#1695853`–`#1695887` + `#1691982` EN alignment; `tn6gmjhd75nmmsa0ib5exa.r` `Static UI KeyConfig`, `off=420062`, `size=82990`: `10` updated JP keys translated EN/ID; `+8` new Cached News announcements → `38` pages in `news_{en,id}.bin.gz`; `72` updated `default_package` bundles audited). Translated new 3-day event title `tex_attendance2d_3day_350003_text_01` (*迎福の宵語り* → *Fortune's Eve Tales* / *Kisah Malam Berkah* `#8269`) and updated all `3` repacked SpriteAtlases (`HomeProduct-42d7d5dd` `#8270`, `MainCity-b4ab9041` `#8271`, `Common-f16215bc` `#8272`), raising `ui_images_{en,id}.bin.gz` to `183` textures (`242/242` sub-bundles verified at exact `0 B` delta). Registered `6` new/relocated `r36073714` PC bundles (`tn6gmjhd75nmmsa0ib5exa.r`, `jilibz9vxifkvnxlt7zala.r`, `ui91u0vmgmha1xh9mzylw.r`, `rzrw053jvbyjafdm5udybg.r`, `j7ywacu4kr7pbeoipe4xg.r`, `rcht05l8lypcpapmdzoh4q.r`; `41` registered PC bundles total), synced `EXPECTED_RES_REVISION = "36073714"`, raised verified totals to `80,962` `VStringPool` / `84,568` PC / `84,097` Android (`147` glossary terms, `35,991` mentions), bumped Android APK (`versionCode = 1013`), and verified bit-identical Rust ↔ Kotlin SHA-256 parity across all `11` historical revisions.

- **`v0.10.12`:** Client update `r35620693` (`futodiwdymk1u5kszj6w.r` `VStringPool`, `1,695,781` entries, `0` middle edits, `+4` internal UUID tail entries `#1695777`–`#1695780`, `0` new JP strings; `sftfl1t09wdbld0ftsz5eq.r` `table_data.bytes`: `21` numeric/ID bytes changed, `0` new JP strings; `Static UI KeyConfig`, `StaticPackage`, `resources.assets`, and `30` Cached News pages unchanged; `73` updated `default_package` bundles / `931` Texture2Ds scanned with `0` new untranslated JP UI graphics). Registered `futodiwdymk1u5kszj6w.r` original/patched SHA-256 hashes, synced `EXPECTED_RES_REVISION = "35620693"`, registered `2` relocated Cultivation UI bundles in `PC_UI_IMAGE_SPECS` (`mqkebdtyzkgjscgwc3rhka.r` superseding `lhj2ipjcrxigsn1vjfrgng.r` & `zr75k3hncyt5gaqtyt3w.r` superseding `rj33ghqrzprt095o8qu58w.r`; `179` EN/ID textures across `35` registered PC bundles at exact `0 B` delta), bumped Android APK (`versionCode = 1012`), and verified bit-identical Rust ↔ Kotlin SHA-256 parity across all `10` historical revisions.

- **`v0.10.11`:** Client hotfix update `r35381908` / `r3538223` (`0release_raw_base_package_35381908.bytes` / `0release_default_package_3538223.bytes`: `VStringPool`, `table_data.bytes`, `Static UI KeyConfig`, `StaticPackage`, and `resources.assets` unchanged; `43` updated `default_package` bundles / `859` Texture2Ds scanned with `0` new untranslated JP UI graphics). Registered relocated Cultivation UI bundle `lhj2ipjcrxigsn1vjfrgng.r` in `PC_UI_IMAGE_SPECS` (superseding `bp3a6oozlibqzuxba8g.r`, preserving `tex_cul104001_main_word_01` & `tex_cul101010_startpage01_hz_yuanqi`; `179` EN/ID textures across `33` registered PC bundles at exact `0 B` delta), synced `EXPECTED_RES_REVISION = "35381908"`, translated `+10` new official in-game Cached News announcements (`news_en.bin.gz` / `news_id.bin.gz`: `20` → `30` pages including Minamoto Chiyo's banner, Dev Letter `Ver.1.1` roadmap, Skill Fixes & Apology, Kibo Scout Squad, Profile Card resumption, and Nov 30 – Dec 9 hotfix notes), and bumped Android APK (`versionCode = 1011`).

- **`v0.10.10`:** Major client content update `r35107087` / `r3510740` (`ncyzlg8lnuikgnj4o9zwtw.r`, `1,695,777` entries, `0` middle edits; `Static UI KeyConfig` unchanged) + full `table_data.bytes` (`361` `jp` tables) CN-interned forensic audit + **HideoutGacha** community database cross-check + final live UI graphics sweep. Translated `+3,955` new active `r35107087` `EN`/`ID` strings (Minamoto Chiyo story & Cultivation events, holiday skins/sleigh mount, character grades, skills, achievements, items) and rescued all `43` active CN-interned JP strings (`#652757 演奏家` → `Performer`/`Pemusik`, `#669737 岩甲` → `Rock Plating`/`Lapisan Batu`, `#669804 幽火` → `Ghostfire`, `#1036322 鬼火` → `Oni Fire`/`Api Oni` + aligned `9` `Oni Fire`/`Ghostfire` skill descriptions, `#1024432 爆裂火球` → `Bursting Fireball`, `#1032214 投石` → `Stone Throw`, `#1032657 落石` → `Falling Rock`, `#1035888 暗星` → `Darkstar`, `#1048042 音波` → `Sound Wave`, `#932999 星臨者` → `Starborn`, `#668792 物理防御` → `Physical DEF`/`DEF Fisik`, `#986691 辰王朝` → `Chen Dynasty`/`Dinasti Chen`, `#956050 白英石` → `White Quartz`, `#669802 心眼` → `Mind's Eye`, `#1073857 禁呪` → `Forbidden Spell`, elemental wards `耐火..耐光`, `防御弱化`, `反震`, `pet_dna` genes, and weekdays `一/二/三`) + `#1658194` and fixed `5` Indonesian weekday strings (`#1559968..1559972`), raising verified totals to `80,927` `VStringPool` / `84,533` PC / `84,062` Android (`0` active untranslated JP text strings remaining; `147` glossary terms, `35,968` mentions, `95.8%` EN / `92.5%` ID). Translated the final `7` live JP UI graphics (`BSBattle` `#0266`/`#6158`, `MultiCoopTask` `#7100`/`#1678`, `StarLevel` `#1662`, `4` Cultivation `DXT1/BC1` hover VFX `#0097`–`#0100`), registered relocated `r3510740` UI bundles (`6pf3lsgguo3afs5wpexj2a.r` `HomeProduct` & `w8ovnhnfqac4q9sf64o89a.r` `BSBattle`; `179` EN/ID textures across `32` PC bundles, exact `0 B` delta), synced `EXPECTED_RES_REVISION = "35107087"`, bumped Android APK (`versionCode = 1010`), and verified bit-identical Rust ↔ Kotlin SHA-256 parity across all `9` historical revisions.

- **`v0.10.9`:** Full Cultivation, `Common` & `MainCity` bilingual UI atlas sweep (`27` UI slots across `9` textures): translated all `13` Chiyo `Scenario_Cul104001` labels (`#0363`/`#7110`: `DESTINY`/`TAKDIR`, `GOOD FRIEND`/`SAHABAT`, `DEPARTURE`/`BERANGKAT`, `STREET SHOW`/`PENTAS`, `TRIAL`/`UJIAN`, `JOURNEY ENDED`/`PERJALANAN SELESAI`, `MEMORIES`/`KENANGAN`, `SCORE`/`SKOR`, `NEW`/`BARU`, `LEFT`/`SISA`, `SORTIE 1–3`/`MISI 1–3`), remaining `5` Terara `Scenario` labels (`#7349`/`#5288`: `BLOSSOM BOND`/`IKATAN BUNGA`, `MUNCH`/`NYAM!`, `TRIAL 1–3`/`UJIAN 1–3`), standalone Cultivation start titles (`bp3a6oozlibqzuxba8g.r` `#7079`/`#7080`: `DEPARTURE`/`BERANGKAT`, `ORIGINS`/`FIRASAT`), all `5` `Common` badges (`#0267`/`#6159`: `OBTAINED!`/`DIPEROLEH!`, `TRIAL`/`COBA`, `RARE`/`LANGKA`, `EPIC`/`EPIK`, `LEGEND`/`LEGENDA`), and both `MainCity` labels (`#7099`/`#1677`: `ADVENTURE MAP`/`PETA PETUALANGAN`, `OBTAINED`/`DIPEROLEH`). Expanded `ui_images_{en,id}.bin.gz` to `170` textures across `30` PC bundles (`252` sub-bundles / `278` slots, exact `0 B` delta) and bumped Android APK (`versionCode = 1009`).

- **`v0.10.8`:** Fixed vertical UV-rect clipping on `TRAINING`/`LATIHAN` (`#2424` Terara & `#8186` Chiyo) and `TRIAL`/`UJIAN` (`#2423` & `#8185`) by regenerating compact proportional vertical lettering and refitting strictly inside original JP sprite UV bounds. Added `10` translated Terara `Scenario` SpriteAtlas UI labels across `#7349` (`waqs7vmxzht4xiobwlcyw.r`) & `#5288` (`8ju3gnhu2r6xexlriz5w.r`): `休憩` (`REST`/`REHAT`), `縁起` (`ORIGINS`/`FIRASAT`), `試練` (`TRIAL`/`UJIAN`), `邂逅` (`ENCOUNTER`/`PERTEMUAN`), `巡り合わせ` (`DESTINY`/`TAKDIR`), `遊歴終了` (`JOURNEY ENDED`/`PERJALANAN SELESAI`), `終・了` (`ENDED`/`SELESAI`), `確・定` (`CONFIRM`/`KONFIRMASI`), `得点` (`SCORE`/`SKOR`), and `新` (`NEW`/`BARU`), expanding bilingual PC UI images to `162` textures across `29` PC bundles (`245` sub-bundles / `270` slots, exact `0 B` delta) and bumping Android APK (`versionCode = 1008`).

- **`v0.10.7`:** Client resource update `r3421686` (`sz51p396fgnnjrwmhx9tyq.r` `VStringPool`, `1,668,120` entries, `0` middle edits; `Static UI KeyConfig` unchanged) — translated `+16` new `EN`/`ID` tail strings (`#1668104`–`#1668119`: Dec 17 Chiyo Observation Preview & Grandmaster Maple / challenger Kibo Fight intros), raising verified totals to `76,928` `VStringPool` / `80,534` PC / `80,063` Android (`147` glossary terms, `35,085` mentions, `95.8%` EN / `92.4%` ID). Added translated `HomeScience` SpriteAtlas (`#7097` / `#1675`: `習得完了` & `习得成功` → `MASTERED` / `DIKUASAI`), raising bilingual PC UI images to `160` textures across `27` bundles (`243` sub-bundles / `268` slots, exact `0 B` delta), bumped Android APK (`versionCode = 1007`), and verified bit-identical Rust ↔ Kotlin SHA-256 parity across all `8` historical revisions.

- **`v0.10.6`:** Client resource update `r3386147` (`2ehfsggkj5zn2ax4j3za.r` `VStringPool`, `1,668,079` entries, `0` middle edits; `Static UI KeyConfig` `qdfevq5hs3qgubrgdwoyua.r` unchanged) — translated `+562` new `EN`/`ID` tail strings (`#1667517`–`#1668078`: Chiyo Counter Training event, story chapter recaps & quests, new Kibo eggs & hatching info, UI labels), raising verified totals to `76,912` `VStringPool` / `80,518` PC / `80,047` Android (`147` glossary terms, `35,084` mentions, `95.8%` EN / `92.4%` ID). Registered updated hotfix UI bundle `rj33ghqrzprt095o8qu58w.r` in `PC_UI_IMAGE_SPECS` (`27` bundles / `241` sub-bundles / `266` slots), synced `EXPECTED_RES_REVISION = "3386147"`, bumped Android APK (`versionCode = 1006`), and verified bit-identical Rust ↔ Kotlin SHA-256 parity across all `7` historical revisions.

- **`v0.10.5`:** Applied a 12-category community database review pass (`1,689` unique IDs: `1,595` `vstring_en`, `1,424` `vstring_id`, `34` `static_ui_en`, `36` `static_ui_id`) aligning Kibo Codex/Factors (`207` EN / `161` ID), Kibo & Character Skills (`310` EN / `296` ID), Eggs & Saddles (`61` EN / `10` ID), Soul Essences (`142` EN / `134` ID), Accessories & Equipment Sets/Effects (`85` EN / `98` ID), Combat Keywords & Buffs (`199` EN / `159` ID), Food & Dishes (`305` EN / `305` ID), Fishing & Books (`8` EN / `6` ID), Items (`172` EN / `174` ID), Homestead (`31` EN / `25` ID), Achievements (`75` EN / `56` ID), and Static UI (`34` EN / `36` ID). Repacked `vstring_{en,id}.bin.gz` (`RZV2`, `76,350` entries) and `static_ui_{en,id}.bin.gz` (`3,135` entries) with exact `0 B` delta and verified bit-identical Rust ↔ Kotlin SHA-256 parity across all `6` historical revisions.

- **`v0.10.4`:** Rescued `21` CN-interned Japanese UI strings from `VStringPool` (`id < 1,495,181`): Equipment/Kibo filter labels (`#637676` `紫`, `#637680` `金`, `#650942` `火`, `#636364` `地`, `#636362` `木`, `#650946` `水`, `#636357` `雷`, `#650947` `光`) + `13` companion UI terms (`#1000602` `加工`, `#668666` `物理`, `#668668` `魔法`, `#704537` `小`, `#704539` `大`, `#857649` `武器`, `#854085` `表情`, `#886288` `特殊`, `#924270` `耐性`, `#637721` `免疫`, `#616992` `中毒`, `#1061566` `追加`, `#646334` `15秒`), raising totals to `76,350` `VStringPool` / `79,956` PC / `79,485` Android. Added deterministic small-span Slack Relocation fallback (`<= 64` matched IDs) in both Rust (`patch_engine.rs`) & Kotlin (`PatchEngine.kt`) with bit-identical SHA-256 parity verified across all `6` historical revisions.

- **`v0.10.3`:** Desktop UI dock redesign — replaced the overflowing `.dock-cta-card` box (`99px` inside `96px` dock) with a sleek frosted-glass floating `#pcOptsFloat` pill bar (`PC` badge + `UI images · EN/ID ?` + divider + `Compact font ?`, auto-hidden on Android and excluded from frameless window drag) positioned at the bottom-right of `.hero-canvas`; slimmed `--dock-h` to `84px`, matched `Translate News` and `Install Patch` button heights (`42px`), and widened `.path-strip` (`max-width: 264px`).

- **`v0.10.2`:** Full 80,113-record bilingual audit pass across all 5 stores (`VStringPool`: `5,088` EN + `3,409` ID updated; `Static UI`: `95` EN + `34` ID updated; `Cached news` EN/ID; `PC SDK` `resources_diff.bin.gz`; `PC UI textures` EN/ID). Fixed `183` shifted/dropped-`<ruby>` dialogues, `248` EN / `295` ID broken escapes, numeric/scaling/element-leak errors, missing `#` in `<color=#ffa200>`, SDK `2–16` limit & `Contact Support`, and `5` audited UI atlases/banners (`#5474` `LACERATION`/`LUKA ROBEK`, `#8158`/`#8161` `OUTFIT PICK!`/`KOSTUM PILIHAN`, `#0121` `D O N E`/`U S A I`, `#7098` `NEXON`/Hangul removal). Standardized official publisher proper nouns (characters, `21` Kibos, `14` regions/camps, `6` Kibo taxonomy classes/families), `49` map labels, and core gameplay terms (`Star Sense`, `Sigil`, `Gene`, `Starvein` vs `Source Vein`, `Non-Elemental`, `Astral Skill`/`Star Resonance Skill`/`Star Flash Skill`, `Clear Land`). Expanded `glossary-index.json` & `GLOSSARY.md` from `78` → `147` canonical terms (`98.0%` EN / `93.5%` ID consistency) and synced Rust & Kotlin bit-identical SHA-256 hashes across all `6` historical revisions.
- **`v0.10.1`:** Added bilingual experimental-feature confirmation modal (`EN` & `ID`) when enabling `UI images · EN` / `Gambar UI · ID` (Cancel keeps unchecked; Enable persists preference; unchecking stays instant), synced `?` tooltip wording, and compacted documentation & release notes.
- **`v0.10.0`:** Graduated bilingual **Translated UI Images** (`ui_images_en.bin.gz` `15.60 MB`, `ui_images_id.bin.gz` `15.42 MB` — `144` source PNGs → `158` packed `RZIMG2` BC7/DXT5/RGBA32 textures each across `26` PC bundles / `240` sub-bundles / `265` texture slots, exact `0 B` delta with `_ENPatchBackup\*.original` backups & `Rollback JP`) from Test Channel to Stable. Covers in-combat floating status words (`#5474`), event/gacha/story title logos (*Ashes of Evanescence*, *Kibo Scout Squad*, *War Songs of Elder Spirits*, *Sprouting Journey*, *Peach Jade*, *Festival of Spirits*, *Blades Ring Out!*, *Gift of the Star Sea*, *Shaman's Notes*, *Sozanka Mythology*, *Legend of the Great Wolf*, *Fleece Street News*, *Lumi's Guidance*, *Companion Quest*), *AZUR PROMILIA* login atlas (`#7098`), *Bond Up!* / `Favorability`, curved World Difficulty badges (`#0368`), Raising calligraphy & `0–5` brush numerals, `SpriteAtlas` stamps (`PetGene`, `PetEvo`, `PlayerCardPage`, `EntrustTask`, `HomeDormitory`, `ActivityMain`, `AGE ADVISORY`), and event-intro FX tiles. Added `Stable` / `Test` update channel selector (default `Stable`).
- **`v0.9.11`:** Client update `r3330236` (`jyr8qxgmluy9lgtxnza8jw.r` `VStringPool`, `1,667,468` entries; `qdfevq5hs3qgubrgdwoyua.r` `Static UI KeyConfig`, `sub=83,011 B`) — `+148` new `EN`/`ID` strings (`76,329` `VStringPool` / `79,935` PC / `79,464` Android), synced `EXPECTED_RES_REVISION`, and verified bit-identical Rust & Kotlin SHA-256 parity.
- **`v0.9.10`:** Automatic rollback to Original JP before re-patching across PC, Android ADB, and Android APK (including Compact Font cleanup & stale backup refresh on client updates).
- **`v0.9.9`:** Added `4` newly posted cached announcements (`20` HTML pages total in `HTTPCache` + `Library v3`) with incremental news backup safeguard.
- **`v0.9.8`:** Client hotfix `r3299062` (`2sgfgjqifruezn3teloqq.r`, `1,667,310` entries) verification, sync & SHA-256 parity tests.
- **`v0.9.7`:** Dynamic Time-of-Day Launcher Sky (`Morning` `05–10`, `Day` `11–15`, `Evening` `16–18`, `Night` `19–04`, `0.75s` crossfade, manual lock selector in **Files**).
- **`v0.9.6`:** Terminology standardization (`1,200+` strings: `Star Blessing`, `Equipment`, `Attunement`, `Mounts` vs `Vehicles`, 9 Farm Professions), `VStringPool` Slack Allocator for interned `元素` (`Elemental` / `Elemen`), and `r3283940` hotfix sync with delta-update original JP recovery.
- **`v0.9.5`:** Dedicated Android APK `Shizuku` navigation tab with live status dot, 1-tap Open/Authorize buttons, FAQ, and auto-refresh on resume.
- **`v0.9.4`:** Compact Font `?` info tooltip (`EN` & `ID`), GitHub CodeQL, Dependabot, OpenSSF Scorecard, automated ClamAV release scans, VirusTotal links, `SECURITY.md`, and `node tools/verify-resources.mjs`.
- **`v0.9.3`:** Removed `167` raw percentage `<size=NN%>` tags across `Static UI` & `VStringPool` (`EN`/`ID`) and fixed duplicated Indonesian label.
- **`v0.9.2`:** Optional `Compact font (PC Only)` (`Barlow Semi Condensed`, CJK-safe, `0 B` delta) and 2-line loading tip wrapping.
- **`v0.9.1`:** Single-line Gacha button fit fixes, `2s` Shizuku `UserService` polling + HyperOS/ColorOS guidance, and `README_ID.md`.
- **`v0.9.0`:** Hotfix-proof Universal Engine — dynamic `.r` auto-discovery (`VStringPool` + Unity CAB `Static UI`), `RZV2` `FNV-1a64` content-hash dynamic span repacking, smart hotfix sync, and `+2,125` `r3273853`/`r3273851` strings.
- **`v0.8.1` / `v0.8.0` / `v0.7.x`:** Live process-guard button locking, Bring Your Own Language Pack (`BYOL` `.json` loader + `validate-pack.mjs`), combat timing terminology overhaul (`Perfect Guard` / `Perfect Parry` / `Perfect Dodge`), `3,362` official glossary terms, and standalone `100%` non-root Android APK (Shizuku / SAF / Direct).

</details>

---

## Disclaimer

This repository is strictly an **educational project** created to study binary serialization, compression, and localization tooling. No copyrighted or proprietary assets are distributed here.
