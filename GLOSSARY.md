# Ruza-Lang Glossary & Vocabulary Consistency Index (`v0.10.2`)

Indexed directly against **`79,485` trilingual strings** (`76,350` `VStringPool` + `3,135` `Static UI KeyConfig`) across [`patches/full-en-3219598.json`](patches/full-en-3219598.json), [`patches/full-id-3219598.json`](patches/full-id-3219598.json), [`patches/static-ui-en-3219598.json`](patches/static-ui-en-3219598.json), and [`patches/static-ui-id-3219598.json`](patches/static-ui-id-3219598.json).

- **Indexed Canonical Terms:** `147` across `11` categories (`34,400` total cross-corpus occurrences)
- **Weighted Cross-Corpus Consistency:** **`95.7%` EN** · **`92.2%` ID**
- **Machine-Readable Raw Data:** [`patches/glossary-index.json`](patches/glossary-index.json) (verify anytime with `node tools/index-glossary.mjs --verify`)

## Core System & Progression

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| アズールプロミリア | **Azur Promilia** | **Azur Promilia** | 13 | 100.0% | 100.0% | `vstring:1496230`, `vstring:1496234`, `vstring:1519040` |
| プロミリア | **Promilia** | **Promilia** | 103 | 99.0% | 100.0% | `vstring:1496230`, `vstring:1496234`, `vstring:1498659` |
| 星臨者 | **Starborn** | **Starborn** | 2233 | 99.4% | 98.9% | `vstring:1495768`, `vstring:1496386`, `vstring:1496438` |
| キボ | **Kibo** | **Kibo** | 4251 | 99.7% | 99.7% | `vstring:1504605`, `static_ui:A129BAD1`, `vstring:1495194` |
| キボファイト | **Kibo Fight** | **Kibo Fight** | 379 | 100.0% | 99.2% | `vstring:1510001`, `static_ui:5C5219C0`, `vstring:1496325` |
| アニマ | **Anima** | **Anima** | 217 | 72.8% | 71.4% | `vstring:1504448`, `static_ui:49DE5EC4`, `vstring:1505484` |
| スターリンク | **Starlink** | **Starlink** | 458 | 99.6% | 99.3% | `vstring:1504630`, `vstring:1495966`, `vstring:1495968` |
| 星識 | **Star Sense** | **Star Sense / Wawasan Bintang** | 111 | 82.0% | 32.4% | `static_ui:268CCE80`, `vstring:1496056`, `vstring:1496058` |
| 星脈 | **Starvein** | **Starvein / Vena Bintang** | 249 | 85.1% | 29.3% | `vstring:1562475`, `static_ui:A4717978`, `vstring:1495948` |
| 源脈 | **Source Vein** | **Vena Sumber / Source Vein** | 178 | 95.5% | 82.0% | `vstring:1561120`, `vstring:1496171`, `vstring:1496173` |
| 弦位 | **Constellation** | **Konstelasi** | 46 | 100.0% | 4.3% | `vstring:1521920`, `vstring:1521922`, `vstring:1521924` |
| 因子 | **Gene** | **Gen / Faktor** | 314 | 63.1% | 99.0% | `vstring:1560670`, `static_ui:F3DA8DB4`, `vstring:1496165` |
| 星祝 | **Star Blessing** | **Star Blessing** | 190 | 43.2% | 42.6% | `vstring:1503143`, `vstring:1502149`, `vstring:1503126` |
| 原初の潮 | **Primordial Tide** | **Primordial Tide** | 36 | 100.0% | 97.2% | `vstring:1502156`, `vstring:1496608`, `vstring:1496619` |
| 聖樹の楔 | **Sacred Tree Wedge** | **Pasak Pohon Suci / Sacred Tree Wedge** | 102 | 100.0% | 73.5% | `vstring:1503924`, `vstring:1527495`, `vstring:1527496` |
| 共鳴 | **Resonance** | **Resonansi** | 226 | 80.1% | 80.5% | `vstring:1495193`, `vstring:1495374`, `vstring:1495375` |
| 調律 | **Attunement** | **Penyelarasan / Attunement** | 117 | 100.0% | 100.0% | `vstring:1502931`, `static_ui:E4A2FB18`, `vstring:1496650` |
| 危機討伐 | **Crisis Subjugation** | **Penaklukan Krisis / Crisis Subjugation** | 60 | 100.0% | 31.7% | `vstring:1505041`, `vstring:1496531`, `vstring:1496533` |

## Items, Currencies & Loot

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| アイテム | **Item** | **Item** | 271 | 96.7% | 99.3% | `vstring:1504450`, `static_ui:DE24BFB7`, `vstring:1495898` |
| 秘虹晶 | **Astral Gem** | **Astral Gem** | 21 | 100.0% | 100.0% | `vstring:1504669`, `vstring:1509986`, `vstring:1509994` |
| 星虹 | **Astral Rainbow** | **Pelangi Bintang / Astral Rainbow** | 21 | 100.0% | 4.8% | `vstring:1504712`, `vstring:1504453`, `vstring:1517203` |
| 恩恵石 | **Boonstone** | **Boonstone** | 72 | 100.0% | 100.0% | `vstring:1562813`, `vstring:1495745`, `vstring:1495746` |
| 流光の欠片 | **Starlight Shard** | **Pecahan Cahaya Aliran / Serpihan Cahaya Alir** | 17 | 100.0% | 47.1% | `vstring:1504825`, `vstring:1511566`, `vstring:1511567` |
| 無垢な痕跡 | **Pure Trace** | **Jejak Murni** | 9 | 77.8% | 88.9% | `vstring:1502824`, `vstring:1509986`, `vstring:1509988` |
| 析光の痕跡 | **Refracted Trace** | **Jejak Pembiasan Cahaya** | 4 | 75.0% | 0.0% | `vstring:1502832`, `vstring:1509992`, `vstring:1510000` |
| 煌めく痕跡 | **Gleaming Trace** | **Jejak Berkilau** | 5 | 80.0% | 100.0% | `vstring:1502829`, `vstring:1507265`, `vstring:1517211` |
| ユニ | **Uni** | **Uni** | 328 | 78.7% | 90.5% | `vstring:1504671`, `vstring:1502149`, `vstring:1507276` |
| レシピ | **Recipe** | **Resep** | 124 | 100.0% | 96.0% | `vstring:1512965`, `vstring:1502855`, `vstring:1504221` |
| 宝箱 | **Treasure Chest / Chest** | **Peti Harta / Peti** | 133 | 99.2% | 97.0% | `vstring:1510822`, `vstring:1496010`, `vstring:1496012` |
| スタミナ薬 | **Stamina Potion** | **Ramuan Stamina / Potion Stamina** | 5 | 100.0% | 100.0% | `static_ui:18FE9BB6`, `static_ui:3BDD4A25`, `static_ui:79B03DDE` |

## Skills, Combat & Timing

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| スキル | **Skill** | **Skill** | 2061 | 88.7% | 92.0% | `vstring:1504835`, `static_ui:699143B1`, `vstring:1495619` |
| 星極スキル | **Astral Skill** | **Astral Skill / Star Skill** | 188 | 61.7% | 51.6% | `vstring:1519380`, `vstring:1502075`, `vstring:1509390` |
| 星響スキル | **Star Resonance Skill** | **Star Resonance Skill** | 216 | 66.7% | 65.3% | `vstring:1510305`, `static_ui:BE9A7AEA`, `vstring:1496655` |
| 星閃スキル | **Star Flash Skill** | **Star Flash Skill** | 105 | 55.2% | 36.2% | `vstring:1526781`, `static_ui:1988451D`, `vstring:1510361` |
| 刻印 | **Sigil** | **Sigil / Tanda** | 476 | 96.4% | 68.5% | `vstring:1497107`, `vstring:1495192`, `vstring:1495204` |
| 通常攻撃 | **Normal Attack** | **Serangan Normal / Normal Attack** | 215 | 91.6% | 91.2% | `vstring:1496978`, `static_ui:0FDF0266`, `vstring:1495190` |
| チャージ攻撃 | **Charged Attack** | **Charged Attack / Serangan Charge** | 294 | 59.5% | 43.9% | `vstring:1496980`, `vstring:1496687`, `vstring:1496688` |
| ファイアボール | **Fireball** | **Bola Api / Fireball** | 54 | 100.0% | 100.0% | `vstring:1523144`, `vstring:1497642`, `vstring:1497650` |
| 火球 | **Fireball** | **Bola Api** | 12 | 100.0% | 100.0% | `vstring:1523145`, `vstring:1523147`, `vstring:1523148` |
| ブレイク | **Break** | **Break** | 288 | 96.5% | 99.3% | `vstring:1496984`, `vstring:1495186`, `vstring:1495206` |
| アーマーブレイク | **Armor Break** | **Armor Break** | 22 | 100.0% | 100.0% | `vstring:1497762`, `vstring:1526494`, `vstring:1526495` |
| ジャストガード | **Perfect Guard** | **Perfect Guard** | 40 | 100.0% | 100.0% | `vstring:1526784`, `vstring:1496401`, `vstring:1496403` |
| ジャストパリィ | **Perfect Parry** | **Perfect Parry** | 33 | 97.0% | 100.0% | `vstring:1526827`, `vstring:1496401`, `vstring:1496403` |
| ジャスト回避 | **Perfect Dodge** | **Perfect Dodge** | 18 | 88.9% | 100.0% | `vstring:1510370`, `vstring:1496395`, `vstring:1496397` |

## Stats & Attributes

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 攻撃力 | **ATK / Attack** | **ATK / Serangan** | 1823 | 99.9% | 99.8% | `vstring:1495586`, `static_ui:067F5283`, `vstring:1495590` |
| 防御力 | **DEF / Defense** | **DEF / Pertahanan** | 626 | 99.8% | 100.0% | `vstring:1495611`, `vstring:1495262`, `vstring:1495264` |
| 会心率 | **Crit Rate** | **Crit Rate** | 490 | 100.0% | 99.8% | `vstring:1495594`, `vstring:1495188`, `vstring:1495222` |
| 会心ダメージ | **Crit DMG** | **Crit DMG** | 284 | 99.3% | 98.9% | `vstring:1495595`, `vstring:1495188`, `vstring:1495190` |
| 属性ダメージ | **Elemental DMG** | **DMG Elemen** | 2467 | 98.3% | 100.0% | `vstring:1495182`, `vstring:1495184`, `vstring:1495196` |

## Elements

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 火属性 | **Fire** | **Api** | 431 | 100.0% | 100.0% | `vstring:1505084`, `vstring:1495184`, `vstring:1495196` |
| 水属性 | **Water** | **Air** | 300 | 100.0% | 100.0% | `vstring:1505091`, `vstring:1495603`, `vstring:1495623` |
| 風属性 | **Wind** | **Angin** | 334 | 100.0% | 100.0% | `vstring:1505085`, `vstring:1495182`, `vstring:1495196` |
| 地属性 | **Earth** | **Tanah** | 282 | 100.0% | 100.0% | `vstring:1505087`, `vstring:1495214`, `vstring:1495600` |
| 雷属性 | **Lightning** | **Petir** | 339 | 97.1% | 98.8% | `vstring:1505092`, `vstring:1495604`, `vstring:1495615` |
| 氷属性 | **Ice** | **Es** | 264 | 100.0% | 100.0% | `vstring:1505089`, `vstring:1495602`, `vstring:1495618` |
| 木属性 | **Wood** | **Kayu** | 291 | 100.0% | 97.6% | `vstring:1505088`, `vstring:1495601`, `vstring:1495625` |
| 光属性 | **Light** | **Cahaya** | 245 | 98.0% | 100.0% | `vstring:1505093`, `vstring:1495212`, `vstring:1495214` |
| 闇属性 | **Dark** | **Kegelapan / Gelap** | 282 | 92.9% | 99.6% | `vstring:1505094`, `vstring:1495218`, `vstring:1495606` |
| 無属性 | **Non-Elemental** | **Non-Elemen** | 118 | 93.2% | 98.3% | `vstring:1505096`, `vstring:1495597`, `vstring:1495627` |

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
| 束縛 | **Bind / Bound** | **Terikat / Ikat** | 34 | 70.6% | 61.8% | `vstring:1497602`, `vstring:1510944`, `vstring:1526083` |

## Farm & Life Professions

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 農園 | **Farm** | **Ladang** | 719 | 98.5% | 95.8% | `vstring:1504613`, `static_ui:mainMenu_home`, `vstring:1495291` |
| 開墾 | **Clear Land / Land Clearing** | **Pembukaan Lahan** | 58 | 69.0% | 27.6% | `vstring:1559019`, `static_ui:7EF5043D`, `vstring:1495785` |
| クラフト | **Crafting / Craft** | **Craft** | 20 | 90.0% | 50.0% | `vstring:1495260`, `vstring:1495941`, `vstring:1495942` |
| 伐採 | **Logging / Chop** | **Penebangan / Tebang** | 43 | 93.0% | 88.4% | `vstring:1504616`, `vstring:1495865`, `vstring:1495866` |
| 水やり | **Watering** | **Penyiraman / Siram** | 41 | 100.0% | 73.2% | `vstring:1512709`, `static_ui:017560E0`, `vstring:1495925` |
| 採掘 | **Mining** | **Pertambangan / Tambang** | 49 | 91.8% | 46.9% | `vstring:1495871`, `vstring:1495872`, `vstring:1495874` |
| 鍛造 | **Forging** | **Penempaan / Tempa** | 28 | 92.9% | 92.9% | `vstring:1512746`, `vstring:1495361`, `vstring:1495937` |

## Characters & Factions

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| スーニヤ | **Sunya** | **Sunya** | 332 | 99.1% | 94.3% | `vstring:1496797`, `vstring:1503922`, `vstring:1505281` |
| アニス | **Anais** | **Anais** | 93 | 97.8% | 91.4% | `vstring:1498238`, `vstring:1496517`, `vstring:1496702` |
| シャル | **Shalle** | **Shalle** | 238 | 81.5% | 38.2% | `vstring:1498229`, `vstring:1496487`, `vstring:1496670` |
| ファランタ | **Faridah** | **Faridah** | 174 | 100.0% | 100.0% | `vstring:1498232`, `vstring:1496499`, `vstring:1496682` |
| ポンポン | **Pengpeng** | **Pengpeng** | 122 | 96.7% | 86.9% | `vstring:1498187`, `vstring:1496503`, `vstring:1498305` |
| ミィティ | **Mitty** | **Mitty** | 378 | 99.2% | 99.2% | `vstring:1498220`, `vstring:1495698`, `vstring:1496505` |
| モーレン | **Morwyn** | **Morwyn** | 123 | 100.0% | 100.0% | `vstring:1498226`, `static_ui:C3BF3750`, `vstring:1495897` |
| カタル | **Katalua** | **Katalua** | 137 | 93.4% | 81.8% | `vstring:1498223`, `vstring:1498423`, `vstring:1498425` |
| ルビーナ | **Ruby** | **Ruby** | 141 | 99.3% | 99.3% | `vstring:1498199`, `vstring:1496513`, `vstring:1498343` |
| ペイペイ | **PeiPei** | **PeiPei** | 196 | 98.0% | 99.5% | `vstring:1498190`, `vstring:1496519`, `vstring:1498189` |
| 源千代 | **Minamoto Chiyo** | **Minamoto Chiyo** | 53 | 90.6% | 88.7% | `vstring:1498202`, `vstring:1496645`, `vstring:1496647` |
| 蘭香子 | **Lan Xiangzi** | **Lan Xiangzi** | 111 | 92.8% | 59.5% | `vstring:1498247`, `vstring:1496523`, `vstring:1496701` |
| キャスベル | **Cathbelle** | **Cathbelle** | 108 | 100.0% | 97.2% | `vstring:1498235`, `vstring:1496515`, `vstring:1498463` |
| メーツァ | **Metsa** | **Metsa** | 315 | 99.7% | 99.7% | `vstring:1498208`, `static_ui:768F7413`, `vstring:1496509` |
| テララ | **Terara** | **Terara** | 597 | 99.2% | 99.7% | `vstring:1498214`, `static_ui:262E372A`, `vstring:1496491` |
| ルルカ | **Luruka** | **Luruka** | 651 | 99.8% | 100.0% | `vstring:1498217`, `static_ui:E5A0E335`, `vstring:1496495` |
| アビィ | **Abby** | **Abby** | 500 | 99.4% | 99.4% | `vstring:1498211`, `vstring:1495760`, `vstring:1496507` |
| 寒悠悠 | **Han Youyou** | **Han Youyou** | 133 | 99.2% | 97.7% | `vstring:1498183`, `vstring:1496497`, `vstring:1496648` |
| 塗山小玉 | **Tushan Xiaoyu** | **Tushan Xiaoyu** | 116 | 100.0% | 100.0% | `vstring:1498193`, `vstring:1495762`, `vstring:1496511` |
| シンフォーリア | **Symphoria** | **Symphoria** | 333 | 100.0% | 98.8% | `vstring:1498205`, `static_ui:599743C3`, `vstring:1496493` |
| ロミミ | **Romimi** | **Romimi** | 37 | 100.0% | 100.0% | `vstring:1507351`, `vstring:1507352`, `vstring:1507353` |
| パリリ | **Pariri** | **Pariri** | 43 | 100.0% | 100.0% | `vstring:1507343`, `vstring:1507344`, `vstring:1507345` |
| シロロ | **Shiroro** | **Shiroro** | 101 | 98.0% | 100.0% | `vstring:1507339`, `vstring:1507604`, `vstring:1507606` |

## Regions, Camps & Races

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| フリス | **Fleece** | **Fleece** | 1053 | 99.8% | 99.2% | `vstring:1496630`, `vstring:1495687`, `vstring:1495688` |
| 都市国家フリス | **Fleece City** | **Kota Fleece / Fleece City** | 32 | 100.0% | 100.0% | `vstring:1496629`, `vstring:1495949`, `vstring:1495953` |
| シャルル | **Charlulu** | **Charlulu** | 670 | 95.5% | 96.6% | `vstring:1529573`, `vstring:1495673`, `vstring:1495674` |
| 芽吹の谷 | **Sprout Valley** | **Lembah Tunas / Sprout Valley** | 366 | 100.0% | 57.9% | `vstring:1496627`, `static_ui:9324785F`, `vstring:1495851` |
| エヴァーガーデン | **Garden of Evergreen** | **Garden of Evergreen** | 48 | 100.0% | 100.0% | `vstring:1562230`, `vstring:1498375`, `vstring:1498377` |
| 風隠れ岩 | **Windbreak Weir** | **Windbreak Weir / Karang Pelindung Angin** | 148 | 100.0% | 68.9% | `vstring:1510244`, `vstring:1496368`, `vstring:1498222` |
| レーブ | **Lebe** | **Lebe** | 12 | 83.3% | 0.0% | `vstring:1510252`, `vstring:1498201`, `vstring:1518739` |
| 鏡花州 | **Jinghua Cape** | **Jinghua Cape / Provinsi Jinghua** | 116 | 88.8% | 90.5% | `vstring:1510245`, `vstring:1498189`, `vstring:1498192` |
| ロースランサ | **Lors Lains** | **Lors Lains** | 62 | 88.7% | 80.6% | `vstring:1510241`, `vstring:1498207`, `vstring:1498385` |
| 吉逸楼 | **Jiyi Pavilion** | **Paviliun Jiyi / Jiyi Pavilion** | 35 | 97.1% | 85.7% | `vstring:1498189`, `vstring:1498192`, `vstring:1498317` |
| アヴァリアン | **Averian** | **Averian** | 63 | 98.4% | 100.0% | `vstring:1510243`, `vstring:1498231`, `vstring:1498658` |
| ロージア帝国 | **Rosier Empire** | **Kekaisaran Rosier** | 106 | 98.1% | 94.3% | `vstring:1510236`, `vstring:1498237`, `vstring:1498739` |
| ロジニア連邦 | **Rogenia Union** | **Federasi Rogenia** | 27 | 92.6% | 74.1% | `vstring:1510237`, `static_ui:5D097238`, `vstring:1498731` |
| カルノン療養院 | **Carnon Sanatorium** | **Sanatorium Carnon** | 23 | 100.0% | 65.2% | `vstring:1518787`, `vstring:1498240`, `vstring:1498746` |
| 迷跡の森 | **Forest of Lost Traces** | **Hutan Jejak Hilang / Forest of Lost Traces** | 45 | 77.8% | 97.8% | `vstring:1512455`, `vstring:1509212`, `vstring:1509214` |
| 獣人 | **Furrian** | **Furrian / Manusia Buas** | 244 | 99.6% | 63.5% | `vstring:1510240`, `vstring:1496632`, `vstring:1498237` |
| パミー | **Pammy** | **Pammy** | 180 | 99.4% | 97.2% | `vstring:1527261`, `vstring:1495776`, `vstring:1498189` |

## Kibos & Taxonomy

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 異生類 | **Unique Class** | **Kelas Unik / Unique Class** | 3 | 100.0% | 0.0% | `vstring:1521613`, `static_ui:B7FD28B0`, `static_ui:565A9460` |
| 幻生類 | **Fantasy Class** | **Kelas Fantasi / Fantasy Class** | 1 | 100.0% | 0.0% | `vstring:1521618` |
| 獣形族 | **Beast Family** | **Keluarga Buas / Beast Family** | 7 | 100.0% | 0.0% | `vstring:1521614`, `vstring:1502332`, `vstring:1502333` |
| 翼形族 | **Feather Family** | **Keluarga Sayap / Feather Family** | 13 | 84.6% | 23.1% | `vstring:1521615`, `vstring:1502335`, `vstring:1502336` |
| 鱗形族 | **Scale Family** | **Keluarga Sisik / Scale Family** | 6 | 100.0% | 0.0% | `vstring:1521616`, `vstring:1502338`, `vstring:1502339` |
| 精鬼族 | **Spirit Family** | **Keluarga Roh / Spirit Family** | 6 | 100.0% | 0.0% | `vstring:1521620`, `vstring:1502368`, `vstring:1502369` |
| クロディーメ | **Sheepuff** | **Sheepuff** | 121 | 99.2% | 90.1% | `vstring:1501067`, `vstring:1495733`, `vstring:1495735` |
| モルフォーレ | **Phantomfly** | **Phantomfly** | 105 | 94.3% | 83.8% | `vstring:1501005`, `static_ui:3C3DF78D`, `vstring:1495805` |
| キャバード | **Cabbird** | **Cabbird** | 196 | 98.0% | 98.0% | `vstring:1500913`, `static_ui:11A7A705`, `vstring:1495713` |
| メテオール | **Staray** | **Staray** | 52 | 98.1% | 100.0% | `vstring:1500941`, `vstring:1495811`, `vstring:1495812` |
| モフリーネ | **Downybrinny** | **Downybrinny** | 84 | 92.9% | 76.2% | `vstring:1501048`, `vstring:1496157`, `vstring:1503802` |
| ナイトフォール | **Vespervamp** | **Vespervamp** | 59 | 100.0% | 96.6% | `vstring:1501058`, `vstring:1496271`, `vstring:1496273` |
| モフンガ | **Snowpup** | **Snowpup** | 71 | 100.0% | 98.6% | `vstring:1500909`, `vstring:1497281`, `vstring:1501444` |
| フライリー | **Airay** | **Airay** | 25 | 96.0% | 24.0% | `vstring:1500940`, `vstring:1505136`, `vstring:1514861` |
| スカイホーク | **Gusthawk** | **Gusthawk** | 147 | 100.0% | 99.3% | `vstring:1500938`, `vstring:1495677`, `vstring:1495809` |
| リーフォ | **Leafox** | **Leafox** | 100 | 95.0% | 61.0% | `vstring:1501035`, `vstring:1496118`, `vstring:1502792` |
| モーモ | **Flamoo** | **Flamoo** | 102 | 90.2% | 100.0% | `vstring:1501026`, `vstring:1496118`, `vstring:1502792` |
| モーキュン | **Mokoon** | **Mokoon** | 77 | 92.2% | 57.1% | `vstring:1501066`, `vstring:1503816`, `vstring:1503817` |
| スキャーク | **Scareclaw** | **Scareclaw** | 50 | 96.0% | 8.0% | `vstring:1501073`, `vstring:1503824`, `vstring:1503825` |
| ピアッド | **Notepole** | **Notepole** | 35 | 100.0% | 97.1% | `vstring:1501063`, `vstring:1502995`, `vstring:1503814` |
| セレーシャ | **Krisha** | **Krisha** | 55 | 90.9% | 85.5% | `vstring:1501079`, `vstring:1496283`, `vstring:1496285` |
| メーフィ | **Shwoof** | **Shwoof** | 53 | 100.0% | 86.8% | `vstring:1501086`, `vstring:1503836`, `vstring:1503837` |
| 糖鳥 | **Tangtang** | **Tangtang** | 6 | 100.0% | 66.7% | `vstring:1501156`, `vstring:1518793`, `vstring:1521132` |
| ビリバー | **Beaver** | **Beaver** | 78 | 100.0% | 97.4% | `vstring:1501038`, `vstring:1496118`, `vstring:1502792` |
| ボマーク | **Puffershark** | **Puffershark** | 84 | 100.0% | 100.0% | `vstring:1501041`, `vstring:1503798`, `vstring:1503799` |
| 青華の幼狐 | **Jadefox** | **Jadefox / Rubah Muda Qinghua** | 39 | 84.6% | 87.2% | `vstring:1501092`, `vstring:1503842`, `vstring:1503843` |
| ブルーダ | **Bluda** | **Bluda** | 109 | 93.6% | 93.6% | `vstring:1501006`, `vstring:1496179`, `vstring:1503774` |

## UI Actions & Modes

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| キャンセル | **Cancel** | **Batal** | 58 | 91.4% | 20.7% | `vstring:1558043`, `static_ui:3186527E`, `vstring:1511026` |
| 詳細 | **Details** | **Detail** | 86 | 98.8% | 79.1% | `vstring:1504518`, `static_ui:115A59F3`, `vstring:1498524` |
| ショップ | **Shop** | **Toko** | 128 | 100.0% | 96.1% | `vstring:1504654`, `static_ui:2C7B38D6`, `vstring:1495769` |
| クイック編成 | **Quick Formation** | **Tim Cepat / Formasi Cepat** | 5 | 100.0% | 100.0% | `vstring:1554624`, `static_ui:AAFE89E1`, `vstring:1554625` |
| 星灯り交換所 | **Starlight Exchange** | **Toko Cahaya Bintang / Starlight Exchange** | 15 | 100.0% | 60.0% | `vstring:1503898`, `vstring:1504826`, `vstring:1511567` |
| プロミリア漫遊記 | **Promilia Travelogue** | **Kronik Penjelajahan Promilia** | 10 | 100.0% | 40.0% | `vstring:1519524`, `vstring:1517204`, `vstring:1517205` |

## Repeated Standalone UI Vocabulary

Exact short UI strings appearing multiple times across `VStringPool` & `Static UI KeyConfig`:

| JP String | Count | English Raw Values (`patches/*-en-*`) | Indonesian Raw Values (`patches/*-id-*`) | Raw Keys |
| :--- | ---: | :--- | :--- | :--- |
| 未獲得 | 7 | `Not Obtained` (7x) | `Belum Didapatkan` (1x), `Belum Didapat` (1x), `Terkunci` (5x) | `vstring:1559577`, `static_ui:2B9220CC`, `static_ui:5DE39B67`, `static_ui:63FDBFA7`, `static_ui:BF3C6A10`, `static_ui:1DD67F0D` |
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
| クイック編成 | 4 | `Quick Formation` (4x) | `Tim Cepat` (2x), `Susunan Tim Cepat` (1x), `Formasi Cepat` (1x) | `vstring:1554624`, `static_ui:AAFE89E1`, `static_ui:7F195F95`, `static_ui:B13EA6DF` |
| このエリアにドラッグ | 4 | `Drag to this area` (4x) | `Seret ke area ini` (4x) | `static_ui:3046D0E9+3`, `static_ui:3046D0E9`, `static_ui:3046D0E9+1`, `static_ui:3046D0E9+2` |
| ショップ | 4 | `Shop` (4x) | `Toko` (4x) | `vstring:1504654`, `static_ui:2C7B38D6`, `static_ui:BB106506`, `static_ui:F303C10A` |
| モルフォーレ | 4 | `Phantomfly` (4x) | `Phantomfly` (4x) | `vstring:1501005`, `static_ui:3C3DF78D`, `static_ui:77C89F3E`, `static_ui:7022DAFB` |
| 保存 | 4 | `Save` (4x) | `Simpan` (4x) | `vstring:1558045`, `static_ui:1A32C172`, `static_ui:BA0C5680`, `static_ui:BE5FBBE3` |
| 報酬の受け取りに必要な消費 | 4 | `Consumption required to claim rewards` (2x), `Required consumption to claim rewards` (1x), `Consumption Required for Reward Claim` (1x) | `Konsumsi yang diperlukan untuk menerima hadiah` (1x), `Konsumsi yang diperlukan untuk mengklaim hadiah` (1x), `Konsumsi yang Dibutuhkan untuk Menerima Hadiah` (1x), `Konsumsi yang Diperlukan untuk Menerima Hadiah` (1x) | `vstring:1561195`, `static_ui:6565793C`, `static_ui:D18AC191`, `static_ui:E1C74B43` |
| 完了 | 4 | `Complete` (4x) | `Selesai` (4x) | `vstring:1558302`, `static_ui:68B6C810`, `static_ui:769D88E4`, `static_ui:FAD5222C` |
| 推奨 | 4 | `Rec.` (4x) | `Saran` (4x) | `vstring:1519161`, `static_ui:3F981012`, `static_ui:3F981012+1`, `static_ui:3F981012+2` |
| 攻撃 | 4 | `Attack` (4x) | `ATK` (2x), `Serangan` (1x), `Serang` (1x) | `vstring:1496799`, `static_ui:252DB55F`, `static_ui:33781E80`, `static_ui:504DDFD2` |
| 普通 | 4 | `Normal` (4x) | `Biasa` (1x), `Normal` (3x) | `vstring:1506909`, `static_ui:1438221E`, `static_ui:35242CFF`, `static_ui:8E1AE2AD` |
| 消費 | 4 | `Consume` (3x), `Cost` (1x) | `Konsumsi` (4x) | `vstring:1558486`, `static_ui:4AB855FB`, `static_ui:BE81245C`, `static_ui:F970D027` |
| 装備 | 4 | `Equipment` (1x), `Equip` (3x) | `Equipment` (1x), `Equip` (3x) | `vstring:1504449`, `static_ui:15DC305A`, `static_ui:642817A2`, `static_ui:6F912673` |
| 通常攻撃 | 4 | `Normal Attack` (4x) | `Serangan Normal` (4x) | `vstring:1496978`, `static_ui:0FDF0266`, `static_ui:E5FE3E9A`, `static_ui:26B86990` |
| アーチャー | 3 | `Archer` (3x) | `Archer` (1x), `Pemanah` (2x) | `vstring:1558211`, `static_ui:9C5D9E78`, `static_ui:9F6EABF8` |
| おすすめ | 3 | `Rec.` (3x) | `Saran` (3x) | `vstring:1519163`, `static_ui:C7F5B956`, `static_ui:69D2660B` |
| お別れ | 3 | `Farewell` (2x), `Parting` (1x) | `Perpisahan` (2x), `Berpisah` (1x) | `vstring:1504521`, `static_ui:D631D8A5`, `static_ui:FF954F0A` |
| キボ | 3 | `Kibo` (3x) | `Kibo` (3x) | `vstring:1504605`, `static_ui:A129BAD1`, `static_ui:A1650D81` |
| キボファイト | 3 | `Kibo Fight` (3x) | `Kibo Fight` (3x) | `vstring:1510001`, `static_ui:5C5219C0`, `static_ui:E4095126` |
| キャバード大集合 | 3 | `Cabbird Gathering` (3x) | `Kumpulan Cabbird` (3x) | `static_ui:6BF9679A`, `static_ui:5ADDA77C`, `static_ui:FF1ACA58` |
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
| ストッキングの透明度 | 3 | `Stocking Transparency` (3x) | `Transparansi Stoking` (3x) | `vstring:1558145`, `static_ui:26F0741B`, `static_ui:BAB7B56A` |
| すべて | 3 | `All` (3x) | `Semua` (3x) | `vstring:1504586`, `static_ui:0F54D2FF`, `static_ui:A8B0C204` |
| パック内容 | 3 | `Pack Contents` (3x) | `Isi Paket` (3x) | `vstring:1560250`, `static_ui:54B464DE`, `static_ui:AECEE7DE` |
| ピックアップに指定するアニマを1つ選ぶ | 3 | `Choose 1 Anima to designate as pickup` (1x), `Select one Soul Essence to specify for rate-up` (1x), `Select 1 Soul Essence to specify for rate-up` (1x) | `Pilih 1 Anima untuk ditentukan sebagai Pilihan Utama.` (1x), `Pilih 1 Soul Essence untuk ditentukan sebagai pilihan utama` (1x), `Pilih 1 Soul Essence untuk ditentukan sebagai Pick-up` (1x) | `vstring:1663644`, `static_ui:5F8A70DB`, `static_ui:4BE02EA1` |
| ファイトリーグ | 3 | `Fight League` (3x) | `Kibo Fight` (1x), `Fight League` (2x) | `vstring:1509874`, `static_ui:1ADF4E99`, `static_ui:1F4A41E7` |
| フィルター | 3 | `Filter` (3x) | `Filter` (3x) | `vstring:1521746`, `static_ui:807D41C3`, `static_ui:C2FE6253` |
| プリセット | 3 | `Preset` (3x) | `Preset` (1x), `Prasetel` (2x) | `vstring:1558178`, `static_ui:05B8CE8B+1`, `static_ui:9CDFCE42` |
| プレイヤーが操作中…… | 3 | `Player operating...` (3x) | `Pemain sedang mengoperasikan...` (3x) | `static_ui:E5D48CA7`, `static_ui:E5D48CA7+1`, `static_ui:E5D48CA7+2` |

## Raw Data String Examples (Ctrl+F in `patches/`)

| Term | Store / ID | Original JP | Patched EN | Patched ID |
| :--- | :--- | :--- | :--- | :--- |
| アズールプロミリア → **Azur Promilia** | `vstring:1496230` | Oh、アズールプロミリアラブ | Oh, Azur Promilia Love | Oh, Azur Promilia Cinta Kuberikan |
| プロミリア → **Promilia** | `vstring:1496230` | Oh、アズールプロミリアラブ | Oh, Azur Promilia Love | Oh, Azur Promilia Cinta Kuberikan |
| 星臨者 → **Starborn** | `vstring:1495768` | 『星臨者の広く知られた千の偉大な事実』を読む | Read "A Thousand Widely Known Great Facts About the Starborn" | Membaca 'Seribu Fakta Hebat Starborn yang Dikenal Luas' |
| キボ → **Kibo** | `vstring:1504605` | キボ | Kibo | Kibo |
| キボファイト → **Kibo Fight** | `vstring:1510001` | キボファイト | Kibo Fight | Kibo Fight |
| アニマ → **Anima** | `vstring:1504448` | アニマ | Soul Essence | Soul Essence |
| スターリンク → **Starlink** | `vstring:1504630` | スターリンク | Starlink | Starlink |
| 星識 → **Star Sense** | `static_ui:268CCE80` | 星識 | Star Sense | Wawasan Bintang |
| 星脈 → **Starvein** | `vstring:1562475` | 星脈 | Starvein | Nadi Bintang |
| 源脈 → **Source Vein** | `vstring:1561120` | 源脈 | Source Vein | Vena Sumber |
| 弦位 → **Constellation** | `vstring:1521920` | 寒悠悠の弦位「宝物発見！」を解放で獲得 | Obtained by unlocking Han Youyou's Constellation Level "Treasure Found!" | Didapat dengan membuka Chord Level Han Youyou "Menemukan Harta Karun!" |
| 因子 → **Gene** | `vstring:1560670` | 因子 | Gene | Faktor |
| 星祝 → **Star Blessing** | `vstring:1503143` | 星祝 | Starbless | Starbless |
| 原初の潮 → **Primordial Tide** | `vstring:1502156` | 原初の潮 | Primordial Tide | Primordial Tide |
| 聖樹の楔 → **Sacred Tree Wedge** | `vstring:1503924` | 聖樹の楔 | Sacred Tree Wedge | Pasak Pohon Suci |
| 共鳴 → **Resonance** | `vstring:1495193` | 共鳴 | Resonance | Resonansi |
| 調律 → **Attunement** | `vstring:1502931` | 調律 | Attunement | Attunement |
| 危機討伐 → **Crisis Subjugation** | `vstring:1505041` | 危機討伐 | Crisis Subjugation | Subjugasi Krisis |
| アイテム → **Item** | `vstring:1504450` | アイテム | Item | Item |
| 秘虹晶 → **Astral Gem** | `vstring:1504669` | 秘虹晶 | Astral Gem | Astral Gem |
| 星虹 → **Astral Rainbow** | `vstring:1504712` | 星虹 | Astral Rainbow | Pelangi Bintang |
| 恩恵石 → **Boonstone** | `vstring:1562813` | 恩恵石 | Boonstone | Boonstone |
| 流光の欠片 → **Starlight Shard** | `vstring:1504825` | 流光の欠片 | Starlight Shard | Serpihan Cahaya Alir |
| 無垢な痕跡 → **Pure Trace** | `vstring:1502824` | 無垢な痕跡 | Pure Memory Trace | Jejak Kenangan Murni |
| 析光の痕跡 → **Refracted Trace** | `vstring:1502832` | 析光の痕跡 | Refracted Memory Trace | Jejak Kenangan Terbias |
| 煌めく痕跡 → **Gleaming Trace** | `vstring:1502829` | 煌めく痕跡 | Gleaming Trace | Jejak Berkilau |
| ユニ → **Uni** | `vstring:1504671` | ユニ | Uni | Uni |
| レシピ → **Recipe** | `vstring:1512965` | レシピ | Recipe | Resep |
| 宝箱 → **Treasure Chest / Chest** | `vstring:1510822` | 宝箱 | Treasure Chest | Peti Harta Karun |
| スタミナ薬 → **Stamina Potion** | `static_ui:18FE9BB6` | 主人公のアクセサリーx1 ↵ スタミナ薬x3 | Protagonist Accessory x1 ↵ Stamina Potion x3 | Aksesoris Protagonis x1 ↵ Ramuan Stamina x3 |
| スキル → **Skill** | `vstring:1504835` | スキル | Skill | Skill |
| 星極スキル → **Astral Skill** | `vstring:1519380` | 星極スキル | Astral Skill | Star Skill |
| 星響スキル → **Star Resonance Skill** | `vstring:1510305` | 星響スキル | Star Resonance Skill | Star Resonance Skill |
| 星閃スキル → **Star Flash Skill** | `vstring:1526781` | 星閃スキル | Starlink Art | Starlink Art |
| 刻印 → **Sigil** | `vstring:1497107` | 刻印 | Sigil | Sigil |
| 通常攻撃 → **Normal Attack** | `vstring:1496978` | 通常攻撃 | Normal Attack | Serangan Normal |
| チャージ攻撃 → **Charged Attack** | `vstring:1496980` | チャージ攻撃 | Heavy Attack | Serangan Berat |
| ファイアボール → **Fireball** | `vstring:1523144` | ファイアボール | Fireball | Bola Api |
| 火球 → **Fireball** | `vstring:1523145` | 火球爆撃 | Fireball Bombardment | Bombardir Bola Api |
| ブレイク → **Break** | `vstring:1496984` | ブレイク | Break | Break |
| アーマーブレイク → **Armor Break** | `vstring:1497762` | アーマーブレイク | Armor Break | Armor Break |
| ジャストガード → **Perfect Guard** | `vstring:1526784` | ジャストガード | Perfect Guard | Perfect Guard |
| ジャストパリィ → **Perfect Parry** | `vstring:1526827` | ジャストパリィ | Perfect Parry | Perfect Parry |
| ジャスト回避 → **Perfect Dodge** | `vstring:1510370` | ジャスト回避 | Perfect Dodge | Perfect Dodge |
| 攻撃力 → **ATK / Attack** | `vstring:1495586` | 攻撃力 | ATK | ATK |
| 防御力 → **DEF / Defense** | `vstring:1495611` | 防御力 | DEF | DEF |
| 会心率 → **Crit Rate** | `vstring:1495594` | 会心率 | CRIT Rate | CRIT Rate |
| 会心ダメージ → **Crit DMG** | `vstring:1495595` | 会心ダメージ | CRIT DMG | CRIT DMG |
| 属性ダメージ → **Elemental DMG** | `vstring:1495182` | チーム全体の風属性ダメージが<color=#EF903D>20%</color>増加する。 | Increases Wind DMG for the entire party by <color=#EF903D>20%</color>. | Meningkatkan DMG Elemen Angin seluruh tim sebesar <color=#EF903D>20%<... |
| 火属性 → **Fire** | `vstring:1505084` | 火属性 | Fire | Atribut Api |
| 水属性 → **Water** | `vstring:1505091` | 水属性 | Water | Atribut Air |
| 風属性 → **Wind** | `vstring:1505085` | 風属性 | Wind | Atribut Angin |
| 地属性 → **Earth** | `vstring:1505087` | 地属性 | Earth | Atribut Tanah |
| 雷属性 → **Lightning** | `vstring:1505092` | 雷属性 | Lightning | Atribut Petir |
| 氷属性 → **Ice** | `vstring:1505089` | 氷属性 | Ice | Atribut Es |
| 木属性 → **Wood** | `vstring:1505088` | 木属性 | Wood | Atribut Kayu |
| 光属性 → **Light** | `vstring:1505093` | 光属性 | Light | Atribut Cahaya |
| 闇属性 → **Dark** | `vstring:1505094` | 闇属性 | Dark | Atribut Kegelapan |
| 無属性 → **Non-Elemental** | `vstring:1505096` | 無属性 | Non-Elemental | Atribut Non-Elemen |
| 燃焼 → **Burn** | `vstring:1497067` | 燃焼 | Burn | Terbakar |
| 凍結 → **Frozen / Freeze** | `vstring:1497481` | 凍結 | Frozen | Beku |
| 感電 → **Electrocuted / Shock** | `vstring:1497249` | 感電 | Electrocuted | Tersengat |
| 腐食 → **Corrosion** | `vstring:1497280` | 腐食 | Corrosion | Korosi |
| 裂傷 → **Laceration** | `vstring:1497385` | 裂傷 | Laceration | Luka Robek |
| 湿潤 → **Wet** | `vstring:1525823` | 敵にダメージを与えた時、自身が「湿潤」状態なら、「湿潤」を消費し、自身の位置に水竜巻を1つ生成して、敵に<color=#02a0e9>水属... | When dealing damage to an enemy while under the Wet state, consumes W... | Saat memberikan DMG kepada musuh, jika diri sendiri berada dalam stat... |
| 麻痺 → **Paralyzed / Paralysis** | `vstring:1497473` | 麻痺 | Paralysis | Lumpuh |
| 束縛 → **Bind / Bound** | `vstring:1497602` | 防護束縛 | Protective Bind | Ikatan Pelindung |
| 農園 → **Farm** | `vstring:1504613` | 農園 | Farm | Ladang |
| 開墾 → **Clear Land / Land Clearing** | `vstring:1559019` | 開墾 | Clear Land | Buka Lahan |
| クラフト → **Crafting / Craft** | `vstring:1495260` | 簡易クラフト | Quick Craft | Craft Sederhana |
| 伐採 → **Logging / Chop** | `vstring:1504616` | 伐採 | Logging | Penebangan |
| 水やり → **Watering** | `vstring:1512709` | 水やり | Watering | Penyiraman |
| 採掘 → **Mining** | `vstring:1495871` | 自分で採掘しないと駄目？ | Do I Really Have to Mine It Myself? | Harus Menambang Sendiri? |
| 鍛造 → **Forging** | `vstring:1512746` | 鍛造 | Forging | Penempaan |
| スーニヤ → **Sunya** | `vstring:1496797` | BWスーニヤの侵蝕 | BW Sunya's Erosion | Erosi Sunya BW |
| アニス → **Anais** | `vstring:1498238` | アニス | Anais | Anais |
| シャル → **Shalle** | `vstring:1498229` | シャル | Shalle | Shalle |
| ファランタ → **Faridah** | `vstring:1498232` | ファランタ | Faridah | Faridah |
| ポンポン → **Pengpeng** | `vstring:1498187` | ポンポン | Pengpeng | Pammy |
| ミィティ → **Mitty** | `vstring:1498220` | ミィティ | Mitty | Mitty |
| モーレン → **Morwyn** | `vstring:1498226` | モーレン | Morwyn | Morwyn |
| カタル → **Katalua** | `vstring:1498223` | カタル | Katalua | Katalua |
| ルビーナ → **Ruby** | `vstring:1498199` | ルビーナ | Ruby | Ruby |
| ペイペイ → **PeiPei** | `vstring:1498190` | ペイペイ | PeiPei | PeiPei |
| 源千代 → **Minamoto Chiyo** | `vstring:1498202` | 源千代 | Minamoto Chiyo | Minamoto Chiyo |
| 蘭香子 → **Lan Xiangzi** | `vstring:1498247` | 蘭香子 | Lan Xiangzi | Lankaizi |
| キャスベル → **Cathbelle** | `vstring:1498235` | キャスベル | Cathbelle | Cathbelle |
| メーツァ → **Metsa** | `vstring:1498208` | メーツァ | Metsa | Metsa |
| テララ → **Terara** | `vstring:1498214` | テララ | Terara | Terara |
| ルルカ → **Luruka** | `vstring:1498217` | ルルカ | Luruka | Luruka |
| アビィ → **Abby** | `vstring:1498211` | アビィ | Abby | Abby |
| 寒悠悠 → **Han Youyou** | `vstring:1498183` | 寒悠悠 | Han Youyou | Han Youyou |
| 塗山小玉 → **Tushan Xiaoyu** | `vstring:1498193` | 塗山小玉 | Tushan Xiaoyu | Tushan Xiaoyu |
| シンフォーリア → **Symphoria** | `vstring:1498205` | シンフォーリア | Symphoria | Symphoria |
| ロミミ → **Romimi** | `vstring:1507351` | ロミミ | Romimi | Romimi |
| パリリ → **Pariri** | `vstring:1507343` | パリリ | Pariri | Pariri |
| シロロ → **Shiroro** | `vstring:1507339` | シロロ | Shiroro | Shiroro |
| フリス → **Fleece** | `vstring:1496630` | フリス | Fleece | Fleece |
| 都市国家フリス → **Fleece City** | `vstring:1496629` | 都市国家フリス | Fleece City | Negara Kota Fleece |
| シャルル → **Charlulu** | `vstring:1529573` | シャルル | Charlulu | Charlulu |
| 芽吹の谷 → **Sprout Valley** | `vstring:1496627` | 芽吹の谷 | Sprout Valley | Lembah Tunas |
| エヴァーガーデン → **Garden of Evergreen** | `vstring:1562230` | エヴァーガーデン | Garden of Evergreen | Garden of Evergreen |
| 風隠れ岩 → **Windbreak Weir** | `vstring:1510244` | 風隠れ岩 | Windbreak Weir | Batu Tersembunyi Angin |
| レーブ → **Lebe** | `vstring:1510252` | レーブ | Lebe | Rave |
| 鏡花州 → **Jinghua Cape** | `vstring:1510245` | 鏡花州 | Jinghua Cape | Jinghua Cape |
| ロースランサ → **Lors Lains** | `vstring:1510241` | ロースランサ | Lors Lains | Lors Lains |
| 吉逸楼 → **Jiyi Pavilion** | `vstring:1498189` | ちょっとばかりカンフーの心得があるカンフーマニアのパミー。 ↵ 鏡花州の吉逸楼の常連。ペイペイの親友で、いつもみんなの世話になっている。過去に... | A kung-fu-obsessed Pammy who knows a thing or two about martial arts.... | Pammy, penggemar kungfu yang memiliki sedikit keahlian kungfu. ↵ Pelang... |
| アヴァリアン → **Averian** | `vstring:1510243` | アヴァリアン | Averian | Averian |
| ロージア帝国 → **Rosier Empire** | `vstring:1510236` | ロージア帝国 | Rosier Empire | Kekaisaran Rosier |
| ロジニア連邦 → **Rogenia Union** | `vstring:1510237` | ロジニア連邦 | Rogenia Union | Federasi Rogenia |
| カルノン療養院 → **Carnon Sanatorium** | `vstring:1518787` | カルノン療養院 | Carnon Sanatorium | Sanatorium Carnon |
| 迷跡の森 → **Forest of Lost Traces** | `vstring:1512455` | 迷跡の森 | Forest of Lost Traces | Hutan Jejak Tersesat |
| 獣人 → **Furrian** | `vstring:1510240` | 獣人 | Furrian | Furrian |
| パミー → **Pammy** | `vstring:1527261` | パミー | Pammy | Pammy |
| 異生類 → **Unique Class** | `vstring:1521613` | 異生類 | Unique Class | Allogenean |
| 幻生類 → **Fantasy Class** | `vstring:1521618` | 幻生類 | Fantasy Class | Phantasm-Type |
| 獣形族 → **Beast Family** | `vstring:1521614` | 獣形族 | Beast Family | Beast-Type |
| 翼形族 → **Feather Family** | `vstring:1521615` | 翼形族 | Feather Family | Wing-Type |
| 鱗形族 → **Scale Family** | `vstring:1521616` | 鱗形族 | Scale Family | Scale-Type |
| 精鬼族 → **Spirit Family** | `vstring:1521620` | 精鬼族 | Spirit Family | Spirit-Type |
| クロディーメ → **Sheepuff** | `vstring:1501067` | クロディーメ | Sheepuff | Sheepuff |
| モルフォーレ → **Phantomfly** | `vstring:1501005` | モルフォーレ | Phantomfly | Phantomfly |
| キャバード → **Cabbird** | `vstring:1500913` | キャバード | Cabbird | Cabbird |
| メテオール → **Staray** | `vstring:1500941` | メテオール | Staray | Staray |
| モフリーネ → **Downybrinny** | `vstring:1501048` | モフリーネ | Downybrinny | Mofreene |
| ナイトフォール → **Vespervamp** | `vstring:1501058` | ナイトフォール | Vespervamp | Vespervamp |
| モフンガ → **Snowpup** | `vstring:1500909` | モフンガ | Snowpup | Snowpup |
| フライリー → **Airay** | `vstring:1500940` | フライリー | Airay | Airay |
| スカイホーク → **Gusthawk** | `vstring:1500938` | スカイホーク | Gusthawk | Gusthawk |
| リーフォ → **Leafox** | `vstring:1501035` | リーフォ | Leafox | Leafho |
| モーモ → **Flamoo** | `vstring:1501026` | モーモ | Flamoo | Flamoo |
| モーキュン → **Mokoon** | `vstring:1501066` | モーキュン | Mokoon | Mokoon |
| スキャーク → **Scareclaw** | `vstring:1501073` | スキャーク | Scareclaw | Squeak |
| ピアッド → **Notepole** | `vstring:1501063` | ピアッド | Notepole | Notepole |
| セレーシャ → **Krisha** | `vstring:1501079` | セレーシャ | Krisha | Krisha |
| メーフィ → **Shwoof** | `vstring:1501086` | メーフィ | Shwoof | Shwoof |
| 糖鳥 → **Tangtang** | `vstring:1501156` | 糖啾はこのカンフーマスターの一番弟子にして、さいきょーの相棒だ！ ↵  ↵ はじめて見たときは、サンザシアメが空から落ちてきたかと思ったんだけど…... | Tangjiu is this kung fu master's number-one disciple and strongest pa... | Tangjiu adalah murid pertama sang master kung fu sekaligus partner te... |
| ビリバー → **Beaver** | `vstring:1501038` | ビリバー | Beaver | Beaver |
| ボマーク → **Puffershark** | `vstring:1501041` | ボマーク | Puffershark | Puffershark |
| 青華の幼狐 → **Jadefox** | `vstring:1501092` | 青華の幼狐 | Jadefox | Rubah Muda Qinghua |
| ブルーダ → **Bluda** | `vstring:1501006` | ブルーダ | Bluda | Bluda |
| キャンセル → **Cancel** | `vstring:1558043` | キャンセル | Cancel | Batal |
| 詳細 → **Details** | `vstring:1504518` | 詳細 | Details | Detail |
| ショップ → **Shop** | `vstring:1504654` | ショップ | Shop | Toko |
| クイック編成 → **Quick Formation** | `vstring:1554624` | クイック編成 | Quick Formation | Tim Cepat |
| 星灯り交換所 → **Starlight Exchange** | `vstring:1503898` | 星灯り交換所 | Starlight Exchange | Toko Penukaran Cahaya Bintang |
| プロミリア漫遊記 → **Promilia Travelogue** | `vstring:1519524` | プロミリア漫遊記 | Promilia Travelogue | Kronik Promilia |
