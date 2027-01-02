# Ruza-Lang Glossary & Vocabulary Consistency Index (`v0.10.17`)

Indexed directly against **`84,108` trilingual strings** (`80,973` `VStringPool` + `3,135` `Static UI KeyConfig`) across [`patches/full-en-3219598.json`](patches/full-en-3219598.json), [`patches/full-id-3219598.json`](patches/full-id-3219598.json), [`patches/static-ui-en-3219598.json`](patches/static-ui-en-3219598.json), and [`patches/static-ui-id-3219598.json`](patches/static-ui-id-3219598.json).

- **Indexed Canonical Terms:** `206` across `12` categories (`41,325` total cross-corpus occurrences)
- **Weighted Cross-Corpus Consistency:** **`99%` EN** · **`98.2%` ID**
- **Machine-Readable Raw Data:** [`patches/glossary-index.json`](patches/glossary-index.json) (verify anytime with `node tools/index-glossary.mjs --verify`)

## Core System & Progression

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| アズールプロミリア | **Azur Promilia** | **Azur Promilia** | 13 | 100.0% | 100.0% | `vstring:1496230`, `vstring:1496234`, `vstring:1519040` |
| プロミリア | **Promilia** | **Promilia** | 104 | 99.0% | 100.0% | `vstring:1496230`, `vstring:1496234`, `vstring:1498659` |
| 星臨者 | **Starborn** | **Starborn** | 2474 | 99.4% | 99.5% | `vstring:932999`, `vstring:1495768`, `vstring:1496386` |
| キボ | **Kibo** | **Kibo** | 4408 | 99.9% | 99.5% | `vstring:1504605`, `static_ui:A129BAD1`, `vstring:1495194` |
| キボファイト | **Kibo Fight** | **Kibo Fight** | 382 | 100.0% | 99.7% | `vstring:1510001`, `static_ui:5C5219C0`, `vstring:1496325` |
| アニマ | **Soul Essence** | **Soul Essence** | 218 | 99.5% | 99.1% | `vstring:1504448`, `static_ui:49DE5EC4`, `vstring:1496610` |
| スターリンク | **Starlink** | **Starlink** | 468 | 99.8% | 100.0% | `vstring:1504630`, `vstring:1495966`, `vstring:1495968` |
| 星識 | **Star Sense** | **Star Sense** | 111 | 100.0% | 98.2% | `static_ui:268CCE80`, `vstring:1496056`, `vstring:1496058` |
| 星脈 | **Starvein** | **Starvein** | 247 | 97.6% | 99.6% | `vstring:1562475`, `static_ui:A4717978`, `vstring:1495948` |
| 源脈 | **Source Vein** | **Vena Sumber** | 178 | 100.0% | 100.0% | `vstring:1561120`, `vstring:1496171`, `vstring:1496173` |
| 弦位 | **Constellation** | **Konstelasi** | 46 | 100.0% | 100.0% | `vstring:1521920`, `vstring:1521922`, `vstring:1521924` |
| 因子 | **Factor** | **Faktor** | 314 | 100.0% | 100.0% | `vstring:1560670`, `static_ui:F3DA8DB4`, `vstring:1496165` |
| 星祝 | **Starbless** | **Starbless** | 190 | 100.0% | 100.0% | `vstring:1503143`, `vstring:1496080`, `vstring:1496082` |
| 原初の潮 | **Primordial Tide** | **Primordial Tide** | 37 | 100.0% | 100.0% | `vstring:1502156`, `vstring:1496608`, `vstring:1496619` |
| 聖樹の楔 | **Sacred Tree Wedge** | **Pasak Pohon Suci** | 109 | 100.0% | 93.6% | `vstring:1503924`, `vstring:1527495`, `vstring:1527496` |
| 共鳴 | **Resonance** | **Resonansi** | 228 | 79.4% | 79.4% | `vstring:1495193`, `vstring:1495375`, `vstring:1495379` |
| 調律 | **Attunement** | **Penyelarasan / Attunement** | 125 | 100.0% | 100.0% | `vstring:1502931`, `static_ui:E4A2FB18`, `vstring:1496650` |
| 危機討伐 | **Crisis Subjugation** | **Penaklukan Krisis** | 60 | 100.0% | 100.0% | `vstring:1505041`, `vstring:1496531`, `vstring:1496533` |

## Items, Currencies & Loot

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| アイテム | **Item** | **Item** | 276 | 96.7% | 98.9% | `vstring:1504450`, `static_ui:DE24BFB7`, `vstring:1495898` |
| 秘虹晶 | **Astral Gem** | **Astral Gem** | 23 | 100.0% | 87.0% | `vstring:1504669`, `vstring:1509986`, `vstring:1509994` |
| 星虹 | **Astral Rainbow** | **Astral Rainbow** | 21 | 100.0% | 100.0% | `vstring:1504712`, `vstring:1504453`, `vstring:1517203` |
| 恩恵石 | **Boonstone** | **Boonstone** | 76 | 100.0% | 100.0% | `vstring:1562813`, `vstring:1495745`, `vstring:1495746` |
| 流光の欠片 | **Starlight Shard** | **Serpihan Cahaya Alir** | 18 | 100.0% | 77.8% | `vstring:1504825`, `vstring:1511566`, `vstring:1511567` |
| 無垢な痕跡 | **Pure Memory Trace** | **Jejak Kenangan Murni** | 9 | 100.0% | 100.0% | `vstring:1502824`, `vstring:1509986`, `vstring:1509988` |
| 析光の痕跡 | **Refracted Memory Trace** | **Jejak Kenangan Terbias** | 4 | 100.0% | 100.0% | `vstring:1502832`, `vstring:1509992`, `vstring:1510000` |
| 煌めく痕跡 | **Gleaming Trace** | **Jejak Berkilau** | 5 | 100.0% | 100.0% | `vstring:1502829`, `vstring:1507265`, `vstring:1509986` |
| 星脈結晶 | **Starflow Crystal** | **Kristal Starflow** | 10 | 100.0% | 100.0% | `vstring:1502149`, `vstring:1502675`, `vstring:1502684` |
| ステラカード | **Starlink Card** | **Kartu Starlink** | 121 | 100.0% | 100.0% | `vstring:1502903`, `static_ui:0A7AE79B`, `vstring:1495814` |
| 伝書契約 | **Courier Pact** | **Kontrak Surat** | 24 | 100.0% | 100.0% | `vstring:1519191`, `vstring:1503022`, `vstring:1503023` |
| ユニ | **Uni** | **Uni** | 433 | 97.2% | 97.2% | `vstring:1504671`, `vstring:1502149`, `vstring:1507276` |
| レシピ | **Recipe** | **Resep** | 128 | 100.0% | 96.1% | `vstring:1512965`, `vstring:1502855`, `vstring:1504221` |
| 宝箱 | **Treasure Chest / Chest** | **Peti Harta / Peti** | 140 | 100.0% | 99.3% | `vstring:1510822`, `vstring:1496010`, `vstring:1496012` |
| スタミナ薬 | **Stamina Potion** | **Ramuan Stamina** | 5 | 100.0% | 100.0% | `static_ui:18FE9BB6`, `static_ui:3BDD4A25`, `static_ui:79B03DDE` |

## Skills, Combat & Timing

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| スキル | **Skill / Art** | **Skill / Art** | 2089 | 100.0% | 99.5% | `vstring:1504835`, `static_ui:699143B1`, `vstring:1495194` |
| 星極スキル | **Stardecree Art** | **Stardecree Art** | 195 | 100.0% | 100.0% | `vstring:1519380`, `vstring:1495210`, `vstring:1495229` |
| 星響スキル | **Starcall Art** | **Starcall Art** | 223 | 100.0% | 100.0% | `vstring:1510305`, `static_ui:BE9A7AEA`, `vstring:1495208` |
| 星閃スキル | **Starlink Art** | **Starlink Art** | 113 | 100.0% | 100.0% | `vstring:1526781`, `static_ui:1988451D`, `vstring:1495202` |
| 星極チャージ | **Stardecree Charge** | **Stardecree Charge** | 65 | 100.0% | 100.0% | `vstring:1526997`, `vstring:1495194`, `vstring:1495202` |
| キボ特殊スキル | **Kibo Art** | **Kibo Art** | 107 | 100.0% | 100.0% | `vstring:1495194`, `vstring:1495206`, `vstring:1495224` |
| 刻印 | **Sigil** | **Sigil** | 484 | 99.0% | 99.2% | `vstring:1497107`, `vstring:1495192`, `vstring:1495204` |
| 通常攻撃 | **Normal Attack** | **Serangan Normal** | 227 | 100.0% | 100.0% | `vstring:1496978`, `static_ui:0FDF0266`, `vstring:1495190` |
| チャージ攻撃 | **Heavy Attack** | **Serangan Berat** | 300 | 100.0% | 100.0% | `vstring:1496980`, `vstring:1495190`, `vstring:1495202` |
| EXダメージ | **Overlimit DMG** | **DMG Overlimit** | 149 | 100.0% | 100.0% | `vstring:1526903`, `vstring:1496443`, `vstring:1496445` |
| EX強度 | **Overlimit Power** | **Kekuatan Overlimit** | 279 | 100.0% | 100.0% | `vstring:1495607`, `vstring:1495200`, `vstring:1495204` |
| ブレイク効率 | **Stance Break Efficiency** | **Efisiensi Stance Break** | 150 | 100.0% | 100.0% | `vstring:1495610`, `vstring:1495186`, `vstring:1495206` |
| ファイアボール | **Fireball** | **Bola Api / Fireball** | 54 | 100.0% | 100.0% | `vstring:1523144`, `vstring:1497642`, `vstring:1497650` |
| 火球 | **Fireball** | **Bola Api** | 13 | 100.0% | 100.0% | `vstring:1024432`, `vstring:1523145`, `vstring:1523147` |
| ブレイク | **Break** | **Break** | 288 | 96.5% | 99.3% | `vstring:1496984`, `vstring:1495186`, `vstring:1495206` |
| アーマーブレイク | **Armor Break** | **Armor Break** | 22 | 100.0% | 100.0% | `vstring:1497762`, `vstring:1526494`, `vstring:1526495` |
| ジャストガード | **Perfect Guard** | **Perfect Guard** | 40 | 100.0% | 100.0% | `vstring:1526784`, `vstring:1496401`, `vstring:1496403` |
| ジャストパリィ | **Perfect Parry** | **Perfect Parry** | 37 | 97.3% | 100.0% | `vstring:1526827`, `vstring:1496401`, `vstring:1496403` |
| ジャスト回避 | **Perfect Dodge** | **Perfect Dodge** | 18 | 88.9% | 100.0% | `vstring:1510370`, `vstring:1496395`, `vstring:1496397` |

## Stats & Attributes

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 攻撃力 | **ATK / Attack** | **ATK / Serangan** | 1837 | 99.9% | 99.8% | `vstring:1495586`, `static_ui:067F5283`, `vstring:1495590` |
| 防御力 | **DEF / Defense** | **DEF / Pertahanan** | 626 | 99.8% | 100.0% | `vstring:1495611`, `vstring:1495262`, `vstring:1495264` |
| 会心率 | **Crit Rate** | **Crit Rate** | 492 | 100.0% | 100.0% | `vstring:1495594`, `vstring:1495188`, `vstring:1495222` |
| 会心ダメージ | **Crit DMG** | **Crit DMG** | 287 | 99.3% | 99.0% | `vstring:1495595`, `vstring:1495188`, `vstring:1495190` |
| 属性ダメージ | **Elemental DMG** | **DMG Elemen** | 2480 | 100.0% | 100.0% | `vstring:1495182`, `vstring:1495184`, `vstring:1495196` |

## Elements

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 火属性 | **Fire** | **Api** | 437 | 100.0% | 100.0% | `vstring:1505084`, `vstring:1495184`, `vstring:1495196` |
| 水属性 | **Water** | **Air** | 306 | 100.0% | 100.0% | `vstring:1505091`, `vstring:1495603`, `vstring:1495623` |
| 風属性 | **Wind** | **Angin** | 341 | 100.0% | 100.0% | `vstring:1505085`, `vstring:1495182`, `vstring:1495196` |
| 地属性 | **Earth** | **Tanah** | 284 | 100.0% | 100.0% | `vstring:1505087`, `vstring:1495214`, `vstring:1495600` |
| 雷属性 | **Lightning** | **Petir** | 346 | 100.0% | 100.0% | `vstring:1505092`, `vstring:1495604`, `vstring:1495615` |
| 氷属性 | **Ice** | **Es** | 272 | 100.0% | 100.0% | `vstring:1505089`, `vstring:1495602`, `vstring:1495618` |
| 木属性 | **Wood** | **Kayu** | 293 | 100.0% | 100.0% | `vstring:1505088`, `vstring:1495601`, `vstring:1495625` |
| 光属性 | **Light** | **Cahaya** | 248 | 100.0% | 100.0% | `vstring:1505093`, `vstring:1495212`, `vstring:1495214` |
| 闇属性 | **Dark** | **Kegelapan / Gelap** | 289 | 99.7% | 100.0% | `vstring:1505094`, `vstring:1495218`, `vstring:1495606` |
| 無属性 | **Non-Elemental** | **Non-Elemen** | 118 | 93.2% | 100.0% | `vstring:1505096`, `vstring:1495597`, `vstring:1495627` |

## Status Effects

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 燃焼 | **Burn** | **Terbakar / Bakar** | 43 | 95.3% | 79.1% | `vstring:1497067`, `vstring:1496658`, `vstring:1497158` |
| 凍結 | **Frozen / Freeze** | **Beku** | 51 | 88.2% | 82.4% | `vstring:1497481`, `vstring:1497479`, `vstring:1497480` |
| 感電 | **Electrocuted / Shock** | **Tersengat / Setrum** | 37 | 100.0% | 91.9% | `vstring:1497249`, `vstring:1505360`, `vstring:1521155` |
| 腐食 | **Corrosion** | **Korosi** | 66 | 100.0% | 100.0% | `vstring:1497280`, `vstring:1525875`, `vstring:1525876` |
| 裂傷 | **Laceration** | **Luka Robek / Robek** | 33 | 100.0% | 100.0% | `vstring:1497385`, `vstring:1497677`, `vstring:1497679` |
| 湿潤 | **Wet** | **Basah** | 14 | 100.0% | 100.0% | `vstring:1525823`, `vstring:1525824`, `vstring:1525855` |
| 麻痺 | **Paralyzed / Paralysis** | **Lumpuh** | 25 | 100.0% | 96.0% | `vstring:1497473`, `vstring:1505137`, `vstring:1525545` |
| 束縛 | **Bind / Bound** | **Terikat / Ikat** | 35 | 68.6% | 60.0% | `vstring:1497602`, `vstring:1510944`, `vstring:1526083` |

## Farm & Life Professions

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 農園 | **Farm** | **Ladang** | 729 | 99.9% | 99.3% | `vstring:1504613`, `static_ui:mainMenu_home`, `vstring:1495291` |
| 開墾 | **Clear Land / Land Clearing** | **Pembukaan Lahan** | 58 | 87.9% | 41.4% | `vstring:1559019`, `static_ui:7EF5043D`, `vstring:1495785` |
| クラフト | **Crafting / Craft** | **Craft** | 20 | 90.0% | 90.0% | `vstring:1495260`, `vstring:1495941`, `vstring:1495942` |
| 伐採 | **Logging / Chop** | **Penebangan / Tebang** | 43 | 93.0% | 88.4% | `vstring:1504616`, `vstring:1495865`, `vstring:1495866` |
| 水やり | **Watering** | **Penyiraman / Siram** | 41 | 100.0% | 75.6% | `vstring:1512709`, `static_ui:017560E0`, `vstring:1495925` |
| 採掘 | **Mining** | **Pertambangan / Tambang** | 49 | 93.9% | 91.8% | `vstring:1495871`, `vstring:1495872`, `vstring:1495874` |
| 鍛造 | **Forging** | **Penempaan / Tempa** | 30 | 93.3% | 96.7% | `vstring:1512746`, `vstring:1495361`, `vstring:1495937` |

## Homestead, Crops & Materials

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 月光麻 | **Moonflax** | **Rami Bulan** | 27 | 100.0% | 100.0% | `vstring:1502405`, `vstring:1502407`, `vstring:1502578` |
| クモノワタ | **Cloudcotton** | **Kapas Awan** | 25 | 100.0% | 100.0% | `vstring:1502410`, `vstring:1502411`, `vstring:1502580` |
| 金麦 | **Goldwheat** | **Gandum Emas** | 239 | 100.0% | 100.0% | `vstring:1512699`, `static_ui:73322BBD`, `vstring:1495827` |
| まんぷくコーン | **Bountiful Corn** | **Jagung Melimpah** | 49 | 100.0% | 100.0% | `vstring:1512700`, `vstring:1502498`, `vstring:1502499` |
| 紅あまダイコン | **Crispheart Redroot** | **Lobak Merah Manis** | 36 | 100.0% | 100.0% | `vstring:1512701`, `vstring:1502508`, `vstring:1502509` |
| シンゲツイモ | **Crescent Yam** | **Ubi Bulan Sabit** | 90 | 100.0% | 100.0% | `vstring:1512702`, `vstring:1502518`, `vstring:1502519` |
| レッチルフ | **Wolf Pepper** | **Cabai Serigala** | 75 | 100.0% | 100.0% | `vstring:1512703`, `vstring:1501847`, `vstring:1502528` |
| 潤いトマト | **Red Tomato** | **Tomat Merah** | 126 | 100.0% | 100.0% | `vstring:1512704`, `vstring:1502538`, `vstring:1502539` |
| あまキャベツ | **Sugarheart Cabbage** | **Kubis Manis** | 46 | 100.0% | 100.0% | `vstring:1512705`, `vstring:1502558`, `vstring:1502559` |
| ペペ | **Paipai** | **Paipai** | 89 | 100.0% | 100.0% | `vstring:1512706`, `vstring:1502587`, `vstring:1502588` |
| スイミツカ | **Waterspirit Melon** | **Melon Roh Air** | 36 | 100.0% | 100.0% | `vstring:1512707`, `vstring:1502548`, `vstring:1502549` |
| キンサカボチャ | **Goldsand Pumpkin** | **Labu Pasir Emas** | 36 | 100.0% | 100.0% | `vstring:1512708`, `vstring:1502568`, `vstring:1502569` |
| 片塵石 | **Dust Stone** | **Batu Debu** | 26 | 100.0% | 100.0% | `vstring:1502310`, `vstring:1502052`, `vstring:1502053` |
| 堅岩石 | **Hard Rock** | **Batu Kokoh** | 13 | 100.0% | 100.0% | `vstring:1502315`, `vstring:1502647`, `vstring:1502648` |
| 風銅鉱 | **Windcopper Ore** | **Bijih Tembaga Angin** | 23 | 100.0% | 91.3% | `vstring:1502382`, `vstring:1496735`, `vstring:1496769` |
| 閃錫鉱 | **Glinttin Ore** | **Bijih Timah Kilau** | 7 | 100.0% | 100.0% | `vstring:1502385`, `vstring:1512258`, `vstring:1526132` |
| 鏡鉄鉱 | **Mirroriron Ore** | **Bijih Besi Cermin** | 9 | 100.0% | 100.0% | `vstring:1502387`, `vstring:1496734`, `vstring:1496768` |
| 空鉄鉱 | **Voidiron Ore** | **Bijih Besi Hampa** | 3 | 100.0% | 100.0% | `vstring:1502393`, `vstring:1502657`, `vstring:1512260` |
| 閃硝鉱 | **Flashnitre Ore** | **Bijih Sendawa Kilat** | 7 | 100.0% | 100.0% | `vstring:1502396`, `vstring:1530169`, `vstring:1544025` |
| 星輝鉱 | **Starglow Ore** | **Bijih Kilau Bintang** | 40 | 100.0% | 97.5% | `vstring:1510465`, `vstring:1502599`, `vstring:1506858` |
| 紡ぎ車 | **Spinning Wheel** | **Roda Pemintal** | 15 | 100.0% | 100.0% | `vstring:1512298`, `vstring:1502618`, `vstring:1504553` |
| 採鉱場 | **Mine** | **Tambang** | 148 | 100.0% | 100.0% | `vstring:1506851`, `vstring:1502313`, `vstring:1502314` |
| 畑小屋 | **Farming Hut** | **Pondok Ladang** | 24 | 100.0% | 100.0% | `vstring:1510424`, `vstring:1505747`, `vstring:1505748` |
| 共鳴の石台 | **Resonance Stone Platform** | **Altar Batu Resonansi** | 33 | 100.0% | 100.0% | `vstring:1510326`, `vstring:1502906`, `vstring:1504545` |
| 牧場 | **Ranch** | **Peternakan** | 88 | 98.9% | 100.0% | `vstring:1558034`, `vstring:1502330`, `vstring:1506343` |

## Characters & Factions

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| スーニヤ | **Sunya** | **Sunya** | 349 | 99.1% | 99.1% | `vstring:1496797`, `vstring:1503922`, `vstring:1505281` |
| アニス | **Anais** | **Anais** | 97 | 100.0% | 100.0% | `vstring:1498238`, `vstring:1496517`, `vstring:1496702` |
| シャル | **Shalle** | **Shalle** | 291 | 89.3% | 89.3% | `vstring:1498229`, `vstring:1496487`, `vstring:1496670` |
| ファランタ | **Faridah** | **Faridah** | 184 | 100.0% | 100.0% | `vstring:1498232`, `vstring:1496499`, `vstring:1496682` |
| ポンポン | **Pengpeng** | **Pengpeng** | 122 | 96.7% | 96.7% | `vstring:1498187`, `vstring:1496503`, `vstring:1498305` |
| ミィティ | **Mitty** | **Mitty** | 397 | 99.2% | 100.0% | `vstring:1498220`, `vstring:1495698`, `vstring:1496505` |
| モーレン | **Morwyn** | **Morwyn** | 129 | 100.0% | 100.0% | `vstring:1498226`, `static_ui:C3BF3750`, `vstring:1495897` |
| カタル | **Katalua** | **Katalua** | 141 | 99.3% | 94.3% | `vstring:1498223`, `vstring:1498423`, `vstring:1498425` |
| ルビーナ | **Ruby** | **Ruby** | 177 | 99.4% | 100.0% | `vstring:1498199`, `vstring:1496513`, `vstring:1498343` |
| ペイペイ | **PeiPei** | **PeiPei** | 196 | 98.5% | 99.5% | `vstring:1498190`, `vstring:1496519`, `vstring:1498189` |
| 源千代 | **Minamoto Chiyo** | **Minamoto Chiyo** | 149 | 98.7% | 99.3% | `vstring:1498202`, `vstring:1496645`, `vstring:1496647` |
| 蘭香子 | **Lan Xiangzi** | **Lan Xiangzi** | 117 | 100.0% | 94.0% | `vstring:1498247`, `vstring:1496523`, `vstring:1496701` |
| キャスベル | **Cathbelle** | **Cathbelle** | 110 | 100.0% | 99.1% | `vstring:1498235`, `vstring:1496515`, `vstring:1498463` |
| メーツァ | **Metsa** | **Metsa** | 328 | 99.7% | 99.7% | `vstring:1498208`, `static_ui:768F7413`, `vstring:1496509` |
| テララ | **Terara** | **Terara** | 648 | 99.4% | 100.0% | `vstring:1498214`, `static_ui:262E372A`, `vstring:1496491` |
| ルルカ | **Luruka** | **Luruka** | 687 | 100.0% | 100.0% | `vstring:1498217`, `static_ui:E5A0E335`, `vstring:1496495` |
| アビィ | **Abby** | **Abby** | 533 | 99.4% | 99.4% | `vstring:1498211`, `vstring:1495760`, `vstring:1496507` |
| 寒悠悠 | **Han Youyou** | **Han Youyou** | 143 | 100.0% | 100.0% | `vstring:1498183`, `vstring:1496497`, `vstring:1496648` |
| 塗山小玉 | **Tushan Xiaoyu** | **Tushan Xiaoyu** | 119 | 100.0% | 100.0% | `vstring:1498193`, `vstring:1495762`, `vstring:1496511` |
| シンフォーリア | **Symphoria** | **Symphoria** | 358 | 100.0% | 99.4% | `vstring:1498205`, `static_ui:599743C3`, `vstring:1496493` |
| ロミミ | **Romimi** | **Romimi** | 53 | 100.0% | 100.0% | `vstring:1507351`, `vstring:1507352`, `vstring:1507353` |
| パリリ | **Pariri** | **Pariri** | 50 | 100.0% | 100.0% | `vstring:1507343`, `vstring:1507344`, `vstring:1507345` |
| シロロ | **Shiroro** | **Shiroro** | 156 | 98.7% | 100.0% | `vstring:1507339`, `vstring:1507604`, `vstring:1507606` |
| リリカ | **Lirika** | **Lirika** | 169 | 95.3% | 86.4% | `vstring:1528019`, `vstring:1495898`, `vstring:1502184` |
| アイオリアン | **Aeolian** | **Aeolian** | 161 | 99.4% | 93.8% | `vstring:1543409`, `vstring:1520717`, `vstring:1527600` |
| 進化教団 | **Evolution Cult** | **Evolution Cult** | 192 | 95.8% | 66.1% | `vstring:1505288`, `vstring:1505289`, `vstring:1505290` |
| 赤蠍 | **Red Scorpion Gang** | **Kelompok Kalajengking Merah** | 142 | 98.6% | 66.2% | `vstring:1505269`, `vstring:1505270`, `vstring:1505271` |
| 冒険者ギルド | **Adventurers' Guild** | **Guild Petualang** | 146 | 100.0% | 100.0% | `vstring:1509358`, `vstring:1498252`, `vstring:1498782` |

## Regions, Camps & Races

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| フリス | **Fleece** | **Fleece** | 1147 | 99.8% | 99.8% | `vstring:1496630`, `vstring:1495687`, `vstring:1495688` |
| 都市国家フリス | **Fleece City** | **Kota Fleece / Fleece City** | 32 | 100.0% | 100.0% | `vstring:1496629`, `vstring:1495949`, `vstring:1495953` |
| シャルル | **Charlulu** | **Charlulu** | 688 | 99.3% | 99.0% | `vstring:1529573`, `vstring:1495673`, `vstring:1495674` |
| 芽吹の谷 | **Sprout Valley** | **Lembah Tunas** | 382 | 100.0% | 100.0% | `vstring:1496627`, `static_ui:9324785F`, `vstring:1495851` |
| エヴァーガーデン | **Garden of Evergreen** | **Garden of Evergreen** | 51 | 100.0% | 100.0% | `vstring:1562230`, `vstring:1498375`, `vstring:1498377` |
| 風隠れ岩 | **Windbreak Weir** | **Karang Pelindung Angin** | 153 | 100.0% | 100.0% | `vstring:1510244`, `vstring:1496368`, `vstring:1498222` |
| メルトレイク | **Melt Lake** | **Danau Melt** | 118 | 100.0% | 100.0% | `vstring:1512454`, `vstring:1495980`, `vstring:1507978` |
| 飛空船 | **Airship** | **Kapal Udara** | 248 | 100.0% | 95.2% | `vstring:1562293`, `vstring:1498579`, `vstring:1501236` |
| 辰王朝 | **Chen Dynasty** | **Dinasti Chen** | 113 | 100.0% | 100.0% | `vstring:986691`, `vstring:1498503`, `vstring:1498551` |
| レーブ | **Lebe** | **Lebe** | 12 | 83.3% | 100.0% | `vstring:1510252`, `vstring:1498201`, `vstring:1518739` |
| 鏡花州 | **Jinghua Cape** | **Jinghua Cape / Provinsi Jinghua** | 122 | 90.2% | 97.5% | `vstring:1510245`, `vstring:1498189`, `vstring:1498192` |
| ロースランサ | **Lors Lains** | **Lors Lains** | 66 | 100.0% | 100.0% | `vstring:1510241`, `vstring:1498207`, `vstring:1498385` |
| 吉逸楼 | **Jiyi Pavilion** | **Paviliun Jiyi** | 35 | 100.0% | 100.0% | `vstring:1498189`, `vstring:1498192`, `vstring:1498317` |
| アヴァリアン | **Averian** | **Averian** | 64 | 100.0% | 100.0% | `vstring:1510243`, `vstring:1498231`, `vstring:1498658` |
| ロージア帝国 | **Rosier Empire** | **Kekaisaran Rosier** | 112 | 100.0% | 97.3% | `vstring:1510236`, `vstring:1498237`, `vstring:1498739` |
| ロジニア連邦 | **Rogenia Union** | **Federasi Rogenia** | 28 | 92.9% | 100.0% | `vstring:1510237`, `static_ui:5D097238`, `vstring:1498731` |
| カルノン療養院 | **Carnon Sanatorium** | **Sanatorium Carnon** | 25 | 100.0% | 100.0% | `vstring:1518787`, `vstring:1498240`, `vstring:1498746` |
| 迷跡の森 | **Forest of Lost Traces** | **Hutan Jejak Hilang** | 75 | 98.7% | 98.7% | `vstring:1512455`, `vstring:1509212`, `vstring:1509214` |
| 獣人 | **Furrian** | **Furrian** | 259 | 100.0% | 92.7% | `vstring:1510240`, `vstring:1496632`, `vstring:1498237` |
| 翼人 | **Wingfolk** | **Wingfolk** | 481 | 82.3% | 68.4% | `vstring:1498417`, `vstring:1498421`, `vstring:1498453` |
| 竜人 | **Dragonkin** | **Dragonkin** | 154 | 76.0% | 76.6% | `vstring:1527258`, `vstring:1498391`, `vstring:1504886` |
| パミー | **Pammy** | **Pammy** | 229 | 100.0% | 97.4% | `vstring:1527261`, `vstring:1495776`, `vstring:1498189` |

## Kibos & Taxonomy

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| 異生類 | **Unique Class** | **Kelas Unik** | 3 | 100.0% | 100.0% | `vstring:1521613`, `static_ui:B7FD28B0`, `static_ui:565A9460` |
| 幻生類 | **Fantasy Class** | **Kelas Fantasi** | 1 | 100.0% | 100.0% | `vstring:1521618` |
| 獣形族 | **Beast Family** | **Keluarga Buas** | 7 | 100.0% | 100.0% | `vstring:1521614`, `vstring:1502332`, `vstring:1502333` |
| 翼形族 | **Feather Family** | **Keluarga Sayap** | 14 | 85.7% | 64.3% | `vstring:1521615`, `vstring:1502335`, `vstring:1502336` |
| 鱗形族 | **Scale Family** | **Keluarga Sisik** | 6 | 100.0% | 100.0% | `vstring:1521616`, `vstring:1502338`, `vstring:1502339` |
| 精鬼族 | **Spirit Family** | **Keluarga Roh** | 6 | 100.0% | 100.0% | `vstring:1521620`, `vstring:1502368`, `vstring:1502369` |
| クロディーメ | **Sheepuff** | **Sheepuff** | 138 | 100.0% | 100.0% | `vstring:1501067`, `vstring:1495733`, `vstring:1495735` |
| モルフォーレ | **Phantomfly** | **Phantomfly** | 111 | 100.0% | 100.0% | `vstring:1501005`, `static_ui:3C3DF78D`, `vstring:1495805` |
| キャバード | **Cabbird** | **Cabbird** | 198 | 100.0% | 100.0% | `vstring:1500913`, `static_ui:11A7A705`, `vstring:1495713` |
| メテオール | **Staray** | **Staray** | 52 | 100.0% | 100.0% | `vstring:1500941`, `vstring:1495811`, `vstring:1495812` |
| モフリーネ | **Downybrinny** | **Downybrinny** | 99 | 100.0% | 100.0% | `vstring:1501048`, `vstring:1496157`, `vstring:1503802` |
| ナイトフォール | **Vespervamp** | **Vespervamp** | 67 | 100.0% | 100.0% | `vstring:1501058`, `vstring:1496271`, `vstring:1496273` |
| モフンガ | **Snowpup** | **Snowpup** | 75 | 100.0% | 100.0% | `vstring:1500909`, `vstring:1497281`, `vstring:1501444` |
| フライリー | **Airay** | **Airay** | 25 | 100.0% | 100.0% | `vstring:1500940`, `vstring:1503725`, `vstring:1505136` |
| スカイホーク | **Gusthawk** | **Gusthawk** | 151 | 100.0% | 100.0% | `vstring:1500938`, `vstring:1495677`, `vstring:1495809` |
| リーフォ | **Leafox** | **Leafox** | 101 | 100.0% | 100.0% | `vstring:1501035`, `vstring:1496118`, `vstring:1502792` |
| モーモ | **Flamoo** | **Flamoo** | 103 | 100.0% | 100.0% | `vstring:1501026`, `vstring:1496118`, `vstring:1502792` |
| モーキュン | **Mokoon** | **Mokoon** | 78 | 100.0% | 100.0% | `vstring:1501066`, `vstring:1503816`, `vstring:1503817` |
| スキャーク | **Scareclaw** | **Scareclaw** | 54 | 100.0% | 100.0% | `vstring:1501073`, `vstring:1503824`, `vstring:1503825` |
| ピアッド | **Notepole** | **Notepole** | 43 | 100.0% | 100.0% | `vstring:1501063`, `vstring:1502995`, `vstring:1503814` |
| セレーシャ | **Krisha** | **Krisha** | 56 | 100.0% | 100.0% | `vstring:1501079`, `vstring:1496283`, `vstring:1496285` |
| メーフィ | **Shwoof** | **Shwoof** | 53 | 100.0% | 100.0% | `vstring:1501086`, `vstring:1503836`, `vstring:1503837` |
| 糖鳥 | **Tangtang** | **Tangtang** | 6 | 100.0% | 100.0% | `vstring:1501156`, `vstring:1518793`, `vstring:1521132` |
| ビリバー | **Beaver** | **Beaver** | 79 | 100.0% | 100.0% | `vstring:1501038`, `vstring:1496118`, `vstring:1502792` |
| ボマーク | **Puffershark** | **Puffershark** | 90 | 100.0% | 100.0% | `vstring:1501041`, `vstring:1503798`, `vstring:1503799` |
| 青華の幼狐 | **Jadefox** | **Jadefox** | 41 | 100.0% | 100.0% | `vstring:1501092`, `vstring:1503842`, `vstring:1503843` |
| ブルーダ | **Bluda** | **Bluda** | 111 | 100.0% | 100.0% | `vstring:1501006`, `vstring:1496179`, `vstring:1503774` |
| ドゥル | **Doolu** | **Doolu** | 119 | 99.2% | 98.3% | `vstring:1500979`, `vstring:1496021`, `vstring:1496022` |
| ガヤック | **Gadu** | **Gadu** | 109 | 99.1% | 98.2% | `vstring:1500981`, `vstring:1501829`, `vstring:1502628` |
| ルビッツ | **Rubygrub** | **Rubygrub** | 74 | 93.2% | 100.0% | `vstring:1500984`, `vstring:1497133`, `vstring:1498383` |
| 大狼ウル | **Great Wolf Uru** | **Serigala Agung Uru** | 24 | 95.8% | 100.0% | `vstring:1501055`, `vstring:1503871`, `vstring:1503872` |
| ウル | **Uru** | **Uru** | 286 | 94.1% | 96.9% | `vstring:1500945`, `vstring:1498396`, `vstring:1498397` |
| ツリィフ | **Treef** | **Treef** | 49 | 100.0% | 100.0% | `vstring:1500927`, `vstring:1495742`, `vstring:1503712` |
| メロウミー | **Mellowmy** | **Mellowmy** | 59 | 94.9% | 94.9% | `vstring:1500957`, `static_ui:A0C4F95F`, `vstring:1502411` |
| ロイレー | **Royray** | **Royray** | 133 | 100.0% | 100.0% | `vstring:1505239`, `vstring:1498231`, `vstring:1498445` |
| シークリッド | **Seacliff** | **Seacliff** | 24 | 100.0% | 100.0% | `vstring:1521052`, `vstring:1505251`, `vstring:1518748` |
| カラベッコ | **Karabecco** | **Karabecco** | 90 | 100.0% | 100.0% | `vstring:1505355`, `vstring:1503852`, `vstring:1503853` |
| カラバード | **Karabird** | **Karabird** | 55 | 100.0% | 100.0% | `vstring:1505357`, `vstring:1503853`, `vstring:1505356` |
| フレイムラーガ | **Flameraga** | **Flameraga** | 54 | 100.0% | 100.0% | `vstring:1505412`, `vstring:1496301`, `vstring:1496303` |
| キングラーガ | **Kingraga** | **Kingraga** | 88 | 100.0% | 100.0% | `vstring:1501025`, `vstring:1496253`, `vstring:1496255` |
| ウーチ | **Woochi** | **Woochi** | 33 | 100.0% | 100.0% | `vstring:1505364`, `vstring:1518841`, `vstring:1527564` |
| ダルク | **Darc** | **Darc** | 7 | 100.0% | 100.0% | `vstring:1505107`, `vstring:1504947`, `vstring:1505285` |
| シローポコ | **Shiropopo** | **Shiropopo** | 4 | 100.0% | 100.0% | `vstring:1510081`, `vstring:1518810`, `vstring:1518975` |

## UI Actions & Modes

| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |
| :--- | :--- | :--- | ---: | ---: | ---: | :--- |
| キャンセル | **Cancel** | **Batal** | 59 | 98.3% | 100.0% | `vstring:1558043`, `static_ui:3186527E`, `vstring:1505775` |
| 詳細 | **Details** | **Detail** | 88 | 98.9% | 78.4% | `vstring:1504518`, `static_ui:115A59F3`, `vstring:1498524` |
| ショップ | **Shop** | **Toko** | 135 | 100.0% | 99.3% | `vstring:1504654`, `static_ui:2C7B38D6`, `vstring:1495769` |
| クイック編成 | **Quick Formation** | **Tim Cepat** | 5 | 100.0% | 100.0% | `vstring:1554624`, `static_ui:AAFE89E1`, `vstring:1554625` |
| 星灯り交換所 | **Starlight Exchange** | **Toko Cahaya Bintang** | 16 | 100.0% | 100.0% | `vstring:1503898`, `vstring:1504826`, `vstring:1511567` |
| プロミリア漫遊記 | **Promilia Travelogue** | **Kronik Promilia** | 10 | 100.0% | 60.0% | `vstring:1519524`, `vstring:1517204`, `vstring:1517205` |

## Repeated Standalone UI Vocabulary

Exact short UI strings appearing multiple times across `VStringPool` & `Static UI KeyConfig`:

| JP String | Count | English Raw Values (`patches/*-en-*`) | Indonesian Raw Values (`patches/*-id-*`) | Raw Keys |
| :--- | ---: | :--- | :--- | :--- |
| 未獲得 | 7 | `Not Obtained` (7x) | `Belum Diperoleh` (7x) | `vstring:1559577`, `static_ui:2B9220CC`, `static_ui:5DE39B67`, `static_ui:63FDBFA7`, `static_ui:BF3C6A10`, `static_ui:1DD67F0D` |
| 未解放 | 7 | `Locked` (7x) | `Belum Terbuka` (7x) | `vstring:1502133`, `static_ui:38DB6801`, `static_ui:2FCBCE2B`, `static_ui:AFEB931E`, `static_ui:C61EB884`, `static_ui:EABC9B5B` |
| 装備中 | 7 | `Equipped` (7x) | `Dipakai` (7x) | `vstring:1554544`, `static_ui:39F39A4F`, `static_ui:5623D539`, `static_ui:78BF126A`, `static_ui:78BF126A+1`, `static_ui:8D494593` |
| キャンセル | 6 | `Cancel` (6x) | `Batal` (6x) | `vstring:1558043`, `static_ui:3186527E`, `static_ui:4C347E95`, `static_ui:625FB26B`, `static_ui:625FB26B+1`, `static_ui:625FB26B+2` |
| 確認 | 6 | `Confirm` (6x) | `Konfirmasi` (6x) | `vstring:1519035`, `static_ui:CB185163+1`, `static_ui:02D9819D`, `static_ui:02D9819D+1`, `static_ui:CB185163`, `static_ui:E83A256E` |
| プレイヤー名 | 5 | `Player Name` (5x) | `Nama Pemain` (5x) | `vstring:1504632`, `static_ui:4422C323`, `static_ui:AB581AA0`, `static_ui:4B3EDBB3`, `static_ui:AE73A76A` |
| レベルアップ | 5 | `Level Up` (5x) | `Naik Level` (5x) | `vstring:1558048`, `static_ui:87A71736`, `static_ui:947D5155`, `static_ui:9FB475AF`, `static_ui:E643C719` |
| 主人公のアクセサリーx1 ↵ スタミナ薬x3 | 5 | `Protagonist Accessory x1 ↵ Stamina Potion x3` (5x) | `Aksesori Protagonis x1 ↵ Ramuan Stamina x3` (5x) | `static_ui:18FE9BB6`, `static_ui:3BDD4A25`, `static_ui:79B03DDE`, `static_ui:DBECD66E`, `static_ui:F1DF0036` |
| 再挑戦 | 5 | `Retry` (5x) | `Coba Lagi` (5x) | `vstring:1558068`, `static_ui:31878984`, `static_ui:992368D9`, `static_ui:C424F672`, `static_ui:E265E9B6` |
| 売り切れ | 5 | `Sold Out` (5x) | `Habis Terjual` (5x) | `vstring:1558576`, `static_ui:B45FA480`, `static_ui:ui_good_sold_out`, `static_ui:9789EA3D`, `static_ui:B12876C8` |
| 詳細 | 5 | `Details` (5x) | `Detail` (5x) | `vstring:1504518`, `static_ui:115A59F3`, `static_ui:4B10B4A7`, `static_ui:975E2A9C`, `static_ui:F26225BD` |
| 【未定】 | 4 | `[TBD]` (4x) | `[TBD]` (4x) | `static_ui:34BCD12A`, `static_ui:6C619074`, `static_ui:A8216F04`, `static_ui:A8B3B041` |
| お試し | 4 | `Trial` (4x) | `Uji Coba` (4x) | `vstring:1561916`, `static_ui:01285E09`, `static_ui:E42D27AD`, `static_ui:AF8B06F2` |
| クイック編成 | 4 | `Quick Formation` (4x) | `Tim Cepat` (4x) | `vstring:1554624`, `static_ui:AAFE89E1`, `static_ui:7F195F95`, `static_ui:B13EA6DF` |
| このエリアにドラッグ | 4 | `Drag to this area` (4x) | `Seret ke area ini` (4x) | `static_ui:3046D0E9+3`, `static_ui:3046D0E9`, `static_ui:3046D0E9+1`, `static_ui:3046D0E9+2` |
| ショップ | 4 | `Shop` (4x) | `Toko` (4x) | `vstring:1504654`, `static_ui:2C7B38D6`, `static_ui:BB106506`, `static_ui:F303C10A` |
| モルフォーレ | 4 | `Phantomfly` (4x) | `Phantomfly` (4x) | `vstring:1501005`, `static_ui:3C3DF78D`, `static_ui:77C89F3E`, `static_ui:7022DAFB` |
| 保存 | 4 | `Save` (4x) | `Simpan` (4x) | `vstring:1558045`, `static_ui:1A32C172`, `static_ui:BA0C5680`, `static_ui:BE5FBBE3` |
| 報酬の受け取りに必要な消費 | 4 | `Required consumption to claim rewards` (4x) | `Konsumsi yang diperlukan untuk klaim hadiah` (4x) | `vstring:1561195`, `static_ui:6565793C`, `static_ui:D18AC191`, `static_ui:E1C74B43` |
| 完了 | 4 | `Complete` (4x) | `Selesai` (4x) | `vstring:1558302`, `static_ui:68B6C810`, `static_ui:769D88E4`, `static_ui:FAD5222C` |
| 推奨 | 4 | `Rec.` (4x) | `Saran` (4x) | `vstring:1519161`, `static_ui:3F981012`, `static_ui:3F981012+1`, `static_ui:3F981012+2` |
| 攻撃 | 4 | `Attack` (4x) | `ATK` (2x), `Serangan` (1x), `Serang` (1x) | `vstring:1496799`, `static_ui:252DB55F`, `static_ui:33781E80`, `static_ui:504DDFD2` |
| 普通 | 4 | `Normal` (4x) | `Biasa` (1x), `Normal` (3x) | `vstring:1506909`, `static_ui:1438221E`, `static_ui:35242CFF`, `static_ui:8E1AE2AD` |
| 消費 | 4 | `Consume` (3x), `Cost` (1x) | `Konsumsi` (4x) | `vstring:1558486`, `static_ui:4AB855FB`, `static_ui:BE81245C`, `static_ui:F970D027` |
| 装備 | 4 | `Equipment` (1x), `Equip` (3x) | `Equipment` (1x), `Equip` (3x) | `vstring:1504449`, `static_ui:15DC305A`, `static_ui:642817A2`, `static_ui:6F912673` |
| 通常攻撃 | 4 | `Normal Attack` (4x) | `Serangan Normal` (4x) | `vstring:1496978`, `static_ui:0FDF0266`, `static_ui:E5FE3E9A`, `static_ui:26B86990` |
| アーチャー | 3 | `Archer` (3x) | `Archer` (1x), `Pemanah` (2x) | `vstring:1558211`, `static_ui:9C5D9E78`, `static_ui:9F6EABF8` |
| おすすめ | 3 | `Rec.` (3x) | `Saran` (3x) | `vstring:1519163`, `static_ui:C7F5B956`, `static_ui:69D2660B` |
| お別れ | 3 | `Farewell` (3x) | `Perpisahan` (3x) | `vstring:1504521`, `static_ui:D631D8A5`, `static_ui:FF954F0A` |
| キボ | 3 | `Kibo` (3x) | `Kibo` (3x) | `vstring:1504605`, `static_ui:A129BAD1`, `static_ui:A1650D81` |
| キボファイト | 3 | `Kibo Fight` (3x) | `Kibo Fight` (3x) | `vstring:1510001`, `static_ui:5C5219C0`, `static_ui:E4095126` |
| キャバード大集合 | 3 | `Cabbird Gathering` (3x) | `Kumpulan Cabbird` (3x) | `static_ui:6BF9679A`, `static_ui:5ADDA77C`, `static_ui:FF1ACA58` |
| キャラクター | 3 | `Character` (3x) | `Karakter` (3x) | `vstring:1504642`, `static_ui:464F3D4E`, `static_ui:57F61957` |
| クイック選択 | 3 | `Quick Select` (3x) | `Pilihan Cepat` (3x) | `vstring:1558252`, `static_ui:0537A64D`, `static_ui:1B054B19` |
| クリア | 3 | `Clear` (3x) | `Clear` (3x) | `vstring:1556821`, `static_ui:288F0C40`, `static_ui:4CA7731F` |
| このキボはまだ獲得していません。 | 3 | `You have not obtained this Kibo yet.` (3x) | `Kibo ini belum diperoleh.` (3x) | `vstring:1560117`, `static_ui:E1AA8F5D`, `static_ui:4F39A235` |
| コンテンツ解放 | 3 | `Content Unlocked` (3x) | `Konten Terbuka` (3x) | `vstring:1560822`, `static_ui:9388E637`, `static_ui:0339B7FA` |
| サプライズ | 3 | `Surprise` (3x) | `Kejutan` (3x) | `vstring:1505032`, `static_ui:BA280CDA`, `static_ui:BA8E1A9A` |
| スキップ | 3 | `Skip` (3x) | `Lewati` (3x) | `vstring:1559944`, `static_ui:92636E8C`, `static_ui:95390B1C` |
| スタミナ | 3 | `Stamina` (3x) | `Stamina` (3x) | `vstring:1561405`, `static_ui:087FFA94`, `static_ui:FD5F3954` |
| スタンド | 3 | `Stand` (3x) | `Stand Pajangan` (1x), `Stan` (2x) | `vstring:1558080`, `static_ui:01820770`, `static_ui:8266A6AE` |
| ストッキングの透明度 | 3 | `Stocking Transparency` (3x) | `Transparansi Stoking` (3x) | `vstring:1558145`, `static_ui:26F0741B`, `static_ui:BAB7B56A` |
| すべて | 3 | `All` (3x) | `Semua` (3x) | `vstring:1504586`, `static_ui:0F54D2FF`, `static_ui:A8B0C204` |
| パック内容 | 3 | `Pack Contents` (3x) | `Isi Paket` (3x) | `vstring:1560250`, `static_ui:54B464DE`, `static_ui:AECEE7DE` |
| ピックアップに指定するアニマを1つ選ぶ | 3 | `Select 1 Soul Essence for rate-up` (3x) | `Pilih 1 Soul Essence untuk rate-up` (3x) | `vstring:1663644`, `static_ui:5F8A70DB`, `static_ui:4BE02EA1` |
| ファイトリーグ | 3 | `Fight League` (3x) | `Fight League` (3x) | `vstring:1509874`, `static_ui:1ADF4E99`, `static_ui:1F4A41E7` |
| フィルター | 3 | `Filter` (3x) | `Filter` (3x) | `vstring:1521746`, `static_ui:807D41C3`, `static_ui:C2FE6253` |
| プリセット | 3 | `Preset` (3x) | `Preset` (3x) | `vstring:1558178`, `static_ui:05B8CE8B+1`, `static_ui:9CDFCE42` |
| プレイヤーが操作中…… | 3 | `Player operating...` (3x) | `Pemain sedang mengoperasikan...` (3x) | `static_ui:E5D48CA7`, `static_ui:E5D48CA7+1`, `static_ui:E5D48CA7+2` |
| プレゼント | 3 | `Gift` (3x) | `Hadiah` (3x) | `vstring:1504602`, `static_ui:117F5CEF`, `static_ui:FD735E8A` |

## Raw Data String Examples (Ctrl+F in `patches/`)

| Term | Store / ID | Original JP | Patched EN | Patched ID |
| :--- | :--- | :--- | :--- | :--- |
| アズールプロミリア → **Azur Promilia** | `vstring:1496230` | Oh、アズールプロミリアラブ | Oh, Azur Promilia Love | Oh, Azur Promilia Cinta Kuberikan |
| プロミリア → **Promilia** | `vstring:1496230` | Oh、アズールプロミリアラブ | Oh, Azur Promilia Love | Oh, Azur Promilia Cinta Kuberikan |
| 星臨者 → **Starborn** | `vstring:932999` | 星臨者 | Starborn | Starborn |
| キボ → **Kibo** | `vstring:1504605` | キボ | Kibo | Kibo |
| キボファイト → **Kibo Fight** | `vstring:1510001` | キボファイト | Kibo Fight | Kibo Fight |
| アニマ → **Soul Essence** | `vstring:1504448` | アニマ | Soul Essence | Soul Essence |
| スターリンク → **Starlink** | `vstring:1504630` | スターリンク | Starlink | Starlink |
| 星識 → **Star Sense** | `static_ui:268CCE80` | 星識 | Star Sense | Star Sense |
| 星脈 → **Starvein** | `vstring:1562475` | 星脈 | Starvein | Starvein |
| 源脈 → **Source Vein** | `vstring:1561120` | 源脈 | Source Vein | Vena Sumber |
| 弦位 → **Constellation** | `vstring:1521920` | 寒悠悠の弦位「宝物発見！」を解放で獲得 | Obtained by unlocking Han Youyou's Constellation "Treasure Found!" | Didapat dengan membuka Konstelasi Han Youyou "Menemukan Harta Karun!" |
| 因子 → **Factor** | `vstring:1560670` | 因子 | Factor | Faktor |
| 星祝 → **Starbless** | `vstring:1503143` | 星祝 | Starbless | Starbless |
| 原初の潮 → **Primordial Tide** | `vstring:1502156` | 原初の潮 | Primordial Tide | Primordial Tide |
| 聖樹の楔 → **Sacred Tree Wedge** | `vstring:1503924` | 聖樹の楔 | Sacred Tree Wedge | Pasak Pohon Suci |
| 共鳴 → **Resonance** | `vstring:1495193` | 共鳴 | Resonance | Resonansi |
| 調律 → **Attunement** | `vstring:1502931` | 調律 | Attunement | Attunement |
| 危機討伐 → **Crisis Subjugation** | `vstring:1505041` | 危機討伐 | Crisis Subjugation | Penaklukan Krisis |
| アイテム → **Item** | `vstring:1504450` | アイテム | Item | Item |
| 秘虹晶 → **Astral Gem** | `vstring:1504669` | 秘虹晶 | Astral Gem | Astral Gem |
| 星虹 → **Astral Rainbow** | `vstring:1504712` | 星虹 | Astral Rainbow | Pelangi Bintang |
| 恩恵石 → **Boonstone** | `vstring:1562813` | 恩恵石 | Boonstone | Boonstone |
| 流光の欠片 → **Starlight Shard** | `vstring:1504825` | 流光の欠片 | Starlight Shard | Serpihan Cahaya Alir |
| 無垢な痕跡 → **Pure Memory Trace** | `vstring:1502824` | 無垢な痕跡 | Pure Memory Trace | Jejak Kenangan Murni |
| 析光の痕跡 → **Refracted Memory Trace** | `vstring:1502832` | 析光の痕跡 | Refracted Memory Trace | Jejak Kenangan Terbias |
| 煌めく痕跡 → **Gleaming Trace** | `vstring:1502829` | 煌めく痕跡 | Gleaming Trace | Jejak Berkilau |
| 星脈結晶 → **Starflow Crystal** | `vstring:1502149` | 以下のアイテムの中からランダムで1つ獲得できる：ユニ×1000、星祝ボックス・初級×1、普通の星脈結晶×1 | Grants 1 random item from the following: Uni ×1000, Starbless Box - B... | Dapatkan 1 item secara acak dari item berikut: Uni x1000, Kotak Starb... |
| ステラカード → **Starlink Card** | `vstring:1502903` | ステラカード | Starlink Card | Kartu Starlink |
| 伝書契約 → **Courier Pact** | `vstring:1519191` | 伝書契約 | Courier Pact | Kontrak Surat |
| ユニ → **Uni** | `vstring:1504671` | ユニ | Uni | Uni |
| レシピ → **Recipe** | `vstring:1512965` | レシピ | Recipe | Resep |
| 宝箱 → **Treasure Chest / Chest** | `vstring:1510822` | 宝箱 | Treasure Chest | Peti Harta Karun |
| スタミナ薬 → **Stamina Potion** | `static_ui:18FE9BB6` | 主人公のアクセサリーx1 ↵ スタミナ薬x3 | Protagonist Accessory x1 ↵ Stamina Potion x3 | Aksesori Protagonis x1 ↵ Ramuan Stamina x3 |
| スキル → **Skill / Art** | `vstring:1504835` | スキル | Skill | Skill |
| 星極スキル → **Stardecree Art** | `vstring:1519380` | 星極スキル | Stardecree Art | Stardecree Art |
| 星響スキル → **Starcall Art** | `vstring:1510305` | 星響スキル | Starcall Art | Starcall Art |
| 星閃スキル → **Starlink Art** | `vstring:1526781` | 星閃スキル | Starlink Art | Starlink Art |
| 星極チャージ → **Stardecree Charge** | `vstring:1526997` | 星極チャージ | Stardecree Charge | Stardecree Charge |
| キボ特殊スキル → **Kibo Art** | `vstring:1495194` | キボ特殊スキルを発動した後、チーム全体の星極チャージが<color=#EF903D>5</color>増加する。 | After using a Kibo Art, increases Stardecree Charge for the entire pa... | Setelah melancarkan Kibo Art, memulihkan Stardecree Charge seluruh ti... |
| 刻印 → **Sigil** | `vstring:1497107` | 刻印 | Sigil | Sigil |
| 通常攻撃 → **Normal Attack** | `vstring:1496978` | 通常攻撃 | Normal Attack | Serangan Normal |
| チャージ攻撃 → **Heavy Attack** | `vstring:1496980` | チャージ攻撃 | Heavy Attack | Serangan Berat |
| EXダメージ → **Overlimit DMG** | `vstring:1526903` | EXダメージ | Overlimit DMG | DMG Overlimit |
| EX強度 → **Overlimit Power** | `vstring:1495607` | EX強度 | Overlimit Power | Kekuatan Overlimit |
| ブレイク効率 → **Stance Break Efficiency** | `vstring:1495610` | ブレイク効率 | Stance Break Efficiency | Efisiensi Stance Break |
| ファイアボール → **Fireball** | `vstring:1523144` | ファイアボール | Fireball | Bola Api |
| 火球 → **Fireball** | `vstring:1024432` | 爆裂火球 | Bursting Fireball | Bola Api Ledak |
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
| 火属性 → **Fire** | `vstring:1505084` | 火属性 | Fire | Elemen Api |
| 水属性 → **Water** | `vstring:1505091` | 水属性 | Water | Elemen Air |
| 風属性 → **Wind** | `vstring:1505085` | 風属性 | Wind | Elemen Angin |
| 地属性 → **Earth** | `vstring:1505087` | 地属性 | Earth | Elemen Tanah |
| 雷属性 → **Lightning** | `vstring:1505092` | 雷属性 | Lightning | Elemen Petir |
| 氷属性 → **Ice** | `vstring:1505089` | 氷属性 | Ice | Elemen Es |
| 木属性 → **Wood** | `vstring:1505088` | 木属性 | Wood | Elemen Kayu |
| 光属性 → **Light** | `vstring:1505093` | 光属性 | Light | Elemen Cahaya |
| 闇属性 → **Dark** | `vstring:1505094` | 闇属性 | Dark | Elemen Kegelapan |
| 無属性 → **Non-Elemental** | `vstring:1505096` | 無属性 | Non-Elemental | Non-Elemen |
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
| 月光麻 → **Moonflax** | `vstring:1502405` | 月光麻 | Moonflax | Rami Bulan |
| クモノワタ → **Cloudcotton** | `vstring:1502410` | クモノワタ | Cloudcotton | Kapas Awan |
| 金麦 → **Goldwheat** | `vstring:1512699` | 金麦 | Goldwheat | Gandum Emas |
| まんぷくコーン → **Bountiful Corn** | `vstring:1512700` | まんぷくコーン | Bountiful Corn | Jagung Melimpah |
| 紅あまダイコン → **Crispheart Redroot** | `vstring:1512701` | 紅あまダイコン | Crispheart Redroot | Lobak Merah Manis |
| シンゲツイモ → **Crescent Yam** | `vstring:1512702` | シンゲツイモ | Crescent Yam | Ubi Bulan Sabit |
| レッチルフ → **Wolf Pepper** | `vstring:1512703` | レッチルフ | Wolf Pepper | Cabai Serigala |
| 潤いトマト → **Red Tomato** | `vstring:1512704` | 潤いトマト | Red Tomato | Tomat Merah |
| あまキャベツ → **Sugarheart Cabbage** | `vstring:1512705` | あまキャベツ | Sugarheart Cabbage | Kubis Manis |
| ペペ → **Paipai** | `vstring:1512706` | ペペ | Paipai | Paipai |
| スイミツカ → **Waterspirit Melon** | `vstring:1512707` | スイミツカ | Waterspirit Melon | Melon Roh Air |
| キンサカボチャ → **Goldsand Pumpkin** | `vstring:1512708` | キンサカボチャ | Goldsand Pumpkin | Labu Pasir Emas |
| 片塵石 → **Dust Stone** | `vstring:1502310` | 片塵石 | Dust Stone | Batu Debu |
| 堅岩石 → **Hard Rock** | `vstring:1502315` | 堅岩石 | Hard Rock | Batu Kokoh |
| 風銅鉱 → **Windcopper Ore** | `vstring:1502382` | 風銅鉱 | Windcopper Ore | Bijih Tembaga Angin |
| 閃錫鉱 → **Glinttin Ore** | `vstring:1502385` | 閃錫鉱 | Glinttin Ore | Bijih Timah Kilau |
| 鏡鉄鉱 → **Mirroriron Ore** | `vstring:1502387` | 鏡鉄鉱 | Mirroriron Ore | Bijih Besi Cermin |
| 空鉄鉱 → **Voidiron Ore** | `vstring:1502393` | 空鉄鉱 | Voidiron Ore | Bijih Besi Hampa |
| 閃硝鉱 → **Flashnitre Ore** | `vstring:1502396` | 閃硝鉱 | Flashnitre Ore | Bijih Sendawa Kilat |
| 星輝鉱 → **Starglow Ore** | `vstring:1510465` | 星輝鉱 | Starglow Ore | Bijih Kilau Bintang |
| 紡ぎ車 → **Spinning Wheel** | `vstring:1512298` | 紡ぎ車 | Spinning Wheel | Roda Pemintal |
| 採鉱場 → **Mine** | `vstring:1506851` | 採鉱場 | Mine | Tambang |
| 畑小屋 → **Farming Hut** | `vstring:1510424` | 畑小屋 | Farming Hut | Pondok Ladang |
| 共鳴の石台 → **Resonance Stone Platform** | `vstring:1510326` | 共鳴の石台 | Resonance Stone Platform | Altar Batu Resonansi |
| 牧場 → **Ranch** | `vstring:1558034` | 牧場 | Ranch | Peternakan |
| スーニヤ → **Sunya** | `vstring:1496797` | BWスーニヤの侵蝕 | BW Sunya's Erosion | Erosi Sunya BW |
| アニス → **Anais** | `vstring:1498238` | アニス | Anais | Anais |
| シャル → **Shalle** | `vstring:1498229` | シャル | Shalle | Shalle |
| ファランタ → **Faridah** | `vstring:1498232` | ファランタ | Faridah | Faridah |
| ポンポン → **Pengpeng** | `vstring:1498187` | ポンポン | Pengpeng | Pengpeng |
| ミィティ → **Mitty** | `vstring:1498220` | ミィティ | Mitty | Mitty |
| モーレン → **Morwyn** | `vstring:1498226` | モーレン | Morwyn | Morwyn |
| カタル → **Katalua** | `vstring:1498223` | カタル | Katalua | Katalua |
| ルビーナ → **Ruby** | `vstring:1498199` | ルビーナ | Ruby | Ruby |
| ペイペイ → **PeiPei** | `vstring:1498190` | ペイペイ | PeiPei | PeiPei |
| 源千代 → **Minamoto Chiyo** | `vstring:1498202` | 源千代 | Minamoto Chiyo | Minamoto Chiyo |
| 蘭香子 → **Lan Xiangzi** | `vstring:1498247` | 蘭香子 | Lan Xiangzi | Lan Xiangzi |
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
| リリカ → **Lirika** | `vstring:1528019` | リリカ | Lirika | Lirika |
| アイオリアン → **Aeolian** | `vstring:1543409` | アイオリアン | Aeolian | Aeolian |
| 進化教団 → **Evolution Cult** | `vstring:1505288` | 進化教団女祭司 | Evolution Cult Priestess | Pendeta Wanita Evolution Cult |
| 赤蠍 → **Red Scorpion Gang** | `vstring:1505269` | 赤蠍針の射手 | Red Scorpion Archer | Pemanah Jarum Kalajengking Merah |
| 冒険者ギルド → **Adventurers' Guild** | `vstring:1509358` | 冒険者ギルド | Adventurers' Guild | Guild Petualang |
| フリス → **Fleece** | `vstring:1496630` | フリス | Fleece | Fleece |
| 都市国家フリス → **Fleece City** | `vstring:1496629` | 都市国家フリス | Fleece City | Negara Kota Fleece |
| シャルル → **Charlulu** | `vstring:1529573` | シャルル | Charlulu | Charlulu |
| 芽吹の谷 → **Sprout Valley** | `vstring:1496627` | 芽吹の谷 | Sprout Valley | Lembah Tunas |
| エヴァーガーデン → **Garden of Evergreen** | `vstring:1562230` | エヴァーガーデン | Garden of Evergreen | Garden of Evergreen |
| 風隠れ岩 → **Windbreak Weir** | `vstring:1510244` | 風隠れ岩 | Windbreak Weir | Karang Pelindung Angin |
| メルトレイク → **Melt Lake** | `vstring:1512454` | メルトレイク | Melt Lake | Danau Melt |
| 飛空船 → **Airship** | `vstring:1562293` | 飛空船 | Airship | Kapal Udara |
| 辰王朝 → **Chen Dynasty** | `vstring:986691` | 辰王朝 | Chen Dynasty | Dinasti Chen |
| レーブ → **Lebe** | `vstring:1510252` | レーブ | Lebe | Lebe |
| 鏡花州 → **Jinghua Cape** | `vstring:1510245` | 鏡花州 | Jinghua Cape | Jinghua Cape |
| ロースランサ → **Lors Lains** | `vstring:1510241` | ロースランサ | Lors Lains | Lors Lains |
| 吉逸楼 → **Jiyi Pavilion** | `vstring:1498189` | ちょっとばかりカンフーの心得があるカンフーマニアのパミー。 ↵ 鏡花州の吉逸楼の常連。ペイペイの親友で、いつもみんなの世話になっている。過去に... | A kung-fu-obsessed Pammy who knows a thing or two about martial arts.... | Pammy, penggemar kungfu yang memiliki sedikit keahlian kungfu. ↵ Pelang... |
| アヴァリアン → **Averian** | `vstring:1510243` | アヴァリアン | Averian | Averian |
| ロージア帝国 → **Rosier Empire** | `vstring:1510236` | ロージア帝国 | Rosier Empire | Kekaisaran Rosier |
| ロジニア連邦 → **Rogenia Union** | `vstring:1510237` | ロジニア連邦 | Rogenia Union | Federasi Rogenia |
| カルノン療養院 → **Carnon Sanatorium** | `vstring:1518787` | カルノン療養院 | Carnon Sanatorium | Sanatorium Carnon |
| 迷跡の森 → **Forest of Lost Traces** | `vstring:1512455` | 迷跡の森 | Forest of Lost Traces | Hutan Jejak Hilang |
| 獣人 → **Furrian** | `vstring:1510240` | 獣人 | Furrian | Furrian |
| 翼人 → **Wingfolk** | `vstring:1498417` | ミィティは口では決して認めることはないが、本心ではだれかの力になりたいという気持ちが強く、感謝されると思わず翼をパタパタさせてしまう。 ↵ 翼... | Mitty would never admit it out loud, but deep down she genuinely want... | Mitty tidak akan pernah mau mengakuinya dengan mulutnya, tetapi di lu... |
| 竜人 → **Dragonkin** | `vstring:1527258` | 竜人 | Dragonkin | Dragonkin |
| パミー → **Pammy** | `vstring:1527261` | パミー | Pammy | Pammy |
| 異生類 → **Unique Class** | `vstring:1521613` | 異生類 | Unique Class | Kelas Unik |
| 幻生類 → **Fantasy Class** | `vstring:1521618` | 幻生類 | Fantasy Class | Kelas Fantasi |
| 獣形族 → **Beast Family** | `vstring:1521614` | 獣形族 | Beast Family | Keluarga Buas |
| 翼形族 → **Feather Family** | `vstring:1521615` | 翼形族 | Feather Family | Keluarga Sayap |
| 鱗形族 → **Scale Family** | `vstring:1521616` | 鱗形族 | Scale Family | Keluarga Sisik |
| 精鬼族 → **Spirit Family** | `vstring:1521620` | 精鬼族 | Spirit Family | Keluarga Roh |
| クロディーメ → **Sheepuff** | `vstring:1501067` | クロディーメ | Sheepuff | Sheepuff |
| モルフォーレ → **Phantomfly** | `vstring:1501005` | モルフォーレ | Phantomfly | Phantomfly |
| キャバード → **Cabbird** | `vstring:1500913` | キャバード | Cabbird | Cabbird |
| メテオール → **Staray** | `vstring:1500941` | メテオール | Staray | Staray |
| モフリーネ → **Downybrinny** | `vstring:1501048` | モフリーネ | Downybrinny | Downybrinny |
| ナイトフォール → **Vespervamp** | `vstring:1501058` | ナイトフォール | Vespervamp | Vespervamp |
| モフンガ → **Snowpup** | `vstring:1500909` | モフンガ | Snowpup | Snowpup |
| フライリー → **Airay** | `vstring:1500940` | フライリー | Airay | Airay |
| スカイホーク → **Gusthawk** | `vstring:1500938` | スカイホーク | Gusthawk | Gusthawk |
| リーフォ → **Leafox** | `vstring:1501035` | リーフォ | Leafox | Leafox |
| モーモ → **Flamoo** | `vstring:1501026` | モーモ | Flamoo | Flamoo |
| モーキュン → **Mokoon** | `vstring:1501066` | モーキュン | Mokoon | Mokoon |
| スキャーク → **Scareclaw** | `vstring:1501073` | スキャーク | Scareclaw | Scareclaw |
| ピアッド → **Notepole** | `vstring:1501063` | ピアッド | Notepole | Notepole |
| セレーシャ → **Krisha** | `vstring:1501079` | セレーシャ | Krisha | Krisha |
| メーフィ → **Shwoof** | `vstring:1501086` | メーフィ | Shwoof | Shwoof |
| 糖鳥 → **Tangtang** | `vstring:1501156` | 糖啾はこのカンフーマスターの一番弟子にして、さいきょーの相棒だ！ ↵  ↵ はじめて見たときは、サンザシアメが空から落ちてきたかと思ったんだけど…... | Sugarchirp is this kung fu master's number-one disciple and strongest... | Sugarchirp adalah murid pertama sang master kung fu sekaligus partner... |
| ビリバー → **Beaver** | `vstring:1501038` | ビリバー | Beaver | Beaver |
| ボマーク → **Puffershark** | `vstring:1501041` | ボマーク | Puffershark | Puffershark |
| 青華の幼狐 → **Jadefox** | `vstring:1501092` | 青華の幼狐 | Jadefox | Jadefox |
| ブルーダ → **Bluda** | `vstring:1501006` | ブルーダ | Bluda | Bluda |
| ドゥル → **Doolu** | `vstring:1500979` | ドゥル | Doolu | Doolu |
| ガヤック → **Gadu** | `vstring:1500981` | ガヤック | Gadu | Gadu |
| ルビッツ → **Rubygrub** | `vstring:1500984` | ルビッツ | Rubygrub | Rubygrub |
| 大狼ウル → **Great Wolf Uru** | `vstring:1501055` | 大狼ウル | Great Wolf Uru | Serigala Agung Uru |
| ウル → **Uru** | `vstring:1500945` | ウル | Uru | Uru |
| ツリィフ → **Treef** | `vstring:1500927` | ツリィフ | Treef | Treef |
| メロウミー → **Mellowmy** | `vstring:1500957` | メロウミー | Mellowmy | Mellowmy |
| ロイレー → **Royray** | `vstring:1505239` | ロイレー | Royray | Royray |
| シークリッド → **Seacliff** | `vstring:1521052` | シークリッド | Seacliff | Seacliff |
| カラベッコ → **Karabecco** | `vstring:1505355` | カラベッコ | Karabecco | Karabecco |
| カラバード → **Karabird** | `vstring:1505357` | カラバード | Karabird | Karabird |
| フレイムラーガ → **Flameraga** | `vstring:1505412` | フレイムラーガ | Flameraga | Flameraga |
| キングラーガ → **Kingraga** | `vstring:1501025` | キングラーガ | Kingraga | Kingraga |
| ウーチ → **Woochi** | `vstring:1505364` | ウーチ | Woochi | Woochi |
| ダルク → **Darc** | `vstring:1505107` | ダルク | Darc | Darc |
| シローポコ → **Shiropopo** | `vstring:1510081` | 民間伝承のひとつ。シローポコが『聖光の化身』として物語に登場する。 | A piece of folklore. Shiropopo appears in the story as the "Incarnati... | Salah satu cerita rakyat. Shiropopo muncul dalam cerita sebagai "Inka... |
| キャンセル → **Cancel** | `vstring:1558043` | キャンセル | Cancel | Batal |
| 詳細 → **Details** | `vstring:1504518` | 詳細 | Details | Detail |
| ショップ → **Shop** | `vstring:1504654` | ショップ | Shop | Toko |
| クイック編成 → **Quick Formation** | `vstring:1554624` | クイック編成 | Quick Formation | Tim Cepat |
| 星灯り交換所 → **Starlight Exchange** | `vstring:1503898` | 星灯り交換所 | Starlight Exchange | Toko Cahaya Bintang |
| プロミリア漫遊記 → **Promilia Travelogue** | `vstring:1519524` | プロミリア漫遊記 | Promilia Travelogue | Kronik Promilia |
