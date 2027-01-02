import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseUnityCNBundle } from './unitycn-lib.mjs';
import { readStaticTextPairs } from './static-text-patcher.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const RUZA_DIR = path.resolve(__dirname, '..');
const WORKSPACE_DIR = path.resolve(RUZA_DIR, '..');
const PATCHES_DIR = path.join(RUZA_DIR, 'patches');
const RES_DIR = path.join(RUZA_DIR, 'resources');
const INDEX_PATH = path.join(PATCHES_DIR, 'glossary-index.json');
const GLOSSARY_MD_PATH = path.join(RUZA_DIR, 'GLOSSARY.md');

function loadJson(p) {
  return JSON.parse(fs.readFileSync(p, 'utf8'));
}

function escapeMd(s) {
  return String(s).replace(/\|/g, '\\|').replace(/\r?\n/g, ' ↵ ');
}

function xorMMap(buf, absOff, key4096) {
  const out = Buffer.from(buf);
  for (let i = 0; i < out.length; i++) {
    const pos = absOff + i;
    out[i] ^= key4096[((pos & 0xfff) + key4096[(pos >> 12) & 0xff]) & 0xfff];
  }
  return out;
}

function readVStringPool(filePath, key4096) {
  const buf = fs.readFileSync(filePath);
  const h1 = xorMMap(buf.subarray(4120, 4144), 4120, key4096);
  const hashBytes = h1.readUInt32LE(0);
  const strOff = 4120 + hashBytes;
  const sec = xorMMap(buf.subarray(strOff), strOff, key4096);
  return (id) => {
    const r = sec.readUInt32LE(20 + id * 4) - strOff;
    return sec.subarray(r + 4, r + 4 + sec.readInt32LE(r)).toString('utf8');
  };
}

function loadStaticJpFromBundle(bundlePath) {
  const buf = fs.readFileSync(bundlePath);
  const sig = Buffer.from('UnityFS\0');
  const map = new Map();
  let pos = 0;
  while ((pos = buf.indexOf(sig, pos)) !== -1) {
    try {
      const b = parseUnityCNBundle(buf.subarray(pos));
      const sf = b.readAll();
      if (sf.includes(Buffer.from('ast_staticTextKeyConfig'))) {
        const { pairs } = readStaticTextPairs(sf);
        for (const p of pairs) map.set(p.key, p.val);
        break;
      }
      pos += Math.max(8, b.fsize);
    } catch {
      pos += 8;
    }
  }
  return map;
}

const TERM_DEFS = [
  ['Core System & Progression', 'アズールプロミリア', 'Azur Promilia', 'Azur Promilia', ['Azur Promilia'], ['Azur Promilia']],
  ['Core System & Progression', 'プロミリア', 'Promilia', 'Promilia', ['Promilia'], ['Promilia']],
  ['Core System & Progression', '星臨者', 'Starborn', 'Starborn', ['Starborn'], ['Starborn']],
  ['Core System & Progression', 'キボ', 'Kibo', 'Kibo', ['Kibo'], ['Kibo']],
  ['Core System & Progression', 'キボファイト', 'Kibo Fight', 'Kibo Fight', ['Kibo Fight'], ['Kibo Fight']],
  ['Core System & Progression', 'アニマ', 'Soul Essence', 'Soul Essence', ['Soul Essence'], ['Soul Essence']],
  ['Core System & Progression', 'スターリンク', 'Starlink', 'Starlink', ['Starlink'], ['Starlink']],
  ['Core System & Progression', '星識', 'Star Sense', 'Star Sense', ['Star Sense'], ['Star Sense']],
  ['Core System & Progression', '星脈', 'Starvein', 'Starvein', ['Starvein'], ['Starvein'], /星脈(?!結晶)/],
  ['Core System & Progression', '源脈', 'Source Vein', 'Vena Sumber', ['Source Vein'], ['Vena Sumber']],
  ['Core System & Progression', '弦位', 'Constellation', 'Konstelasi', ['Constellation'], ['Konstelasi']],
  ['Core System & Progression', '因子', 'Factor', 'Faktor', ['Factor'], ['Faktor', 'Factor']],
  ['Core System & Progression', '星祝', 'Starbless', 'Starbless', ['Starbless'], ['Starbless']],
  ['Core System & Progression', '原初の潮', 'Primordial Tide', 'Primordial Tide', ['Primordial Tide'], ['Primordial Tide']],
  ['Core System & Progression', '聖樹の楔', 'Sacred Tree Wedge', 'Pasak Pohon Suci', ['Sacred Tree Wedge'], ['Pasak Pohon Suci']],
  ['Core System & Progression', '共鳴', 'Resonance', 'Resonansi', ['Resonance'], ['Resonansi', 'Resonance']],
  ['Core System & Progression', '調律', 'Attunement', 'Penyelarasan / Attunement', ['Attunement', 'Attune'], ['Penyelarasan', 'Attunement', 'Penyetelan']],
  ['Core System & Progression', '危機討伐', 'Crisis Subjugation', 'Penaklukan Krisis', ['Crisis Subjugation'], ['Penaklukan Krisis']],

  ['Items, Currencies & Loot', 'アイテム', 'Item', 'Item', ['Item', 'Items'], ['Item']],
  ['Items, Currencies & Loot', '秘虹晶', 'Astral Gem', 'Astral Gem', ['Astral Gem'], ['Astral Gem']],
  ['Items, Currencies & Loot', '星虹', 'Astral Rainbow', 'Astral Rainbow', ['Astral Rainbow'], ['Astral Rainbow', 'Pelangi Bintang']],
  ['Items, Currencies & Loot', '恩恵石', 'Boonstone', 'Boonstone', ['Boonstone'], ['Boonstone']],
  ['Items, Currencies & Loot', '流光の欠片', 'Starlight Shard', 'Serpihan Cahaya Alir', ['Starlight Shard'], ['Serpihan Cahaya Alir']],
  ['Items, Currencies & Loot', '無垢な痕跡', 'Pure Memory Trace', 'Jejak Kenangan Murni', ['Pure Memory Trace'], ['Jejak Kenangan Murni']],
  ['Items, Currencies & Loot', '析光の痕跡', 'Refracted Memory Trace', 'Jejak Kenangan Terbias', ['Refracted Memory Trace'], ['Jejak Kenangan Terbias']],
  ['Items, Currencies & Loot', '煌めく痕跡', 'Gleaming Trace', 'Jejak Berkilau', ['Gleaming Trace'], ['Jejak Berkilau', 'Gleaming Trace']],
  ['Items, Currencies & Loot', '星脈結晶', 'Starflow Crystal', 'Kristal Starflow', ['Starflow Crystal'], ['Kristal Starflow']],
  ['Items, Currencies & Loot', 'ステラカード', 'Starlink Card', 'Kartu Starlink', ['Starlink Card'], ['Kartu Starlink']],
  ['Items, Currencies & Loot', '伝書契約', 'Courier Pact', 'Kontrak Surat', ['Courier Pact'], ['Kontrak Surat']],
  ['Items, Currencies & Loot', 'ユニ', 'Uni', 'Uni', ['Uni'], ['Uni'], /(?<![ァ-ヴ])ユニ(?![コークオンフォーム])/],
  ['Items, Currencies & Loot', 'レシピ', 'Recipe', 'Resep', ['Recipe'], ['Resep']],
  ['Items, Currencies & Loot', '宝箱', 'Treasure Chest / Chest', 'Peti Harta / Peti', ['Treasure Chest', 'Chest'], ['Peti Harta', 'Peti']],
  ['Items, Currencies & Loot', 'スタミナ薬', 'Stamina Potion', 'Ramuan Stamina', ['Stamina Potion'], ['Ramuan Stamina']],

  ['Skills, Combat & Timing', 'スキル', 'Skill / Art', 'Skill / Art', ['Skill', 'Skills', 'Art'], ['Skill', 'Art']],
  ['Skills, Combat & Timing', '星極スキル', 'Stardecree Art', 'Stardecree Art', ['Stardecree Art'], ['Stardecree Art']],
  ['Skills, Combat & Timing', '星響スキル', 'Starcall Art', 'Starcall Art', ['Starcall Art'], ['Starcall Art']],
  ['Skills, Combat & Timing', '星閃スキル', 'Starlink Art', 'Starlink Art', ['Starlink Art'], ['Starlink Art']],
  ['Skills, Combat & Timing', '星極チャージ', 'Stardecree Charge', 'Stardecree Charge', ['Stardecree Charge'], ['Stardecree Charge']],
  ['Skills, Combat & Timing', 'キボ特殊スキル', 'Kibo Art', 'Kibo Art', ['Kibo Art'], ['Kibo Art']],
  ['Skills, Combat & Timing', '刻印', 'Sigil', 'Sigil', ['Sigil'], ['Sigil']],
  ['Skills, Combat & Timing', '通常攻撃', 'Normal Attack', 'Serangan Normal', ['Normal Attack'], ['Serangan Normal']],
  ['Skills, Combat & Timing', 'チャージ攻撃', 'Heavy Attack', 'Serangan Berat', ['Heavy Attack'], ['Serangan Berat']],
  ['Skills, Combat & Timing', 'EXダメージ', 'Overlimit DMG', 'DMG Overlimit', ['Overlimit DMG'], ['DMG Overlimit']],
  ['Skills, Combat & Timing', 'EX強度', 'Overlimit Power', 'Kekuatan Overlimit', ['Overlimit Power'], ['Kekuatan Overlimit']],
  ['Skills, Combat & Timing', 'ブレイク効率', 'Stance Break Efficiency', 'Efisiensi Stance Break', ['Stance Break Efficiency'], ['Efisiensi Stance Break']],
  ['Skills, Combat & Timing', 'ファイアボール', 'Fireball', 'Bola Api / Fireball', ['Fireball'], ['Bola Api', 'Fireball']],
  ['Skills, Combat & Timing', '火球', 'Fireball', 'Bola Api', ['Fireball'], ['Bola Api', 'Fireball']],
  ['Skills, Combat & Timing', 'ブレイク', 'Break', 'Break', ['Break'], ['Break']],
  ['Skills, Combat & Timing', 'アーマーブレイク', 'Armor Break', 'Armor Break', ['Armor Break'], ['Armor Break']],
  ['Skills, Combat & Timing', 'ジャストガード', 'Perfect Guard', 'Perfect Guard', ['Perfect Guard'], ['Perfect Guard']],
  ['Skills, Combat & Timing', 'ジャストパリィ', 'Perfect Parry', 'Perfect Parry', ['Perfect Parry'], ['Perfect Parry']],
  ['Skills, Combat & Timing', 'ジャスト回避', 'Perfect Dodge', 'Perfect Dodge', ['Perfect Dodge'], ['Perfect Dodge']],

  ['Stats & Attributes', '攻撃力', 'ATK / Attack', 'ATK / Serangan', ['ATK', 'Attack'], ['ATK', 'Serangan', 'Serang']],
  ['Stats & Attributes', '防御力', 'DEF / Defense', 'DEF / Pertahanan', ['DEF', 'Defense'], ['DEF', 'Pertahanan']],
  ['Stats & Attributes', '会心率', 'Crit Rate', 'Crit Rate', ['Crit Rate'], ['Crit Rate']],
  ['Stats & Attributes', '会心ダメージ', 'Crit DMG', 'Crit DMG', ['Crit DMG'], ['Crit DMG']],
  ['Stats & Attributes', '属性ダメージ', 'Elemental DMG', 'DMG Elemen', ['Elemental DMG', 'DMG'], ['DMG Elemen', 'DMG']],

  ['Elements', '火属性', 'Fire', 'Api', ['Fire'], ['Api', 'Fire']],
  ['Elements', '水属性', 'Water', 'Air', ['Water'], ['Air', 'Water']],
  ['Elements', '風属性', 'Wind', 'Angin', ['Wind'], ['Angin', 'Wind']],
  ['Elements', '地属性', 'Earth', 'Tanah', ['Earth'], ['Tanah', 'Earth']],
  ['Elements', '雷属性', 'Lightning', 'Petir', ['Lightning'], ['Petir', 'Lightning']],
  ['Elements', '氷属性', 'Ice', 'Es', ['Ice'], ['Es', 'Ice']],
  ['Elements', '木属性', 'Wood', 'Kayu', ['Wood'], ['Kayu', 'Wood']],
  ['Elements', '光属性', 'Light', 'Cahaya', ['Light'], ['Cahaya', 'Light']],
  ['Elements', '闇属性', 'Dark', 'Kegelapan / Gelap', ['Dark'], ['Kegelapan', 'Gelap', 'Dark']],
  ['Elements', '無属性', 'Non-Elemental', 'Non-Elemen', ['Non-Elemental'], ['Non-Elemen', 'Tanpa Elemen', 'Non-Elemental']],

  ['Status Effects', '燃焼', 'Burn', 'Terbakar / Bakar', ['Burn'], ['Terbakar', 'Bakar']],
  ['Status Effects', '凍結', 'Frozen / Freeze', 'Beku', ['Frozen', 'Freeze'], ['Beku']],
  ['Status Effects', '感電', 'Electrocuted / Shock', 'Tersengat / Setrum', ['Electrocuted', 'Electrocute', 'Shock'], ['Tersengat', 'Setrum']],
  ['Status Effects', '腐食', 'Corrosion', 'Korosi', ['Corrosion', 'Corrode'], ['Korosi']],
  ['Status Effects', '裂傷', 'Laceration', 'Luka Robek / Robek', ['Laceration'], ['Luka Robek', 'Robek']],
  ['Status Effects', '湿潤', 'Wet', 'Basah', ['Wet'], ['Basah']],
  ['Status Effects', '麻痺', 'Paralyzed / Paralysis', 'Lumpuh', ['Paralyzed', 'Paralyze', 'Paralysis'], ['Lumpuh']],
  ['Status Effects', '束縛', 'Bind / Bound', 'Terikat / Ikat', ['Bind', 'Bound'], ['Terikat', 'Ikat']],

  ['Farm & Life Professions', '農園', 'Farm', 'Ladang', ['Farm'], ['Ladang']],
  ['Farm & Life Professions', '開墾', 'Clear Land / Land Clearing', 'Pembukaan Lahan', ['Clear Land', 'Land Clearing', 'Clear', 'Reclaim', 'Wasteland'], ['Pembukaan Lahan', 'Buka Lahan', 'Pembukaan', 'Menggarap']],
  ['Farm & Life Professions', 'クラフト', 'Crafting / Craft', 'Craft', ['Craft'], ['Craft']],
  ['Farm & Life Professions', '伐採', 'Logging / Chop', 'Penebangan / Tebang', ['Logging', 'Chop'], ['Menebang', 'Tebang', 'Penebangan', 'Kayu']],
  ['Farm & Life Professions', '水やり', 'Watering', 'Penyiraman / Siram', ['Watering', 'Water'], ['Penyiraman', 'Menyiram', 'Siram']],
  ['Farm & Life Professions', '採掘', 'Mining', 'Pertambangan / Tambang', ['Mining', 'Mine'], ['Menambang', 'Tambang', 'Pertambangan', 'Penambangan', 'Penambang', 'Ditambang']],
  ['Farm & Life Professions', '鍛造', 'Forging', 'Penempaan / Tempa', ['Forging', 'Forge', 'Cast', 'Casting', 'Smith'], ['Tempa', 'Menempa', 'Coran', 'Penempaan']],

  ['Homestead, Crops & Materials', '月光麻', 'Moonflax', 'Rami Bulan', ['Moonflax'], ['Rami Bulan']],
  ['Homestead, Crops & Materials', 'クモノワタ', 'Cloudcotton', 'Kapas Awan', ['Cloudcotton'], ['Kapas Awan']],
  ['Homestead, Crops & Materials', '金麦', 'Goldwheat', 'Gandum Emas', ['Goldwheat'], ['Gandum Emas']],
  ['Homestead, Crops & Materials', 'まんぷくコーン', 'Bountiful Corn', 'Jagung Melimpah', ['Bountiful Corn'], ['Jagung Melimpah']],
  ['Homestead, Crops & Materials', '紅あまダイコン', 'Crispheart Redroot', 'Lobak Merah Manis', ['Crispheart Redroot'], ['Lobak Merah Manis']],
  ['Homestead, Crops & Materials', 'シンゲツイモ', 'Crescent Yam', 'Ubi Bulan Sabit', ['Crescent Yam'], ['Ubi Bulan Sabit']],
  ['Homestead, Crops & Materials', 'レッチルフ', 'Wolf Pepper', 'Cabai Serigala', ['Wolf Pepper'], ['Cabai Serigala']],
  ['Homestead, Crops & Materials', '潤いトマト', 'Red Tomato', 'Tomat Merah', ['Red Tomato'], ['Tomat Merah']],
  ['Homestead, Crops & Materials', 'あまキャベツ', 'Sugarheart Cabbage', 'Kubis Manis', ['Sugarheart Cabbage'], ['Kubis Manis']],
  ['Homestead, Crops & Materials', 'ペペ', 'Paipai', 'Paipai', ['Paipai'], ['Paipai'], /(?<![ァ-ヴ])ペペ(?![ァ-ヴ])/],
  ['Homestead, Crops & Materials', 'スイミツカ', 'Waterspirit Melon', 'Melon Roh Air', ['Waterspirit Melon'], ['Melon Roh Air']],
  ['Homestead, Crops & Materials', 'キンサカボチャ', 'Goldsand Pumpkin', 'Labu Pasir Emas', ['Goldsand Pumpkin'], ['Labu Pasir Emas']],
  ['Homestead, Crops & Materials', '片塵石', 'Dust Stone', 'Batu Debu', ['Dust Stone'], ['Batu Debu']],
  ['Homestead, Crops & Materials', '堅岩石', 'Hard Rock', 'Batu Kokoh', ['Hard Rock'], ['Batu Kokoh']],
  ['Homestead, Crops & Materials', '風銅鉱', 'Windcopper Ore', 'Bijih Tembaga Angin', ['Windcopper Ore'], ['Bijih Tembaga Angin']],
  ['Homestead, Crops & Materials', '閃錫鉱', 'Glinttin Ore', 'Bijih Timah Kilau', ['Glinttin Ore'], ['Bijih Timah Kilau']],
  ['Homestead, Crops & Materials', '鏡鉄鉱', 'Mirroriron Ore', 'Bijih Besi Cermin', ['Mirroriron Ore'], ['Bijih Besi Cermin']],
  ['Homestead, Crops & Materials', '空鉄鉱', 'Voidiron Ore', 'Bijih Besi Hampa', ['Voidiron Ore'], ['Bijih Besi Hampa']],
  ['Homestead, Crops & Materials', '閃硝鉱', 'Flashnitre Ore', 'Bijih Sendawa Kilat', ['Flashnitre Ore'], ['Bijih Sendawa Kilat']],
  ['Homestead, Crops & Materials', '星輝鉱', 'Starglow Ore', 'Bijih Kilau Bintang', ['Starglow Ore'], ['Bijih Kilau Bintang']],
  ['Homestead, Crops & Materials', '紡ぎ車', 'Spinning Wheel', 'Roda Pemintal', ['Spinning Wheel'], ['Roda Pemintal']],
  ['Homestead, Crops & Materials', '採鉱場', 'Mine', 'Tambang', ['Mine', 'Mining Yard'], ['Tambang']],
  ['Homestead, Crops & Materials', '畑小屋', 'Farming Hut', 'Pondok Ladang', ['Farming Hut'], ['Pondok Ladang']],
  ['Homestead, Crops & Materials', '共鳴の石台', 'Resonance Stone Platform', 'Altar Batu Resonansi', ['Resonance Stone Platform'], ['Altar Batu Resonansi']],
  ['Homestead, Crops & Materials', '牧場', 'Ranch', 'Peternakan', ['Ranch'], ['Peternakan']],

  ['Characters & Factions', 'スーニヤ', 'Sunya', 'Sunya', ['Sunya'], ['Sunya']],
  ['Characters & Factions', 'アニス', 'Anais', 'Anais', ['Anais'], ['Anais']],
  ['Characters & Factions', 'シャル', 'Shalle', 'Shalle', ['Shalle'], ['Shalle'], /(?<![ァ-ヴ])シャル(?!ル)/],
  ['Characters & Factions', 'ファランタ', 'Faridah', 'Faridah', ['Faridah'], ['Faridah']],
  ['Characters & Factions', 'ポンポン', 'Pengpeng', 'Pengpeng', ['Pengpeng'], ['Pengpeng']],
  ['Characters & Factions', 'ミィティ', 'Mitty', 'Mitty', ['Mitty'], ['Mitty']],
  ['Characters & Factions', 'モーレン', 'Morwyn', 'Morwyn', ['Morwyn'], ['Morwyn']],
  ['Characters & Factions', 'カタル', 'Katalua', 'Katalua', ['Katalua'], ['Katalua']],
  ['Characters & Factions', 'ルビーナ', 'Ruby', 'Ruby', ['Ruby'], ['Ruby']],
  ['Characters & Factions', 'ペイペイ', 'PeiPei', 'PeiPei', ['PeiPei'], ['PeiPei']],
  ['Characters & Factions', '源千代', 'Minamoto Chiyo', 'Minamoto Chiyo', ['Minamoto Chiyo'], ['Minamoto Chiyo']],
  ['Characters & Factions', '蘭香子', 'Lan Xiangzi', 'Lan Xiangzi', ['Lan Xiangzi'], ['Lan Xiangzi']],
  ['Characters & Factions', 'キャスベル', 'Cathbelle', 'Cathbelle', ['Cathbelle'], ['Cathbelle']],
  ['Characters & Factions', 'メーツァ', 'Metsa', 'Metsa', ['Metsa'], ['Metsa']],
  ['Characters & Factions', 'テララ', 'Terara', 'Terara', ['Terara'], ['Terara']],
  ['Characters & Factions', 'ルルカ', 'Luruka', 'Luruka', ['Luruka'], ['Luruka']],
  ['Characters & Factions', 'アビィ', 'Abby', 'Abby', ['Abby'], ['Abby']],
  ['Characters & Factions', '寒悠悠', 'Han Youyou', 'Han Youyou', ['Han Youyou'], ['Han Youyou']],
  ['Characters & Factions', '塗山小玉', 'Tushan Xiaoyu', 'Tushan Xiaoyu', ['Tushan Xiaoyu'], ['Tushan Xiaoyu']],
  ['Characters & Factions', 'シンフォーリア', 'Symphoria', 'Symphoria', ['Symphoria'], ['Symphoria']],
  ['Characters & Factions', 'ロミミ', 'Romimi', 'Romimi', ['Romimi'], ['Romimi']],
  ['Characters & Factions', 'パリリ', 'Pariri', 'Pariri', ['Pariri'], ['Pariri']],
  ['Characters & Factions', 'シロロ', 'Shiroro', 'Shiroro', ['Shiroro'], ['Shiroro']],
  ['Characters & Factions', 'リリカ', 'Lirika', 'Lirika', ['Lirika'], ['Lirika']],
  ['Characters & Factions', 'アイオリアン', 'Aeolian', 'Aeolian', ['Aeolian'], ['Aeolian']],
  ['Characters & Factions', '進化教団', 'Evolution Cult', 'Evolution Cult', ['Evolution Cult'], ['Evolution Cult']],
  ['Characters & Factions', '赤蠍', 'Red Scorpion Gang', 'Kelompok Kalajengking Merah', ['Red Scorpion'], ['Kalajengking Merah']],
  ['Characters & Factions', '冒険者ギルド', "Adventurers' Guild", 'Guild Petualang', ["Adventurers' Guild"], ['Guild Petualang']],

  ['Regions, Camps & Races', 'フリス', 'Fleece', 'Fleece', ['Fleece'], ['Fleece']],
  ['Regions, Camps & Races', '都市国家フリス', 'Fleece City', 'Kota Fleece / Fleece City', ['Fleece City'], ['Kota Fleece', 'Fleece City', 'Fleece']],
  ['Regions, Camps & Races', 'シャルル', 'Charlulu', 'Charlulu', ['Charlulu'], ['Charlulu']],
  ['Regions, Camps & Races', '芽吹の谷', 'Sprout Valley', 'Lembah Tunas', ['Sprout Valley'], ['Lembah Tunas']],
  ['Regions, Camps & Races', 'エヴァーガーデン', 'Garden of Evergreen', 'Garden of Evergreen', ['Garden of Evergreen'], ['Garden of Evergreen']],
  ['Regions, Camps & Races', '風隠れ岩', 'Windbreak Weir', 'Karang Pelindung Angin', ['Windbreak Weir'], ['Karang Pelindung Angin']],
  ['Regions, Camps & Races', 'メルトレイク', 'Melt Lake', 'Danau Melt', ['Melt Lake'], ['Danau Melt']],
  ['Regions, Camps & Races', '飛空船', 'Airship', 'Kapal Udara', ['Airship'], ['Kapal Udara']],
  ['Regions, Camps & Races', '辰王朝', 'Chen Dynasty', 'Dinasti Chen', ['Chen Dynasty'], ['Dinasti Chen']],
  ['Regions, Camps & Races', 'レーブ', 'Lebe', 'Lebe', ['Lebe'], ['Lebe']],
  ['Regions, Camps & Races', '鏡花州', 'Jinghua Cape', 'Jinghua Cape / Provinsi Jinghua', ['Jinghua Cape'], ['Jinghua Cape', 'Jinghua', 'Bunga Cermin']],
  ['Regions, Camps & Races', 'ロースランサ', 'Lors Lains', 'Lors Lains', ['Lors Lains'], ['Lors Lains']],
  ['Regions, Camps & Races', '吉逸楼', 'Jiyi Pavilion', 'Paviliun Jiyi', ['Jiyi Pavilion'], ['Paviliun Jiyi']],
  ['Regions, Camps & Races', 'アヴァリアン', 'Averian', 'Averian', ['Averian'], ['Averian']],
  ['Regions, Camps & Races', 'ロージア帝国', 'Rosier Empire', 'Kekaisaran Rosier', ['Rosier Empire', 'Rosier Imperial'], ['Kekaisaran Rosier']],
  ['Regions, Camps & Races', 'ロジニア連邦', 'Rogenia Union', 'Federasi Rogenia', ['Rogenia Union'], ['Federasi Rogenia']],
  ['Regions, Camps & Races', 'カルノン療養院', 'Carnon Sanatorium', 'Sanatorium Carnon', ['Carnon Sanatorium'], ['Sanatorium Carnon']],
  ['Regions, Camps & Races', '迷跡の森', 'Forest of Lost Traces', 'Hutan Jejak Hilang', ['Forest of Lost Traces'], ['Hutan Jejak Hilang']],
  ['Regions, Camps & Races', '獣人', 'Furrian', 'Furrian', ['Furrian'], ['Furrian']],
  ['Regions, Camps & Races', '翼人', 'Wingfolk', 'Wingfolk', ['Wingfolk'], ['Wingfolk']],
  ['Regions, Camps & Races', '竜人', 'Dragonkin', 'Dragonkin', ['Dragonkin'], ['Dragonkin']],
  ['Regions, Camps & Races', 'パミー', 'Pammy', 'Pammy', ['Pammy', 'Pammies'], ['Pammy']],

  ['Kibos & Taxonomy', '異生類', 'Unique Class', 'Kelas Unik', ['Unique Class'], ['Kelas Unik']],
  ['Kibos & Taxonomy', '幻生類', 'Fantasy Class', 'Kelas Fantasi', ['Fantasy Class'], ['Kelas Fantasi']],
  ['Kibos & Taxonomy', '獣形族', 'Beast Family', 'Keluarga Buas', ['Beast Family'], ['Keluarga Buas']],
  ['Kibos & Taxonomy', '翼形族', 'Feather Family', 'Keluarga Sayap', ['Feather Family'], ['Keluarga Sayap']],
  ['Kibos & Taxonomy', '鱗形族', 'Scale Family', 'Keluarga Sisik', ['Scale Family'], ['Keluarga Sisik']],
  ['Kibos & Taxonomy', '精鬼族', 'Spirit Family', 'Keluarga Roh', ['Spirit Family'], ['Keluarga Roh']],
  ['Kibos & Taxonomy', 'クロディーメ', 'Sheepuff', 'Sheepuff', ['Sheepuff'], ['Sheepuff']],
  ['Kibos & Taxonomy', 'モルフォーレ', 'Phantomfly', 'Phantomfly', ['Phantomfly', 'Phantomflies'], ['Phantomfly']],
  ['Kibos & Taxonomy', 'キャバード', 'Cabbird', 'Cabbird', ['Cabbird'], ['Cabbird']],
  ['Kibos & Taxonomy', 'メテオール', 'Staray', 'Staray', ['Staray'], ['Staray']],
  ['Kibos & Taxonomy', 'モフリーネ', 'Downybrinny', 'Downybrinny', ['Downybrinny', 'Downybrinnies'], ['Downybrinny']],
  ['Kibos & Taxonomy', 'ナイトフォール', 'Vespervamp', 'Vespervamp', ['Vespervamp'], ['Vespervamp']],
  ['Kibos & Taxonomy', 'モフンガ', 'Snowpup', 'Snowpup', ['Snowpup'], ['Snowpup']],
  ['Kibos & Taxonomy', 'フライリー', 'Airay', 'Airay', ['Airay'], ['Airay']],
  ['Kibos & Taxonomy', 'スカイホーク', 'Gusthawk', 'Gusthawk', ['Gusthawk'], ['Gusthawk']],
  ['Kibos & Taxonomy', 'リーフォ', 'Leafox', 'Leafox', ['Leafox'], ['Leafox'], /(?<!フ)リーフォ/],
  ['Kibos & Taxonomy', 'モーモ', 'Flamoo', 'Flamoo', ['Flamoo'], ['Flamoo'], /モーモ(?![ーァ-ヴ])/],
  ['Kibos & Taxonomy', 'モーキュン', 'Mokoon', 'Mokoon', ['Mokoon'], ['Mokoon']],
  ['Kibos & Taxonomy', 'スキャーク', 'Scareclaw', 'Scareclaw', ['Scareclaw'], ['Scareclaw']],
  ['Kibos & Taxonomy', 'ピアッド', 'Notepole', 'Notepole', ['Notepole'], ['Notepole']],
  ['Kibos & Taxonomy', 'セレーシャ', 'Krisha', 'Krisha', ['Krisha'], ['Krisha']],
  ['Kibos & Taxonomy', 'メーフィ', 'Shwoof', 'Shwoof', ['Shwoof'], ['Shwoof']],
  ['Kibos & Taxonomy', '糖鳥', 'Tangtang', 'Tangtang', ['Tangtang'], ['Tangtang']],
  ['Kibos & Taxonomy', 'ビリバー', 'Beaver', 'Beaver', ['Beaver'], ['Beaver']],
  ['Kibos & Taxonomy', 'ボマーク', 'Puffershark', 'Puffershark', ['Puffershark'], ['Puffershark']],
  ['Kibos & Taxonomy', '青華の幼狐', 'Jadefox', 'Jadefox', ['Jadefox'], ['Jadefox']],
  ['Kibos & Taxonomy', 'ブルーダ', 'Bluda', 'Bluda', ['Bluda'], ['Bluda']],
  ['Kibos & Taxonomy', 'ドゥル', 'Doolu', 'Doolu', ['Doolu'], ['Doolu'], /ドゥル(?!ル)/],
  ['Kibos & Taxonomy', 'ガヤック', 'Gadu', 'Gadu', ['Gadu'], ['Gadu']],
  ['Kibos & Taxonomy', 'ルビッツ', 'Rubygrub', 'Rubygrub', ['Rubygrub'], ['Rubygrub']],
  ['Kibos & Taxonomy', '大狼ウル', 'Great Wolf Uru', 'Serigala Agung Uru', ['Great Wolf Uru'], ['Serigala Agung Uru']],
  ['Kibos & Taxonomy', 'ウル', 'Uru', 'Uru', ['Uru'], ['Uru'], /(?<![ァ-ヶー大狼])ウル(?![ァ-ヶー])/],
  ['Kibos & Taxonomy', 'ツリィフ', 'Treef', 'Treef', ['Treef'], ['Treef']],
  ['Kibos & Taxonomy', 'メロウミー', 'Mellowmy', 'Mellowmy', ['Mellowmy'], ['Mellowmy']],
  ['Kibos & Taxonomy', 'ロイレー', 'Royray', 'Royray', ['Royray'], ['Royray']],
  ['Kibos & Taxonomy', 'シークリッド', 'Seacliff', 'Seacliff', ['Seacliff'], ['Seacliff']],
  ['Kibos & Taxonomy', 'カラベッコ', 'Karabecco', 'Karabecco', ['Karabecco'], ['Karabecco']],
  ['Kibos & Taxonomy', 'カラバード', 'Karabird', 'Karabird', ['Karabird'], ['Karabird']],
  ['Kibos & Taxonomy', 'フレイムラーガ', 'Flameraga', 'Flameraga', ['Flameraga'], ['Flameraga']],
  ['Kibos & Taxonomy', 'キングラーガ', 'Kingraga', 'Kingraga', ['Kingraga'], ['Kingraga']],
  ['Kibos & Taxonomy', 'ウーチ', 'Woochi', 'Woochi', ['Woochi'], ['Woochi']],
  ['Kibos & Taxonomy', 'ダルク', 'Darc', 'Darc', ['Darc'], ['Darc'], /ダルク(?!ナイト|コマンド)/],
  ['Kibos & Taxonomy', 'シローポコ', 'Shiropopo', 'Shiropopo', ['Shiropopo'], ['Shiropopo']],

  ['UI Actions & Modes', 'キャンセル', 'Cancel', 'Batal', ['Cancel'], ['Batal', 'Batalkan', 'Membatalkan', 'Dibatalkan', 'Pembatalan']],
  ['UI Actions & Modes', '詳細', 'Details', 'Detail', ['Details', 'Detail'], ['Detail']],
  ['UI Actions & Modes', 'ショップ', 'Shop', 'Toko', ['Shop'], ['Toko']],
  ['UI Actions & Modes', 'クイック編成', 'Quick Formation', 'Tim Cepat', ['Quick Formation'], ['Tim Cepat']],
  ['UI Actions & Modes', '星灯り交換所', 'Starlight Exchange', 'Toko Cahaya Bintang', ['Starlight Exchange'], ['Toko Cahaya Bintang']],
  ['UI Actions & Modes', 'プロミリア漫遊記', 'Promilia Travelogue', 'Kronik Promilia', ['Promilia Travelogue'], ['Kronik Promilia']],
];

function containsAny(text, list) {
  const lower = text.toLowerCase();
  return list.some((pat) => {
    const p = pat.toLowerCase();
    if (/^[a-z0-9 -]+$/.test(p)) {
      const esc = p.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
      const suffix = p.length >= 4 ? '(?:s|es|ed|ing)?' : '';
      return new RegExp(`(^|[^a-z0-9])${esc}${suffix}([^a-z0-9]|$)`, 'i').test(text);
    }
    return lower.includes(p);
  });
}

function buildIndexFromRawSources(enV, idV, enS, idS) {
  const key4096 = fs.readFileSync(path.join(RES_DIR, 'mmap_key_4096.bin'));
  const r3694Vs = path.join(WORKSPACE_DIR, 'backups/r36941668/x9b7yzhh5iiwkv5v6y2cpq.r');
  const r3634Vs = path.join(WORKSPACE_DIR, 'backups/r36345835/c3rqbbhyn3opcm5hhykd0q.r');
  const r3607Vs = path.join(WORKSPACE_DIR, 'backups/r36073714/vloposkmugjanwktsvtwa.r');
  const r3510Vs = path.join(WORKSPACE_DIR, 'backups/r3510740/ncyzlg8lnuikgnj4o9zwtw.r');
  const r3421Vs = path.join(WORKSPACE_DIR, 'backups/r3421686/sz51p396fgnnjrwmhx9tyq.r');
  const r3386Vs = path.join(WORKSPACE_DIR, 'backups/r3386147/2ehfsggkj5zn2ax4j3za.r');
  const r3330Vs = path.join(WORKSPACE_DIR, 'backups/r3330236/jyr8qxgmluy9lgtxnza8jw.r');
  const r3273Vs = path.join(WORKSPACE_DIR, 'backups/r3273853/heqmts9lcjdvbupu0x2wpg.r.original');
  const getVs = readVStringPool(fs.existsSync(r3694Vs) ? r3694Vs : (fs.existsSync(r3634Vs) ? r3634Vs : (fs.existsSync(r3607Vs) ? r3607Vs : (fs.existsSync(r3510Vs) ? r3510Vs : (fs.existsSync(r3421Vs) ? r3421Vs : (fs.existsSync(r3386Vs) ? r3386Vs : (fs.existsSync(r3330Vs) ? r3330Vs : r3273Vs)))))), key4096);

  const staticDir = path.join(WORKSPACE_DIR, 'work/static_chunks_in');
  const r3607Static = path.join(WORKSPACE_DIR, 'backups/r36073714/tn6gmjhd75nmmsa0ib5exa.r');
  const r3330Static = path.join(WORKSPACE_DIR, 'backups/r3330236/qdfevq5hs3qgubrgdwoyua.r');
  let jpSMap = new Map();
  if (fs.existsSync(r3607Static)) {
    jpSMap = loadStaticJpFromBundle(r3607Static);
  } else if (fs.existsSync(staticDir)) {
    for (const f of fs.readdirSync(staticDir).sort()) {
      for (const it of loadJson(path.join(staticDir, f))) {
        jpSMap.set(it.key, it.jp);
      }
    }
  } else if (fs.existsSync(r3330Static)) {
    jpSMap = loadStaticJpFromBundle(r3330Static);
  }

  const rows = [];
  for (const k of Object.keys(enV)) {
    if (!k.startsWith('_')) rows.push({ store: 'vstring', key: k, jp: getVs(Number(k)), en: enV[k], id: idV[k] });
  }
  for (const k of Object.keys(enS)) {
    if (!k.startsWith('_')) rows.push({ store: 'static_ui', key: k, jp: jpSMap.get(k) || '', en: enS[k], id: idS[k] });
  }

  const byJpExact = new Map();
  for (const r of rows) {
    if (!r.jp) continue;
    const arr = byJpExact.get(r.jp) || [];
    arr.push(r);
    byJpExact.set(r.jp, arr);
  }

  const terms = [];
  for (const [category, jp, enCanonical, idCanonical, enAliases, idAliases, jpFilter] of TERM_DEFS) {
    const matched = [];
    let exactCount = 0;
    let enHits = 0;
    let idHits = 0;
    for (const r of rows) {
      const hit = jpFilter ? jpFilter.test(r.jp) : r.jp.includes(jp);
      if (!hit) continue;
      matched.push(r);
      if (r.jp === jp) exactCount++;
      if (containsAny(r.en, enAliases)) enHits++;
      if (containsAny(r.id, idAliases)) idHits++;
    }
    const samples = [];
    for (const r of matched) {
      if (r.jp === jp) samples.push(r);
      if (samples.length >= 2) break;
    }
    for (const r of matched) {
      if (samples.length >= 3) break;
      if (!samples.some((s) => s.store === r.store && s.key === r.key) && containsAny(r.en, enAliases)) {
        samples.push(r);
      }
    }
    const total = matched.length;
    terms.push({
      category,
      jp,
      en: enCanonical,
      id: idCanonical,
      en_aliases: enAliases,
      id_aliases: idAliases,
      mentions_total: total,
      exact_matches: exactCount,
      en_consistent_hits: enHits,
      en_consistency_pct: total ? Number(((enHits * 100) / total).toFixed(1)) : 0,
      id_consistent_hits: idHits,
      id_consistency_pct: total ? Number(((idHits * 100) / total).toFixed(1)) : 0,
      sample_ids: samples.map((s) => ({ store: s.store, key: s.key, jp: s.jp, en: s.en, id: s.id })),
    });
  }

  const exactUiLabels = [];
  for (const [jp, list] of byJpExact.entries()) {
    if (jp.length <= 20 && list.length >= 3 && jp !== 'テストテキスト') {
      const enCounts = {};
      const idCounts = {};
      for (const x of list) {
        enCounts[x.en] = (enCounts[x.en] || 0) + 1;
        idCounts[x.id] = (idCounts[x.id] || 0) + 1;
      }
      exactUiLabels.push({
        jp,
        occurrences: list.length,
        en_variants: enCounts,
        id_variants: idCounts,
        keys: list.slice(0, 6).map((x) => `${x.store}:${x.key}`),
      });
    }
  }
  exactUiLabels.sort((a, b) => b.occurrences - a.occurrences || a.jp.localeCompare(b.jp));

  const totalMentions = terms.reduce((s, t) => s + t.mentions_total, 0);
  const totalEnHits = terms.reduce((s, t) => s + t.en_consistent_hits, 0);
  const totalIdHits = terms.reduce((s, t) => s + t.id_consistent_hits, 0);

  return {
    schema: 1,
    version: 'v0.10.17',
    audited_strings: {
      vstring: Object.keys(enV).filter((k) => !k.startsWith('_')).length,
      static_ui: Object.keys(enS).filter((k) => !k.startsWith('_')).length,
      total: rows.length,
    },
    summary: {
      indexed_terms: terms.length,
      repeated_standalone_labels: exactUiLabels.length,
      total_term_mentions: totalMentions,
      weighted_en_consistency_pct: Number(((totalEnHits * 100) / totalMentions).toFixed(1)),
      weighted_id_consistency_pct: Number(((totalIdHits * 100) / totalMentions).toFixed(1)),
    },
    terms,
    repeated_ui_vocabulary: exactUiLabels.slice(0, 50),
  };
}

function renderGlossaryMarkdown(data) {
  const byCat = new Map();
  for (const t of data.terms) {
    const arr = byCat.get(t.category) || [];
    arr.push(t);
    byCat.set(t.category, arr);
  }

  const lines = [];
  lines.push(`# Ruza-Lang Glossary & Vocabulary Consistency Index (\`${data.version}\`)`);
  lines.push('');
  lines.push(`Indexed directly against **\`${data.audited_strings.total.toLocaleString('en-US')}\` trilingual strings** (\`${data.audited_strings.vstring.toLocaleString('en-US')}\` \`VStringPool\` + \`${data.audited_strings.static_ui.toLocaleString('en-US')}\` \`Static UI KeyConfig\`) across [\`patches/full-en-3219598.json\`](patches/full-en-3219598.json), [\`patches/full-id-3219598.json\`](patches/full-id-3219598.json), [\`patches/static-ui-en-3219598.json\`](patches/static-ui-en-3219598.json), and [\`patches/static-ui-id-3219598.json\`](patches/static-ui-id-3219598.json).`);
  lines.push('');
  lines.push(`- **Indexed Canonical Terms:** \`${data.summary.indexed_terms}\` across \`${byCat.size}\` categories (\`${data.summary.total_term_mentions.toLocaleString('en-US')}\` total cross-corpus occurrences)`);
  lines.push(`- **Weighted Cross-Corpus Consistency:** **\`${data.summary.weighted_en_consistency_pct}%\` EN** · **\`${data.summary.weighted_id_consistency_pct}%\` ID**`);
  lines.push(`- **Machine-Readable Raw Data:** [\`patches/glossary-index.json\`](patches/glossary-index.json) (verify anytime with \`node tools/index-glossary.mjs --verify\`)`);
  lines.push('');

  for (const [cat, items] of byCat.entries()) {
    lines.push(`## ${cat}`);
    lines.push('');
    lines.push('| JP Term | Canonical EN | Canonical ID | Mentions | EN % | ID % | Sample Raw String IDs |');
    lines.push('| :--- | :--- | :--- | ---: | ---: | ---: | :--- |');
    for (const t of items) {
      const refs = t.sample_ids.map((s) => `\`${s.store}:${s.key}\``).join(', ');
      lines.push(`| ${escapeMd(t.jp)} | **${escapeMd(t.en)}** | **${escapeMd(t.id)}** | ${t.mentions_total} | ${t.en_consistency_pct.toFixed(1)}% | ${t.id_consistency_pct.toFixed(1)}% | ${refs} |`);
    }
    lines.push('');
  }

  lines.push('## Repeated Standalone UI Vocabulary');
  lines.push('');
  lines.push('Exact short UI strings appearing multiple times across `VStringPool` & `Static UI KeyConfig`:');
  lines.push('');
  lines.push('| JP String | Count | English Raw Values (`patches/*-en-*`) | Indonesian Raw Values (`patches/*-id-*`) | Raw Keys |');
  lines.push('| :--- | ---: | :--- | :--- | :--- |');
  for (const r of data.repeated_ui_vocabulary) {
    const enStr = Object.entries(r.en_variants).map(([v, c]) => `\`${escapeMd(v)}\` (${c}x)`).join(', ');
    const idStr = Object.entries(r.id_variants).map(([v, c]) => `\`${escapeMd(v)}\` (${c}x)`).join(', ');
    const keys = r.keys.map((k) => `\`${k}\``).join(', ');
    lines.push(`| ${escapeMd(r.jp)} | ${r.occurrences} | ${enStr} | ${idStr} | ${keys} |`);
  }
  lines.push('');

  lines.push('## Raw Data String Examples (Ctrl+F in `patches/`)');
  lines.push('');
  lines.push('| Term | Store / ID | Original JP | Patched EN | Patched ID |');
  lines.push('| :--- | :--- | :--- | :--- | :--- |');
  for (const t of data.terms) {
    const ex = t.sample_ids[0];
    if (!ex) continue;
    const jp = ex.jp.length > 72 ? `${ex.jp.slice(0, 69)}...` : ex.jp;
    const en = ex.en.length > 72 ? `${ex.en.slice(0, 69)}...` : ex.en;
    const id = ex.id.length > 72 ? `${ex.id.slice(0, 69)}...` : ex.id;
    lines.push(`| ${escapeMd(t.jp)} → **${escapeMd(t.en)}** | \`${ex.store}:${ex.key}\` | ${escapeMd(jp)} | ${escapeMd(en)} | ${escapeMd(id)} |`);
  }
  lines.push('');
  return lines.join('\n');
}

const enV = loadJson(path.join(PATCHES_DIR, 'full-en-3219598.json'));
const idV = loadJson(path.join(PATCHES_DIR, 'full-id-3219598.json'));
const enS = loadJson(path.join(PATCHES_DIR, 'static-ui-en-3219598.json'));
const idS = loadJson(path.join(PATCHES_DIR, 'static-ui-id-3219598.json'));

const verifyOnly = process.argv.includes('--verify');
const r3607Vs = path.join(WORKSPACE_DIR, 'backups/r36073714/vloposkmugjanwktsvtwa.r');
const r3510Vs = path.join(WORKSPACE_DIR, 'backups/r3510740/ncyzlg8lnuikgnj4o9zwtw.r');
const r3421Vs = path.join(WORKSPACE_DIR, 'backups/r3421686/sz51p396fgnnjrwmhx9tyq.r');
const r3386Vs = path.join(WORKSPACE_DIR, 'backups/r3386147/2ehfsggkj5zn2ax4j3za.r');
const r3330Vs = path.join(WORKSPACE_DIR, 'backups/r3330236/jyr8qxgmluy9lgtxnza8jw.r');
const r3273Vs = path.join(WORKSPACE_DIR, 'backups/r3273853/heqmts9lcjdvbupu0x2wpg.r.original');
const staticDir = path.join(WORKSPACE_DIR, 'work/static_chunks_in');
const r3607Static = path.join(WORKSPACE_DIR, 'backups/r36073714/tn6gmjhd75nmmsa0ib5exa.r');
const r3330Static = path.join(WORKSPACE_DIR, 'backups/r3330236/qdfevq5hs3qgubrgdwoyua.r');
const hasRawSources = (fs.existsSync(r3607Vs) || fs.existsSync(r3510Vs) || fs.existsSync(r3421Vs) || fs.existsSync(r3386Vs) || fs.existsSync(r3330Vs) || fs.existsSync(r3273Vs)) && (fs.existsSync(r3607Static) || fs.existsSync(staticDir) || fs.existsSync(r3330Static));

if (!verifyOnly && hasRawSources) {
  const indexData = buildIndexFromRawSources(enV, idV, enS, idS);
  fs.writeFileSync(INDEX_PATH, JSON.stringify(indexData, null, 2) + '\n', 'utf8');
  fs.writeFileSync(GLOSSARY_MD_PATH, renderGlossaryMarkdown(indexData), 'utf8');
  console.log(`Generated ${INDEX_PATH} & ${GLOSSARY_MD_PATH}`);
  console.log(`Audited ${indexData.audited_strings.total} strings | ${indexData.summary.indexed_terms} terms (${indexData.summary.total_term_mentions} mentions) | EN=${indexData.summary.weighted_en_consistency_pct}% | ID=${indexData.summary.weighted_id_consistency_pct}%`);
} else {
  const idx = loadJson(INDEX_PATH);
  let checkedSamples = 0;
  let mismatches = 0;
  for (const t of idx.terms) {
    for (const s of t.sample_ids) {
      checkedSamples++;
      const actualEn = s.store === 'vstring' ? enV[s.key] : enS[s.key];
      const actualId = s.store === 'vstring' ? idV[s.key] : idS[s.key];
      if (actualEn !== s.en || actualId !== s.id) mismatches++;
    }
  }
  if (mismatches > 0) {
    console.error(`FAILED: ${mismatches}/${checkedSamples} raw sample mismatches in glossary-index.json`);
    process.exit(1);
  }
  console.log(`Verified ${idx.terms.length} glossary terms & ${checkedSamples} raw samples against patches/*.json (0 mismatches).`);
}
