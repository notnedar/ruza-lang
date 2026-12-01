# Ruza-Lang Glossary & Vocabulary Consistency Index (`v0.9.10`)

Indexed directly against **`79,316` trilingual strings** (`76,181` `VStringPool` + `3,135` `Static UI KeyConfig`) across [`patches/full-en-3219598.json`](patches/full-en-3219598.json), [`patches/full-id-3219598.json`](patches/full-id-3219598.json), [`patches/static-ui-en-3219598.json`](patches/static-ui-en-3219598.json), and [`patches/static-ui-id-3219598.json`](patches/static-ui-id-3219598.json).

- **Indexed Canonical Terms:** `78` across `9` categories (`27,186` total cross-corpus occurrences)
- **Weighted Cross-Corpus Consistency:** **`98%` EN** · **`97%` ID**
- **Machine-Readable Raw Data:** [`patches/glossary-index.json`](patches/glossary-index.json) (verify anytime with `node tools/index-glossary.mjs --verify`)

## Core System & Progression

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| アズールプロミリア | **Azur Promilia** | **Azur Promilia** | 13 | 100.0% | 100.0% | `vstring:1496230`, `vstring:1496234`, `vstring:1519040` |
| プロミリア | **Promilia** | **Promilia** | 103 | 99.0% | 100.0% | `vstring:1496230`, `vstring:1496234`, `vstring:1498659` |
| 星臨者 | **Starborn** | **Starborn** | 2230 | 97.9% | 97.8% | `vstring:1495768`, `vstring:1496386`, `vstring:1496438` |
| キボ | **Kibo** | **Kibo** | 4245 | 99.5% | 99.7% | `vstring:1504605`, `static_ui:A129BAD1`, `vstring:1495194` |
| キボファイト | **Kibo Fight** | **Kibo Fight** | 377 | 100.0% | 99.2% | `vstring:1510001`, `static_ui:5C5219C0`, `vstring:1496325` |
| アニマ | **Anima** | **Anima** | 217 | 99.1% | 98.6% | `vstring:1504448`, `static_ui:49DE5EC4`, `vstring:1496610` |
| スターリンク | **Starlink** | **Starlink** | 458 | 99.1% | 99.3% | `vstring:1504630`, `vstring:1495966`, `vstring:1495968` |
| 星祝 | **Star Blessing** | **Star Blessing** | 189 | 100.0% | 100.0% | `vstring:1503143`, `vstring:1496080`, `vstring:1496082` |
| 原初の潮 | **Primordial Tide** | **Primordial Tide** | 36 | 100.0% | 97.2% | `vstring:1502156`, `vstring:1496608`, `vstring:1496619` |
| 聖樹の楔 | **Sacred Tree Wedge** | **Pasak Pohon Suci / Sacred Tree Wedge** | 102 | 100.0% | 73.5% | `vstring:1503924`, `vstring:1527495`, `vstring:1527496` |
| 共鳴 | **Resonance / Attunement** | **Resonansi / Attunement** | 226 | 80.1% | 77.9% | `vstring:1495193`, `vstring:1495374`, `vstring:1495375` |

## Items, Currencies & Loot

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| アイテム | **Item** | **Item** | 270 | 97.0% | 99.6% | `vstring:1504450`, `static_ui:DE24BFB7`, `vstring:1495898` |
| 秘虹晶 | **Astral Gem** | **Astral Gem** | 21 | 100.0% | 100.0% | `vstring:1504669`, `vstring:1509986`, `vstring:1509994` |
| 恩恵石 | **Boonstone** | **Boonstone** | 72 | 100.0% | 100.0% | `vstring:1562813`, `vstring:1495745`, `vstring:1495746` |
| 流光の欠片 | **Starlight Shard** | **Pecahan Cahaya Aliran / Serpihan Cahaya Alir** | 17 | 88.2% | 47.1% | `vstring:1504825`, `vstring:1511566`, `vstring:1511570` |
| ユニ | **Uni** | **Uni** | 328 | 78.4% | 90.5% | `vstring:1504671`, `vstring:1502149`, `vstring:1507276` |
| レシピ | **Recipe** | **Resep** | 124 | 100.0% | 96.0% | `vstring:1512965`, `vstring:1502855`, `vstring:1504221` |
| 宝箱 | **Treasure Chest / Chest** | **Peti Harta / Peti** | 133 | 99.2% | 97.0% | `vstring:1510822`, `vstring:1496010`, `vstring:1496012` |
| スタミナ薬 | **Stamina Potion** | **Ramuan Stamina / Potion Stamina** | 5 | 100.0% | 100.0% | `static_ui:18FE9BB6`, `static_ui:3BDD4A25`, `static_ui:79B03DDE` |

## Skills, Combat & Timing

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| スキル | **Skill** | **Skill** | 2061 | 100.0% | 99.5% | `vstring:1504835`, `static_ui:699143B1`, `vstring:1495194` |
| 星極スキル | **Astral Skill** | **Astral Skill / Star Skill** | 188 | 83.5% | 61.2% | `vstring:1519380`, `vstring:1495210`, `vstring:1495229` |
| 星響スキル | **Star Resonance Skill** | **Star Resonance Skill** | 216 | 94.0% | 79.2% | `vstring:1510305`, `static_ui:BE9A7AEA`, `vstring:1495208` |
| 通常攻撃 | **Normal Attack** | **Serangan Normal / Normal Attack** | 215 | 91.6% | 91.2% | `vstring:1496978`, `static_ui:0FDF0266`, `vstring:1495190` |
| チャージ攻撃 | **Charged Attack** | **Charged Attack / Serangan Charge** | 293 | 100.0% | 64.5% | `vstring:1496980`, `vstring:1495190`, `vstring:1495202` |
| ファイアボール | **Fireball** | **Bola Api / Fireball** | 54 | 100.0% | 100.0% | `vstring:1523144`, `vstring:1497642`, `vstring:1497650` |
| 火球 | **Fireball** | **Bola Api** | 12 | 100.0% | 100.0% | `vstring:1523145`, `vstring:1523147`, `vstring:1523148` |
| ブレイク | **Break** | **Break** | 288 | 97.2% | 100.0% | `vstring:1496984`, `vstring:1495186`, `vstring:1495198` |
| アーマーブレイク | **Armor Break** | **Armor Break** | 22 | 100.0% | 100.0% | `vstring:1497762`, `vstring:1526494`, `vstring:1526495` |
| ジャストガード | **Perfect Guard** | **Perfect Guard** | 40 | 100.0% | 100.0% | `vstring:1526784`, `vstring:1496401`, `vstring:1496403` |
| ジャストパリィ | **Perfect Parry** | **Perfect Parry** | 33 | 97.0% | 100.0% | `vstring:1526827`, `vstring:1496401`, `vstring:1496403` |
| ジャスト回避 | **Perfect Dodge** | **Perfect Dodge** | 18 | 88.9% | 100.0% | `vstring:1510370`, `vstring:1496395`, `vstring:1496397` |

## Stats & Attributes

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 攻撃力 | **ATK / Attack** | **ATK / Serangan** | 1823 | 99.9% | 99.8% | `vstring:1495586`, `static_ui:067F5283`, `vstring:1495590` |
| 防御力 | **DEF / Defense** | **DEF / Pertahanan** | 625 | 99.8% | 100.0% | `vstring:1495611`, `vstring:1495262`, `vstring:1495264` |
| 会心率 | **Crit Rate** | **Crit Rate** | 490 | 100.0% | 99.8% | `vstring:1495594`, `vstring:1495188`, `vstring:1495222` |
| 会心ダメージ | **Crit DMG** | **Crit DMG** | 284 | 99.3% | 98.9% | `vstring:1495595`, `vstring:1495188`, `vstring:1495190` |
| 属性ダメージ | **Elemental DMG** | **DMG Elemen** | 2467 | 98.3% | 100.0% | `vstring:1495182`, `vstring:1495184`, `vstring:1495196` |

## 9 Elements

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 火属性 | **Fire** | **Api** | 431 | 100.0% | 100.0% | `vstring:1505084`, `vstring:1495184`, `vstring:1495196` |
| 水属性 | **Water** | **Air** | 300 | 100.0% | 100.0% | `vstring:1505091`, `vstring:1495603`, `vstring:1495623` |
| 風属性 | **Wind** | **Angin** | 334 | 100.0% | 100.0% | `vstring:1505085`, `vstring:1495182`, `vstring:1495196` |
| 地属性 | **Earth** | **Tanah** | 282 | 100.0% | 100.0% | `vstring:1505087`, `vstring:1495214`, `vstring:1495600` |
| 雷属性 | **Lightning / Thunder** | **Petir** | 339 | 97.1% | 98.8% | `vstring:1505092`, `vstring:1495604`, `vstring:1495615` |
| 氷属性 | **Ice** | **Es** | 264 | 100.0% | 100.0% | `vstring:1505089`, `vstring:1495602`, `vstring:1495618` |
| 木属性 | **Wood** | **Kayu** | 291 | 100.0% | 97.6% | `vstring:1505088`, `vstring:1495601`, `vstring:1495625` |
| 光属性 | **Light** | **Cahaya** | 245 | 95.9% | 100.0% | `vstring:1505093`, `vstring:1495212`, `vstring:1495214` |
| 闇属性 | **Dark** | **Kegelapan / Gelap** | 282 | 91.5% | 99.6% | `vstring:1505094`, `vstring:1495218`, `vstring:1495606` |

## Status Effects

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 燃焼 | **Burn** | **Terbakar / Bakar** | 43 | 88.4% | 76.7% | `vstring:1497067`, `vstring:1496658`, `vstring:1497158` |
| 凍結 | **Frozen / Freeze** | **Beku** | 51 | 88.2% | 82.4% | `vstring:1497481`, `vstring:1497479`, `vstring:1497480` |
| 感電 | **Electrocuted / Shock** | **Tersengat / Setrum** | 37 | 100.0% | 91.9% | `vstring:1497249`, `vstring:1505360`, `vstring:1521155` |
| 腐食 | **Corrosion** | **Korosi** | 66 | 100.0% | 100.0% | `vstring:1497280`, `vstring:1525875`, `vstring:1525876` |
| 裂傷 | **Laceration** | **Luka Robek / Robek** | 33 | 100.0% | 90.9% | `vstring:1497385`, `vstring:1497677`, `vstring:1497679` |
| 湿潤 | **Wet** | **Basah** | 14 | 100.0% | 100.0% | `vstring:1525823`, `vstring:1525824`, `vstring:1525855` |
| 麻痺 | **Paralyzed / Paralysis** | **Lumpuh** | 25 | 100.0% | 96.0% | `vstring:1497473`, `vstring:1505137`, `vstring:1525545` |
| 束縛 | **Bind / Bound** | **Terikat / Ikat** | 33 | 72.7% | 63.6% | `vstring:1497602`, `vstring:1510944`, `vstring:1526083` |

## Farm & Life Professions

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 農園 | **Farm** | **Ladang** | 718 | 99.9% | 97.2% | `vstring:1504613`, `static_ui:mainMenu_home`, `vstring:1495291` |
| 開墾 | **Kindling / Clearing** | **Pembukaan Lahan** | 58 | 67.2% | 27.6% | `vstring:1559019`, `static_ui:7EF5043D`, `vstring:1495785` |
| クラフト | **Crafting / Craft** | **Craft** | 20 | 90.0% | 50.0% | `vstring:1495260`, `vstring:1495941`, `vstring:1495942` |
| 伐採 | **Logging / Chop** | **Penebangan / Tebang** | 43 | 93.0% | 88.4% | `vstring:1504616`, `vstring:1495865`, `vstring:1495866` |
| 水やり | **Watering** | **Penyiraman / Siram** | 41 | 100.0% | 73.2% | `vstring:1512709`, `static_ui:017560E0`, `vstring:1495925` |
| 採掘 | **Mining** | **Pertambangan / Tambang** | 49 | 91.8% | 46.9% | `vstring:1495871`, `vstring:1495872`, `vstring:1495874` |
| 鍛造 | **Forging** | **Penempaan / Tempa** | 28 | 92.9% | 92.9% | `vstring:1512746`, `vstring:1495361`, `vstring:1495937` |

## Characters & Factions

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| スーニヤ | **Sunya** | **Sunya** | 332 | 99.1% | 94.3% | `vstring:1496797`, `vstring:1503922`, `vstring:1505281` |
| フリス | **Frith / Fleece** | **Frith / Fleece** | 1052 | 99.8% | 99.3% | `vstring:1496630`, `vstring:1495687`, `vstring:1495688` |
| シャルル | **Charlulu** | **Charlulu** | 669 | 86.8% | 96.6% | `vstring:1529573`, `vstring:1495673`, `vstring:1495674` |
| テララ | **Terara** | **Terara** | 597 | 99.0% | 99.7% | `vstring:1498214`, `static_ui:262E372A`, `vstring:1496491` |
| ルルカ | **Luruka** | **Luruka** | 651 | 97.1% | 94.0% | `vstring:1498217`, `static_ui:E5A0E335`, `vstring:1496495` |
| アビィ | **Abby** | **Abby** | 499 | 98.0% | 99.4% | `vstring:1498211`, `vstring:1495760`, `vstring:1496507` |
| 寒悠悠 | **Han Youyou** | **Han Youyou** | 133 | 99.2% | 97.7% | `vstring:1498183`, `vstring:1496497`, `vstring:1496648` |
| 塗山小玉 | **Tushan Xiaoyu** | **Tushan Xiaoyu** | 116 | 100.0% | 100.0% | `vstring:1498193`, `vstring:1495762`, `vstring:1496511` |
| シンフォーリア | **Symphoria** | **Symphoria** | 332 | 99.4% | 98.8% | `vstring:1498205`, `static_ui:599743C3`, `vstring:1496493` |
| ロミミ | **Romimi** | **Romimi** | 37 | 100.0% | 100.0% | `vstring:1507351`, `vstring:1507352`, `vstring:1507353` |
| パリリ | **Pariri** | **Pariri** | 43 | 100.0% | 100.0% | `vstring:1507343`, `vstring:1507344`, `vstring:1507345` |
| シロロ | **Shiroro** | **Shiroro** | 101 | 98.0% | 100.0% | `vstring:1507339`, `vstring:1507604`, `vstring:1507606` |

## UI Actions & Modes

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| キャンセル | **Cancel** | **Batal** | 58 | 91.4% | 20.7% | `vstring:1558043`, `static_ui:3186527E`, `vstring:1511026` |
| 詳細 | **Details** | **Detail** | 86 | 98.8% | 79.1% | `vstring:1504518`, `static_ui:115A59F3`, `vstring:1498524` |
| ショップ | **Shop** | **Toko** | 128 | 100.0% | 96.1% | `vstring:1504654`, `static_ui:2C7B38D6`, `vstring:1495769` |
| クイック編成 | **Quick Party / Quick Formation** | **Tim Cepat / Formasi Cepat** | 5 | 100.0% | 100.0% | `vstring:1554624`, `static_ui:AAFE89E1`, `vstring:1554625` |
| 星灯り交換所 | **Starlight Exchange** | **Toko Cahaya Bintang / Starlight Exchange** | 15 | 100.0% | 60.0% | `vstring:1503898`, `vstring:1504826`, `vstring:1511567` |
| プロミリア漫遊記 | **Promilia Travelogue** | **Kronik Penjelajahan Promilia** | 10 | 100.0% | 40.0% | `vstring:1519524`, `vstring:1517204`, `vstring:1517205` |

## Repeated Standalone UI Vocabulary

Exact short UI strings appearing multiple times across `VStringPool` & `Static UI KeyConfig`:

| JP String | Count | English Raw Values (`patches/*-en-*`) | Indonesian Raw Values (`patches/*-id-*`) | Raw Keys |
| :--- | ---: | :--- | :--- | :--- |
| 未獲得 | 7 | `Unobtained` (2x), `Locked` (5x) | `Belum Didapatkan` (1x), `Belum Didapat` (1x), `Terkunci` (5x) | `vstring:1559577`, `static_ui:2B9220CC`, `static_ui:5DE39B67`, `static_ui:63FDBFA7`, `static_ui:BF3C6A10`, `static_ui:1DD67F0D` |
| 未解放 | 7 | `Locked` (7x) | `Belum terbuka` (1x), `Belum Terbuka` (4x), `Belum Dibuka` (2x) | `vstring:1502133`, `static_ui:38DB6801`, `static_ui:2FCBCE2B`, `static_ui:AFEB931E`, `static_ui:C61EB884`, `static_ui:EABC9B5B` |
| 装備中 | 7 | `Equipped` (7x) | `Terpasang` (1x), `Dipakai` (6x) | `vstring:1554544`, `static_ui:39F39A4F`, `static_ui:5623D539`, `static_ui:78BF126A`, `static_ui:78BF126A+1`, `static_ui:8D494593` |
| キャンセル | 6 | `Cancel` (6x) | `Batal` (6x) | `vstring:1558043`, `static_ui:3186527E`, `static_ui:4C347E95`, `static_ui:625FB26B`, `static_ui:625FB26B+1`, `static_ui:625FB26B+2` |
| 確認 | 6 | `Confirm` (6x) | `Konfirmasi` (6x) | `vstring:1519035`, `static_ui:CB185163+1`, `static_ui:02D9819D`, `static_ui:02D9819D+1`, `static_ui:CB185163`, `static_ui:E83A256E` |
| プレイヤー名 | 5 | `Player Name` (5x) | `Nama Pemain` (5x) | `vstring:1504632`, `static_ui:4422C323`, `static_ui:AB581AA0`, `static_ui:4B3EDBB3`, `static_ui:AE73A76A` |
| レベルアップ | 5 | `Level Up` (5x) | `Naik Level` (4x), `Level Up` (1x) | `vstring:1558048`, `static_ui:87A71736`, `static_ui:947D5155`, `static_ui:9FB475AF`, `static_ui:E643C719` |
| 主人公のアクセサリーx1 ↵ スタミナ薬x3 | 5 | `Protagonist Accessory x1 ↵ Stamina Potion x3` (5x) | `Aksesoris Protagonis x1 ↵ Ramuan Stamina x3` (3x), `Aksesoris Protagonis x1 ↵ Potion Stamina x3` (2x) | `static_ui:18FE9BB6`, `static_ui:3BDD4A25`, `static_ui:79B03DDE`, `static_ui:DBECD66E`, `static_ui:F1DF0036` |
| 再挑戦 | 5 | `Retry` (5x) | `Coba Lagi` (5x) | `vstring:1558068`, `static_ui:31878984`, `static_ui:992368D9`, `static_ui:C424F672`, `static_ui:E265E9B6` |
| 売り切れ | 5 | `Sold Out` (5x) | `Habis Terjual` (4x), `Habis` (1x) | `vstring:1558576`, `static_ui:B45FA480`, `static_ui:ui_good_sold_out`, `static_ui:9789EA3D`, `static_ui:B12876C8` |
| 詳細 | 5 | `Details` (5x) | `Detail` (5x) | `vstring:1504518`, `static_ui:115A59F3`, `static_ui:4B10B4A7`, `static_ui:975E2A9C`, `static_ui:F26225BD` |
| 【未定】 | 4 | `[TBD]` (4x) | `[TBD]` (4x) | `static_ui:34BCD12A`, `static_ui:6C619074`, `static_ui:A8216F04`, `static_ui:A8B3B041` |
| お試し | 4 | `Trial` (4x) | `Uji Coba` (4x) | `vstring:1561916`, `static_ui:01285E09`, `static_ui:E42D27AD`, `static_ui:AF8B06F2` |
| クイック編成 | 4 | `Quick Formation` (1x), `Quick Party` (3x) | `Tim Cepat` (2x), `Susunan Tim Cepat` (1x), `Formasi Cepat` (1x) | `vstring:1554624`, `static_ui:AAFE89E1`, `static_ui:7F195F95`, `static_ui:B13EA6DF` |
| このエリアにドラッグ | 4 | `Drag to this area` (4x) | `Seret ke area ini` (4x) | `static_ui:3046D0E9+3`, `static_ui:3046D0E9`, `static_ui:3046D0E9+1`, `static_ui:3046D0E9+2` |
| ショップ | 4 | `Shop` (4x) | `Toko` (4x) | `vstring:1504654`, `static_ui:2C7B38D6`, `static_ui:BB106506`, `static_ui:F303C10A` |
| モルフォーレ | 4 | `Morphore` (2x), `Morphorette` (1x), `Morphoray` (1x) | `Morphole` (2x), `Morpholou` (1x), `Morpholette` (1x) | `vstring:1501005`, `static_ui:3C3DF78D`, `static_ui:77C89F3E`, `static_ui:7022DAFB` |
| 保存 | 4 | `Save` (4x) | `Simpan` (4x) | `vstring:1558045`, `static_ui:1A32C172`, `static_ui:BA0C5680`, `static_ui:BE5FBBE3` |
| 報酬の受け取りに必要な消費 | 4 | `Consumption required to claim rewards` (2x), `Required consumption to claim rewards` (1x), `Consumption Required for Reward Claim` (1x) | `Konsumsi yang diperlukan untuk menerima hadiah` (1x), `Konsumsi yang diperlukan untuk mengklaim hadiah` (1x), `Konsumsi yang Dibutuhkan untuk Menerima Hadiah` (1x), `Konsumsi yang Diperlukan untuk Menerima Hadiah` (1x) | `vstring:1561195`, `static_ui:6565793C`, `static_ui:D18AC191`, `static_ui:E1C74B43` |
| 完了 | 4 | `Complete` (4x) | `Selesai` (4x) | `vstring:1558302`, `static_ui:68B6C810`, `static_ui:769D88E4`, `static_ui:FAD5222C` |
| 推奨 | 4 | `Rec.` (4x) | `Saran` (4x) | `vstring:1519161`, `static_ui:3F981012`, `static_ui:3F981012+1`, `static_ui:3F981012+2` |
| 攻撃 | 4 | `Attack` (4x) | `ATK` (2x), `Serangan` (1x), `Serang` (1x) | `vstring:1496799`, `static_ui:252DB55F`, `static_ui:33781E80`, `static_ui:504DDFD2` |
| 普通 | 4 | `Normal` (4x) | `Biasa` (1x), `Normal` (3x) | `vstring:1506909`, `static_ui:1438221E`, `static_ui:35242CFF`, `static_ui:8E1AE2AD` |
| 装備 | 4 | `Equipment` (1x), `Equip` (3x) | `Equipment` (1x), `Equip` (3x) | `vstring:1504449`, `static_ui:15DC305A`, `static_ui:642817A2`, `static_ui:6F912673` |
| 通常攻撃 | 4 | `Normal Attack` (4x) | `Serangan Normal` (4x) | `vstring:1496978`, `static_ui:0FDF0266`, `static_ui:E5FE3E9A`, `static_ui:26B86990` |
| アーチャー | 3 | `Archer` (3x) | `Archer` (1x), `Pemanah` (2x) | `vstring:1558211`, `static_ui:9C5D9E78`, `static_ui:9F6EABF8` |
| おすすめ | 3 | `Rec.` (3x) | `Saran` (3x) | `vstring:1519163`, `static_ui:C7F5B956`, `static_ui:69D2660B` |
| お別れ | 3 | `Farewell` (2x), `Parting` (1x) | `Perpisahan` (2x), `Berpisah` (1x) | `vstring:1504521`, `static_ui:D631D8A5`, `static_ui:FF954F0A` |
| キボ | 3 | `Kibo` (3x) | `Kibo` (3x) | `vstring:1504605`, `static_ui:A129BAD1`, `static_ui:A1650D81` |
| キボファイト | 3 | `Kibo Fight` (3x) | `Kibo Fight` (3x) | `vstring:1510001`, `static_ui:5C5219C0`, `static_ui:E4095126` |
| キャバード大集合 | 3 | `Cavard Gathering` (1x), `Cabard Gathering` (2x) | `Kumpulan Cabard` (1x), `Kumpul Akbar Cabard` (2x) | `static_ui:6BF9679A`, `static_ui:5ADDA77C`, `static_ui:FF1ACA58` |
| キャラクター | 3 | `Character` (3x) | `Karakter` (3x) | `vstring:1504642`, `static_ui:464F3D4E`, `static_ui:57F61957` |
| クイック選択 | 3 | `Quick Select` (3x) | `Pilihan Cepat` (3x) | `vstring:1558252`, `static_ui:0537A64D`, `static_ui:1B054B19` |
| クリア | 3 | `Clear` (3x) | `Selesai` (1x), `Clear` (2x) | `vstring:1556821`, `static_ui:288F0C40`, `static_ui:4CA7731F` |
| このキボはまだ獲得していません。 | 3 | `You have not obtained this Kibo yet.` (2x), `This Kibo has not been acquired yet.` (1x) | `Kibo ini belum didapatkan.` (1x), `Kibo ini belum diperoleh.` (2x) | `vstring:1560117`, `static_ui:E1AA8F5D`, `static_ui:4F39A235` |
| コンテンツ解放 | 3 | `Content Unlocked` (2x), `Content Unlock` (1x) | `Buka Konten` (1x), `Membuka Konten` (1x), `Konten Terbuka` (1x) | `vstring:1560822`, `static_ui:9388E637`, `static_ui:0339B7FA` |
| サプライズ | 3 | `Surprise` (3x) | `Kejutan` (3x) | `vstring:1505032`, `static_ui:BA280CDA`, `static_ui:BA8E1A9A` |
| スキップ | 3 | `Skip` (3x) | `Lewati` (3x) | `vstring:1559944`, `static_ui:92636E8C`, `static_ui:95390B1C` |
| スタミナ | 3 | `Stamina` (3x) | `Stamina` (3x) | `vstring:1561405`, `static_ui:087FFA94`, `static_ui:FD5F3954` |
| スタンド | 3 | `Stand` (3x) | `Stand Pajangan` (1x), `Stan` (2x) | `vstring:1558080`, `static_ui:01820770`, `static_ui:8266A6AE` |
| ステータス | 3 | `Stats` (3x) | `Statistik` (3x) | `vstring:1665106`, `static_ui:3EFC50E5`, `static_ui:7211E045` |
| ストッキングの透明度 | 3 | `Stocking Transparency` (2x), `Stocking Opacity` (1x) | `Transparansi Stoking` (3x) | `vstring:1558145`, `static_ui:26F0741B`, `static_ui:BAB7B56A` |
| すべて | 3 | `All` (3x) | `Semua` (3x) | `vstring:1504586`, `static_ui:0F54D2FF`, `static_ui:A8B0C204` |
| パック内容 | 3 | `Pack Contents` (3x) | `Isi Paket` (3x) | `vstring:1560250`, `static_ui:54B464DE`, `static_ui:AECEE7DE` |
| ピックアップに指定するアニマを1つ選ぶ | 3 | `Choose 1 Anima to designate as pickup` (1x), `Select one Anima to specify for rate-up` (1x), `Select 1 Anima to specify for rate-up` (1x) | `Pilih 1 Anima untuk ditentukan sebagai Pilihan Utama.` (1x), `Pilih 1 Anima untuk ditentukan sebagai pilihan utama` (1x), `Pilih 1 Anima untuk ditentukan sebagai Pick-up` (1x) | `vstring:1663644`, `static_ui:5F8A70DB`, `static_ui:4BE02EA1` |
| ファイトリーグ | 3 | `Fight League` (1x), `Kibo Fight` (2x) | `Kibo Fight` (3x) | `vstring:1509874`, `static_ui:1ADF4E99`, `static_ui:1F4A41E7` |
| フィルター | 3 | `Filter` (3x) | `Filter` (3x) | `vstring:1521746`, `static_ui:807D41C3`, `static_ui:C2FE6253` |
| プリセット | 3 | `Preset` (3x) | `Preset` (1x), `Prasetel` (2x) | `vstring:1558178`, `static_ui:05B8CE8B+1`, `static_ui:9CDFCE42` |
| プレイヤーが操作中…… | 3 | `Player operating...` (3x) | `Pemain sedang mengoperasikan...` (3x) | `static_ui:E5D48CA7`, `static_ui:E5D48CA7+1`, `static_ui:E5D48CA7+2` |
| プレゼント | 3 | `Gift` (3x) | `Hadiah` (3x) | `vstring:1504602`, `static_ui:117F5CEF`, `static_ui:FD735E8A` |

## Raw Data String Examples (Ctrl+F in `patches/`)

| Term | Store / ID | Original JP | Patched EN | Patched ID |
| :--- | :--- | :--- | :--- | :--- |
| アズールプロミリア → **Azur Promilia** | `vstring:1496230` | Oh、アズールプロミリアラブ | Oh, Azur Promilia Love | Oh, Azur Promilia Cinta Kuberikan |
| プロミリア → **Promilia** | `vstring:1496230` | Oh、アズールプロミリアラブ | Oh, Azur Promilia Love | Oh, Azur Promilia Cinta Kuberikan |
| 星臨者 → **Starborn** | `vstring:1495768` | 『星臨者の広く知られた千の偉大な事実』を読む | Read "A Thousand Widely Known Great Facts About the Starborn" | Membaca 'Seribu Fakta Hebat Starborn yang Dikenal Luas' |
| キボ → **Kibo** | `vstring:1504605` | キボ | Kibo | Kibo |
| キボファイト → **Kibo Fight** | `vstring:1510001` | キボファイト | Kibo Fight | Kibo Fight |
| アニマ → **Anima** | `vstring:1504448` | アニマ | Anima | Anima |
| スターリンク → **Starlink** | `vstring:1504630` | スターリンク | Starlink | Starlink |
| 星祝 → **Star Blessing** | `vstring:1503143` | 星祝 | Star Blessing | Star Blessing |
| 原初の潮 → **Primordial Tide** | `vstring:1502156` | 原初の潮 | Primordial Tide | Primordial Tide |
| 聖樹の楔 → **Sacred Tree Wedge** | `vstring:1503924` | 聖樹の楔 | Sacred Tree Wedge | Pasak Pohon Suci |
| 共鳴 → **Resonance / Attunement** | `vstring:1495193` | 共鳴 | Resonance | Resonansi |
| アイテム → **Item** | `vstring:1504450` | アイテム | Item | Item |
| 秘虹晶 → **Astral Gem** | `vstring:1504669` | 秘虹晶 | Astral Gem | Astral Gem |
| 恩恵石 → **Boonstone** | `vstring:1562813` | 恩恵石 | Boonstone | Boonstone |
| 流光の欠片 → **Starlight Shard** | `vstring:1504825` | 流光の欠片 | Starlight Shard | Serpihan Cahaya Alir |
| ユニ → **Uni** | `vstring:1504671` | ユニ | Uni | Uni |
| レシピ → **Recipe** | `vstring:1512965` | レシピ | Recipe | Resep |
| 宝箱 → **Treasure Chest / Chest** | `vstring:1510822` | 宝箱 | Treasure Chest | Peti Harta Karun |
| スタミナ薬 → **Stamina Potion** | `static_ui:18FE9BB6` | 主人公のアクセサリーx1 ↵ スタミナ薬x3 | Protagonist Accessory x1 ↵ Stamina Potion x3 | Aksesoris Protagonis x1 ↵ Ramuan Stamina x3 |
| スキル → **Skill** | `vstring:1504835` | スキル | Skill | Skill |
| 星極スキル → **Astral Skill** | `vstring:1519380` | 星極スキル | Astral Skill | Star Skill |
| 星響スキル → **Star Resonance Skill** | `vstring:1510305` | 星響スキル | Star Resonance Skill | Star Resonance Skill |
| 通常攻撃 → **Normal Attack** | `vstring:1496978` | 通常攻撃 | Normal Attack | Serangan Normal |
| チャージ攻撃 → **Charged Attack** | `vstring:1496980` | チャージ攻撃 | Charged Attack | Serangan Charge |
| ファイアボール → **Fireball** | `vstring:1523144` | ファイアボール | Fireball | Bola Api |
| 火球 → **Fireball** | `vstring:1523145` | 火球爆撃 | Fireball Bombardment | Bombardir Bola Api |
| ブレイク → **Break** | `vstring:1496984` | ブレイク | Break | Break |
| アーマーブレイク → **Armor Break** | `vstring:1497762` | アーマーブレイク | Armor Break | Armor Break |
| ジャストガード → **Perfect Guard** | `vstring:1526784` | ジャストガード | Perfect Guard | Perfect Guard |
| ジャストパリィ → **Perfect Parry** | `vstring:1526827` | ジャストパリィ | Perfect Parry | Perfect Parry |
| ジャスト回避 → **Perfect Dodge** | `vstring:1510370` | ジャスト回避 | Perfect Dodge | Perfect Dodge |
| 攻撃力 → **ATK / Attack** | `vstring:1495586` | 攻撃力 | ATK | ATK |
| 防御力 → **DEF / Defense** | `vstring:1495611` | 防御力 | DEF | DEF |
| 会心率 → **Crit Rate** | `vstring:1495594` | 会心率 | Crit Rate | Crit Rate |
| 会心ダメージ → **Crit DMG** | `vstring:1495595` | 会心ダメージ | Crit DMG | Crit DMG |
| 属性ダメージ → **Elemental DMG** | `vstring:1495182` | チーム全体の風属性ダメージが<color=#EF903D>20%</color>増加する。 | Increases Wind DMG for the entire party by <color=#EF903D>20%</color>. | Meningkatkan DMG Elemen Angin seluruh tim sebesar <color=#EF903D>20%<... |
| 火属性 → **Fire** | `vstring:1505084` | 火属性 | Fire Elemental | Atribut Api |
| 水属性 → **Water** | `vstring:1505091` | 水属性 | Water Elemental | Atribut Air |
| 風属性 → **Wind** | `vstring:1505085` | 風属性 | Wind Elemental | Atribut Angin |
| 地属性 → **Earth** | `vstring:1505087` | 地属性 | Earth Elemental | Atribut Tanah |
| 雷属性 → **Lightning / Thunder** | `vstring:1505092` | 雷属性 | Lightning Elemental | Atribut Petir |
| 氷属性 → **Ice** | `vstring:1505089` | 氷属性 | Ice Elemental | Atribut Es |
| 木属性 → **Wood** | `vstring:1505088` | 木属性 | Wood Elemental | Atribut Kayu |
| 光属性 → **Light** | `vstring:1505093` | 光属性 | Light Elemental | Atribut Cahaya |
| 闇属性 → **Dark** | `vstring:1505094` | 闇属性 | Dark Elemental | Atribut Kegelapan |
| 燃焼 → **Burn** | `vstring:1497067` | 燃焼 | Burn | Terbakar |
| 凍結 → **Frozen / Freeze** | `vstring:1497481` | 凍結 | Frozen | Beku |
| 感電 → **Electrocuted / Shock** | `vstring:1497249` | 感電 | Electrocuted | Tersengat |
| 腐食 → **Corrosion** | `vstring:1497280` | 腐食 | Corrosion | Korosi |
| 裂傷 → **Laceration** | `vstring:1497385` | 裂傷 | Laceration | Luka Robek |
| 湿潤 → **Wet** | `vstring:1525823` | 敵にダメージを与えた時、自身が「湿潤」状態なら、「湿潤」を消費し、自身の位置に水竜巻を1つ生成して、敵に<color=#02a0e9>水属... | When dealing damage to an enemy while under the Wet state, consumes W... | Saat memberikan DMG kepada musuh, jika diri sendiri berada dalam stat... |
| 麻痺 → **Paralyzed / Paralysis** | `vstring:1497473` | 麻痺 | Paralyzed | Lumpuh |
| 束縛 → **Bind / Bound** | `vstring:1497602` | 防護束縛 | Protective Bind | Ikatan Pelindung |
| 農園 → **Farm** | `vstring:1504613` | 農園 | Farm | Ladang |
| 開墾 → **Kindling / Clearing** | `vstring:1559019` | 開墾 | Clear Land | Buka Lahan |
| クラフト → **Crafting / Craft** | `vstring:1495260` | 簡易クラフト | Quick Craft | Craft Sederhana |
| 伐採 → **Logging / Chop** | `vstring:1504616` | 伐採 | Logging | Penebangan |
| 水やり → **Watering** | `vstring:1512709` | 水やり | Watering | Penyiraman |
| 採掘 → **Mining** | `vstring:1495871` | 自分で採掘しないと駄目？ | Do I Really Have to Mine It Myself? | Harus Menambang Sendiri? |
| 鍛造 → **Forging** | `vstring:1512746` | 鍛造 | Forging | Penempaan |
| スーニヤ → **Sunya** | `vstring:1496797` | BWスーニヤの侵蝕 | BW Sunya's Erosion | Erosi Sunya BW |
| フリス → **Frith / Fleece** | `vstring:1496630` | フリス | Fleece | Fleece |
| シャルル → **Charlulu** | `vstring:1529573` | シャルル | Charlulu | Charlulu |
| テララ → **Terara** | `vstring:1498214` | テララ | Terara | Terara |
| ルルカ → **Luruka** | `vstring:1498217` | ルルカ | Luruka | Luruka |
| アビィ → **Abby** | `vstring:1498211` | アビィ | Abby | Abby |
| 寒悠悠 → **Han Youyou** | `vstring:1498183` | 寒悠悠 | Han Youyou | Han Youyou |
| 塗山小玉 → **Tushan Xiaoyu** | `vstring:1498193` | 塗山小玉 | Tushan Xiaoyu | Tushan Xiaoyu |
| シンフォーリア → **Symphoria** | `vstring:1498205` | シンフォーリア | Symphoria | Symphoria |
| ロミミ → **Romimi** | `vstring:1507351` | ロミミ | Romimi | Romimi |
| パリリ → **Pariri** | `vstring:1507343` | パリリ | Pariri | Pariri |
| シロロ → **Shiroro** | `vstring:1507339` | シロロ | Shiroro | Shiroro |
| キャンセル → **Cancel** | `vstring:1558043` | キャンセル | Cancel | Batal |
| 詳細 → **Details** | `vstring:1504518` | 詳細 | Details | Detail |
| ショップ → **Shop** | `vstring:1504654` | ショップ | Shop | Toko |
| クイック編成 → **Quick Party / Quick Formation** | `vstring:1554624` | クイック編成 | Quick Formation | Tim Cepat |
| 星灯り交換所 → **Starlight Exchange** | `vstring:1503898` | 星灯り交換所 | Starlight Exchange | Toko Penukaran Cahaya Bintang |
| プロミリア漫遊記 → **Promilia Travelogue** | `vstring:1519524` | プロミリア漫遊記 | Promilia Travelogue | Kronik Promilia |
