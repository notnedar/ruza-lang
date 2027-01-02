use crate::crypto_lz4::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use sysinfo::{ProcessesToUpdate, System};

// Embedded verified payloads compiled directly into the standalone executable
pub const EMBED_MMAP_KEY: &[u8] = include_bytes!("../resources/mmap_key_4096.bin");

const EMBED_VSTRING_EN_GZ: &[u8] = include_bytes!("../resources/vstring_en.bin.gz");
const EMBED_STATIC_UI_EN_GZ: &[u8] = include_bytes!("../resources/static_ui_en.bin.gz");
const EMBED_BUILTIN_EN_GZ: &[u8] = include_bytes!("../resources/builtin_en.bin.gz");
const EMBED_RESOURCES_DIFF_EN_GZ: &[u8] = include_bytes!("../resources/resources_diff.bin.gz");

const EMBED_VSTRING_ID_GZ: &[u8] = include_bytes!("../resources/vstring_id.bin.gz");
const EMBED_STATIC_UI_ID_GZ: &[u8] = include_bytes!("../resources/static_ui_id.bin.gz");
const EMBED_BUILTIN_ID_GZ: &[u8] = include_bytes!("../resources/builtin_id.bin.gz");
const EMBED_RESOURCES_DIFF_ID_GZ: &[u8] = include_bytes!("../resources/resources_diff_id.bin.gz");

const EMBED_NEWS_EN_GZ: &[u8] = include_bytes!("../resources/news_en.bin.gz");
const EMBED_NEWS_ID_GZ: &[u8] = include_bytes!("../resources/news_id.bin.gz");

const EMBED_FONT_BARLOW_MED_GZ: &[u8] = include_bytes!("../resources/font_barlow_med.ttf.gz");
const EMBED_FONT_BARLOW_SEMI_GZ: &[u8] = include_bytes!("../resources/font_barlow_semi.ttf.gz");
const EMBED_UI_IMAGES_EN_GZ: &[u8] = include_bytes!("../resources/ui_images_en.bin.gz");
const EMBED_UI_IMAGES_ID_GZ: &[u8] = include_bytes!("../resources/ui_images_id.bin.gz");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FontMode {
    Default,
    Barlow,
}

impl FontMode {
    pub fn from_opt(s: Option<&str>) -> Self {
        match s.unwrap_or("default").to_ascii_lowercase().as_str() {
            "barlow" => FontMode::Barlow,
            _ => FontMode::Default,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            FontMode::Default => "Default (MiSans)",
            FontMode::Barlow => "Barlow Semi Condensed (Compact)",
        }
    }
}

pub const VSTRING_STRINGS: usize = 80973;
pub const STATIC_UI_STRINGS: usize = 3135;
pub const STATIC_PKG_STRINGS: usize = 113;
pub const RESOURCES_STRINGS: usize = 358;
pub const TOTAL_STRINGS: usize = VSTRING_STRINGS + STATIC_UI_STRINGS + STATIC_PKG_STRINGS + RESOURCES_STRINGS;
pub const ANDROID_TOTAL_STRINGS: usize = VSTRING_STRINGS + STATIC_UI_STRINGS;

// Verified client build metadata for version sync checks
pub const EXPECTED_CLIENT_VERSION: &str = "1.0.2";
pub const EXPECTED_RES_REVISION: &str = "36941668";
pub const EXPECTED_BUILD_GUID: &str = "6310abcfe75841bcac713c29234fe986";

// Verified Android client metadata (r3273851 / r3219596+, v1.0.0 — universal hotfix-proof engine)
pub const ANDROID_PACKAGE_ID: &str = "com.Yostar.AzurpromiliaJP";
pub const ANDROID_EXPECTED_VERSION: &str = "1.0.0";
pub const ANDROID_EXPECTED_RES_REV: &str = "3273851";

// Constant Unity CAB directory name for ast_staticTextKeyConfig across PC & Android builds
pub const STATIC_UI_CAB_NAME: &str = "CAB-d373fa6fedc5b221683a433ac01d8eb0";
pub const KNOWN_PC_STATIC_UI_NAMES: &[&str] = &[
    "tn6gmjhd75nmmsa0ib5exa.r",
    "qdfevq5hs3qgubrgdwoyua.r",
    "l6id5lhgpsnucovamff5a.r",
    "h3y7ujukwn9qbhoqhzkkg.r",
    "yr49bxop0f3reujfsmyfca.r",
];
pub const KNOWN_ANDROID_STATIC_UI_NAMES: &[&str] = &["nibdvaxcnfh3en5bnvhtw.r"];

pub const RAW_BUNDLE_REL_DIR: &str = r"AzurPromiliaJP_Data\.res\raw_base_package\BundleFiles";
pub const DEFAULT_BUNDLE_REL_DIR: &str = r"AzurPromiliaJP_Data\.res\default_package\BundleFiles";
pub const STATIC_PKG_REL: &str = r"AzurPromiliaJP_Data\StreamingAssets\.res\static_package\6pq4a7hlp7zidu91dvvww.r";
pub const RESOURCES_REL: &str = r"AzurPromiliaJP_Data\resources.assets";
pub const SHAREDASSETS0_REL: &str = r"AzurPromiliaJP_Data\sharedassets0.assets";

// Active PC default_package font bundles (JP ResourcesLang/jp + fallback MiSans prefabs)
const PC_FONT_JP_SDF_REL: &str = r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\hqqoy0ojvzpggukcf5m85w.r";
const PC_FONT_JP_A00_REL: &str = r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\xlpsyuxnoz1cjmawi1wcxa.r";
const PC_FONT_JP_B00_REL: &str = r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\awcxxitzquckttvmx0c5q.r";
const PC_FONT_DEF_SDF_REL: &str = r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\xyqjdcxirj4zgne0y168pw.r";
const PC_FONT_DEF_A00_REL: &str = r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\0cisenmukjlgwwq2lypujw.r";

const PC_UI_IMAGE_SPECS: &[(&str, &str)] = &[
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\qdfevq5hs3qgubrgdwoyua.r", "qdfevq5hs3qgubrgdwoyua.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\l6id5lhgpsnucovamff5a.r", "l6id5lhgpsnucovamff5a.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\lh9z1hcpgkenfbby2w04q.r", "lh9z1hcpgkenfbby2w04q.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\4n25nkm8tqka2wtfkygjng.r", "4n25nkm8tqka2wtfkygjng.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\vlzfm1frvfr4ik1qfdf4pq.r", "vlzfm1frvfr4ik1qfdf4pq.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\h4l3orrhna7b5e97bzwq.r", "h4l3orrhna7b5e97bzwq.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\cef8kum8pdvnbr3kiotqgg.r", "cef8kum8pdvnbr3kiotqgg.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\tprotnz6dm2qze3rcehea.r", "tprotnz6dm2qze3rcehea.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\y62lithgztdtinlijh6qbq.r", "y62lithgztdtinlijh6qbq.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\rj33ghqrzprt095o8qu58w.r", "rj33ghqrzprt095o8qu58w.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\waqs7vmxzht4xiobwlcyw.r", "waqs7vmxzht4xiobwlcyw.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\6pf3lsgguo3afs5wpexj2a.r", "6pf3lsgguo3afs5wpexj2a.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\w8ovnhnfqac4q9sf64o89a.r", "w8ovnhnfqac4q9sf64o89a.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\lhj2ipjcrxigsn1vjfrgng.r", "lhj2ipjcrxigsn1vjfrgng.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\mqkebdtyzkgjscgwc3rhka.r", "mqkebdtyzkgjscgwc3rhka.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\zr75k3hncyt5gaqtyt3w.r", "zr75k3hncyt5gaqtyt3w.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\tn6gmjhd75nmmsa0ib5exa.r", "tn6gmjhd75nmmsa0ib5exa.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\jilibz9vxifkvnxlt7zala.r", "jilibz9vxifkvnxlt7zala.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\ui91u0vmgmha1xh9mzylw.r", "ui91u0vmgmha1xh9mzylw.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\rzrw053jvbyjafdm5udybg.r", "rzrw053jvbyjafdm5udybg.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\j7ywacu4kr7pbeoipe4xg.r", "j7ywacu4kr7pbeoipe4xg.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\rcht05l8lypcpapmdzoh4q.r", "rcht05l8lypcpapmdzoh4q.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\ybizsajhbzee2nq8x5niw.r", "ybizsajhbzee2nq8x5niw.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\axxoz4cxbdeldy4d5l1fq.r", "axxoz4cxbdeldy4d5l1fq.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\umhifbjegqjd6kqf8vyxua.r", "umhifbjegqjd6kqf8vyxua.r"),
    (r"AzurPromiliaJP_Data\.res\default_package\BundleFiles\owotfw8k5eldf7b2egka.r", "owotfw8k5eldf7b2egka.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\tqells6pca8ieju9qlbuw.r", "tqells6pca8ieju9qlbuw.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\gjz0cq0xzgmawcz2estyow.r", "gjz0cq0xzgmawcz2estyow.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\elqxmtdnvdcizik2uxq5ng.r", "elqxmtdnvdcizik2uxq5ng.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\gczjhnfj9z7e1aaeuqi7w.r", "gczjhnfj9z7e1aaeuqi7w.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\favhhooqvndyiqnlzuvnq.r", "favhhooqvndyiqnlzuvnq.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\m6dkxhibakmlc1pvfz5rfa.r", "m6dkxhibakmlc1pvfz5rfa.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\bqurg7lb2nki5wrdx8fa.r", "bqurg7lb2nki5wrdx8fa.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\zi4vgjspzh0qjxdpbzap1w.r", "zi4vgjspzh0qjxdpbzap1w.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\wgcgjo7v6apcahayzgognq.r", "wgcgjo7v6apcahayzgognq.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\zbnrqpofzxrbhshjawkcmg.r", "zbnrqpofzxrbhshjawkcmg.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\lznwxteduzsxrocekgqlsq.r", "lznwxteduzsxrocekgqlsq.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\k1xurxhrjn5htvviqckra.r", "k1xurxhrjn5htvviqckra.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\riqwekzkz06afdubftzd2w.r", "riqwekzkz06afdubftzd2w.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\qhgy5jfbttg3g2kcw3jq.r", "qhgy5jfbttg3g2kcw3jq.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\ajv5ofdivfqxtqddovbw.r", "ajv5ofdivfqxtqddovbw.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\hl6fvlixb4lhqhh81icn0q.r", "hl6fvlixb4lhqhh81icn0q.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\hqqoy0ojvzpggukcf5m85w.r", "hqqoy0ojvzpggukcf5m85w.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\8ju3gnhu2r6xexlriz5w.r", "8ju3gnhu2r6xexlriz5w.r"),
    (r"AzurPromiliaJP_Data\StreamingAssets\.res\default_package\bp3a6oozlibqzuxba8g.r", "bp3a6oozlibqzuxba8g.r"),
];

const JP_SDF_A00_CAB: &str = "CAB-85b17a1d6be0078245e2c5a5522a9a8c";
const JP_SDF_B00_CAB: &str = "CAB-90bbe303cefb1750e1bd4584679caf08";

// Known Original JP SHA-256 hashes (r3219598 / r3273853 / r3283940 / r3299062 / r3330236 PC + r3219596 Android)
pub const VSTRING_ORIG_SHAS: &[&str] = &[
    "99B8129D49586D26745630A76423609123DDCB1A7AAD3E0A971886B13336A878", // PC r3219598
    "60E09FA31AC7E43E2A74CB7E722CF19B3331A188817125A086A57A17A34987EE", // PC r3273853 / r3283940
    "E3773AEA6277EF094E00BAFDC803CAD37E89A96F2A077EEDD524D5ACE8F57226", // PC r3299062
    "DE108554C38E466CCC9366752F1DC2D5A2E01B0ABB60ED4392F1C26835290F0B", // PC r3330236
    "D8969FA79445591B2A03B2AE8CC4ED02B5DD78922E021A65516A5B875874BE57",
    "48611C9DDEEFE751AA7506E6DD27E059F3E2FF7593DD42DEB837A2FCF65072B7",
    "189B2B3AAEE725415F34708ABE609C9059C932A442197C6DC999C4B38BFB1989",
    "CA1DF6EF4FC26E903BB17EED3CCE0B8836C5EBC73040E1C272E3F43874A9F071",
    "517EB947CF4C465F2A0C74827D3CA2F293E1F4E7ADB8C7700F61E79A0F30A659",
    "712718FE6E74240926EF511289337E683079CC8BA0C7B698282D73326403019D",
    "CFAEEB2284EDF2BF8B3D75E03578FA184ADE6F3858B7267063A53EADE2B2B438",
];
pub const STATIC_UI_ORIG_SHAS: &[&str] = &[
    "701F04842F5156DA177BD4946A1CF9B7C055F2A614003C2C13C8567FA14E0FC3", // PC r3219598
    "9771462BACB96C7EE544FE53D0D2A4E56E3576B1336D2A2EC6653BFEF1A6A138", // PC r3273853
    "EAD4A6131CC60ADDA486B413B487BDB1EEA9FB95FA466BFF4D364F9ACD236AB5", // PC r3283940
    "D02584DDA97C8F629D54EA431D14D04EC075A1AFB447629012DA8CECE9B3EB00", // PC r3330236
    "1C331E6DCAC74CB53C4F60408DDDE6E0E480137F4F2B3FFAAD1B8BAF24F3D3B7",
];
pub const ANDROID_VSTRING_ORIG_SHAS: &[&str] = &[
    "C6BA69F2403102A9D4DBF2B3AB079ABBE7DE25896ABDB3969DD5B7988A2DB013", // Android r3219596
];
pub const ANDROID_STATIC_UI_ORIG_SHAS: &[&str] = &[
    "53A36C59B4ABABF9457ED37B195092DCAFD491C2D95D9BA75A61998C0138D22A", // Android r3219596
];

// Known legacy/current patched SHA-256 hashes (in addition to dynamic _ruza_state.json tracking!)
pub const VSTRING_KNOWN_EN_SHAS: &[&str] = &[
    "81B770280B2C8C307B7CD7A3CC038207B392A6256D34514FAB8ACE410A82F57B", // v0.9.0 PC r3219598
    "9C4283483E66F334929C92E620BB1A7345E83CBF10DF29DF4BD17CBB20687F05", // v0.9.0 PC r3273853
    "61A6FCC2A32950381D5468AC5D1E6C02651D6B89BC846E220EC266395EDE1E7E", // v0.9.1 PC r3219598
    "D3749817194F947BE336AE855300EF9AE8CB59CCA6EC2B18D85AA93A006589D8", // v0.9.1 PC r3273853
    "A9EB1A961D611BB6A0899A5CB7C038B6F3C93590A971F0B0C98B332380A229EA", // v0.9.2 PC r3219598
    "2C9AB1152E21BFDC05B8C218EC8F81B4947B31CDE99DE67948D51A94B5899D40", // v0.9.2 PC r3273853
    "FBA603AC823E1E197DA2FD57FCBC98D9FF0E1609866D2497A0AB4AEAB2B7E5BD", // v0.9.3 PC r3219598
    "3368C307936EA0C3E198FA1C9D094D4CFC021D580C59EF622B90AD08FB8DC73F", // v0.9.3 PC r3273853
    "EF5DCA780D713960670BF68291222E1A604310989EB5BB7E18B542E2C73883B6", // v0.9.6 PC r3219598
    "286CD48EB88CC50E342E2A33E3087827CDAC6F59ACE72599E53845F041B970D0", // v0.9.6 PC r3273853 / r3283940
    "6ED421D9EA74A6270350980745FA5C155AB8C3A221556CEDEA0565574D9DBA64", // v0.9.8 PC r3299062
    "7430AEB9E76D1D709E2941B103622F877F5C19841CAFCB9D040D96747062ECB1", // v0.9.11 PC r3330236
    "8666BB8633C86CE7522374E67D15D21EFEB839613EDCDA4E4B898B9C063B0260",
    "36CD5E1C6C16F36B96187E84B6D52C0B2CE9F754C58143E756011C5DB4A91D36",
    "4126346D9C4B85A35F63714B5A86F38FAA21733CE45CCA9807B7DEAB6162784C",
    "0DB1C26724E0C0F26527DF9CCF65F049FBC232E2D5D6A639DD41991396A49E8E",
    "4F9CBAB58983D65E322E85825370BDBBB8B635B1F3E8E926CD87846DE4278755",
    "F72BA51E2C23043E335C6D716A2A60A750ADBED043B12B6537FA87AD8D7D44F7",
    "4E2536E79D23A96E3118D8D078B976BB01D1D0954DCFE1D7F73949BA1CDCD0A4",
    "4BA90CA9DB436CFA4DDF8172E4BC380C26C5EFB5F51FFDA9DDCDDBB76CF914C0",
    "506FFB1D7080C59A929A743006997E599F931483D453D24C1B917DACD690C473",
    "DC1356E56D45DC5BF56DF1843F8636898A53C94F2A26CB157D340FBCF391CEE9",
    "944CED2DCCDE336083D48FA3B48FE94F8ADF92E86080E82C2BF3B10761516257",
    "0FA92FD695EAF4EF46CE9FF0B033B1485656FE7B70CE649520181E420E1426EC",
    "0D47DEB30289C4717063E2E69D8FB0C7997ABC0F4645392B710D85FE1BCBE081",
    "273A8243E8D56DAF834445135D6210294E6808251977C026224CB56BD07D8F26",
    "93DB066029872E176FC03CDE1047B53E72FFAC4AA5493A0823544D8C5EA720D0",
    "FF5E39A23B0D5AA4CCB913BC21C722BD003515D0E4E4B1DE38185D75D71B3588",
    "B2A07BE86FA73CEEF8B6E07EEB2170652BA0548EBF38D1D361CAED68AFC461B5",
    "51A68E357C1D81EC64561FCAA47DBD7DD90D724A865B72A88CE5D5C0F939AB89",
    "D91CC43F51B715E84D7F50B659E5FB3886224D7A0F6F9A8B914A5DDBCC556925",
    "1C9C368178E5AC5C7A92FB1010928B7644FEA45001F77682404E890FCE254203",
    "6F26535FAF3FBA8687F084AE21F2CB93274C71B6845CC59A8983A2925E20546C",
    "1478B3E09184BEB1C56AB56A706C0252B6A0B543E4F50E3A9E925AAC3904AC76",
    "548B1D1A685CBEED2F8FCB10CD829C30DD9A6E768871E504A343D30F620E65FA",
    "CAB8C271FE4CA810BB9B46A5D9D9F0A8423DEFE39044CC7723545C64D4ADC6F7",
    "85A7129FF479FE21450733CC24C3020C9DB864B7AC5884B1FB5E910804FE2965",
    "65D176C6B26F87A8B80000EDB5A9ECEB7F59561A3B6D87D0948E426266ACD6D1",
    "1D1F83AFAC1AA591B7E872D1FF0C3778087AE41AFF55C43C0F921D2DEF97445E",
    "F8B2A4B0093467174F3FC2F6F2F3B0C43AD5721DE378A2DB2DFDCD12A9DF70BA",
    "BCB28C4C3D581F1F2B286E3116FCFF3CC20901BBF0212035F9C1C0A33687A7C2",
    "DCCC898A85FE97B2FE9B8FFBFBECF54513BEFF4CF4B23234875B0068047BF8C4",
    "4249FA8168744E1BEF8B574C23EC852BA75373C165001ABB982367F60C9F072E",
    "251C7A26F6F1E856DB1D29FB8E52525BE0BCE0609F14D99575902760E7565385",
    "31D79DE59E2E46C26018268AA71468C79291ADCD5514A494720CAE26E3F4DDEA",
    "28D4AA5C2262B642BAAE55AA909AA7EF95922AE088D0D7127DCC1FD76FD07598",
    "DFC7BCF5F5E51FE725CDD67843B66CF036F6BB6F2C9CB0A97B9BE8B7A26FA182",
    "7A2665339EE9615F1063C3AA4C24243C2E55E0C438881A535411D1BC671C4A61",
    "B4EC8B3ED47CF8E97B66A11CD89CDFBEA444E722CA6900D41881E48E712449A3",
    "06020EA2C48BA8872C35D99E7017AB09E2CA75D95A6687A06C407CBC8D84EFD5",
];
pub const VSTRING_KNOWN_ID_SHAS: &[&str] = &[
    "ED57A17D9C884CE436C81533D1A772C30AEE3FBCD85093C694B6973097BB904F", // v0.9.0 PC r3219598
    "5B0C27CBBA77FD7B9BCAC0D4A263177FCAEFE7FAEBB20A1516BA802028183D4A", // v0.9.0 PC r3273853
    "25B6E35D1CDC49E2F49315DD98C7538692082C350B54650CD5A9EC68919AE524", // v0.9.1 PC r3219598
    "2FC141815581A91928C2B8E730666D7EC6A831E0F7B3C59F0B85C8D78BF57433", // v0.9.1 PC r3273853
    "FB63C80B5326FD74A448DF3F44A4CB4A196C977EB220BD085589A748663063E3", // v0.9.2 PC r3219598
    "33A485100DC66FC37DAF9181E2EF6D7E7DCE83C564F5D23DC0B12BB6AEC4FAE8", // v0.9.2 PC r3273853
    "E28CCF0CB20B838D4B44B9F04BDDD93C4321FA1D68FDA65949480F482083A1D2", // v0.9.3 PC r3219598
    "207AE0CA54FF4017FAB2C3818069FA1353F36FF8978A9892800A62986EBF800C", // v0.9.3 PC r3273853
    "345BE749BE79B9081290E797ECEF6360BBD48F9C388EA6139A17EED6BC0A674E", // v0.9.6 PC r3219598
    "29B3DE8301281F4955EB2A8FBDF1ECC56E954D93C1E7B07D3F636972C55664DE", // v0.9.6 PC r3273853 / r3283940
    "F711F01713664BF99E4F2243F49DEA55543B0AC2978772FF29D914D91B7BF6A0", // v0.9.8 PC r3299062
    "E7A95291E0BB7F58059257A3C1AAAD41A9B5965F67E1F47E38B2F59857CF061D", // v0.9.11 PC r3330236
    "AE97D2E255A29AE7C5C48BBB07C26C2B5D43243241A64E55DF5BE268B4D67CF5",
    "707C0F40D388D2D798A7F6EB0DB6A8BBA3FDC6FA30746FBB4B6141C0710D1ADB",
    "96920ADDEBFD6E48BE430FB5BEE433E468EFE0A51A745E484B32FC7A10615551",
    "ED6945A545A6780053C00C16E05C5603BF66F38C9AFE9E2FC9A4F4AAF0EF941E",
    "CF7B0AF7ED98CCFE03A5192BFE371C1E502C03F9741559A7732FDCA6ABE4EF33",
    "B34690A60C116424B932D7A241A02203CD1AF168D27E2D2148B294FC04ED5158",
    "E0829A9730571C74A818FA29ABD1EBD23998C4BDCC908F7C29F097246FC3ED3B",
    "199BAB02B8AEA83CB058A30DE7893D0ADFA905D99D14A4BA2648FACCDBE6E76E",
    "81C233450504FAEBE50965C587ABCB1272FE3E3E88ED746EA4DC8A5929F46332",
    "FF00FE0DB4CFBBE72BB32434ADE402E2C965C1D7A1DA79D94256133B5BF883F1",
    "944BF7EDDCDC10BDB92CA4617C61DF87629DE5ABF66F584C9F613A317773F0F5",
    "062E7DCC10003C91746DC655E4CCD382B8076A99ED518A8DCF1C767C581BB146",
    "B7B21F8A181DC35BE4AE827430B8225B89F5BE9CBCA4E79862B7F94773F3F5A3",
    "5F994608D7FE249DDA7CFEFA3657E9CA9B5AD98B22BDF7F93C2FD169DFCEDCFD",
    "D49554C41B20A6FBEA1B2D4A9DB8C77A5EA38CA41F7C0500C2DF7982E17752C3",
    "12D759B9B77CC314259E8DFFD1D28CBE275D08205F2BBC09E42A33E40EE210DF",
    "F63B7CEE62F144A8460A5EB35A889E77F7C9B86539A1E218C435548EB3F060D9",
    "5282041AB5FE2806327BD4CCF3CFB591EED6E81AF08BD09F8A3990EB5F65D106",
    "EB137808601AB888B1FD9BEDE30B97F2EB3E4D294027133BAF02854D7ADDB216",
    "EC480D3B73786DD4E31D372787E072CDAF9CA4D5C2F3531A605E1066ED7E8739",
    "D9AA1316DEC06E12AC666C5FC1D2E186EA9B7672C2A4855C141EC00CAD0A31E0",
    "F994D27C5D2C6AE83BB78960BE89CF233F3FD2E5EFBB3E5557C8160D8193A706",
    "98C0E7339D6EB7D2079596D8D608A0BF4B8511E70870F3F0096752FD6C7AEFE0",
    "D71264776B6A3B3039C4B12004446AFE23E6E02D55619AFEAF72AB8E9C573441",
    "A170BAF16D27B291A6B04A47F6F8ED0556196142143D5BAC834C8ECFD1E19F20",
    "C762201CC56AC40FC0ACB85570FC6CE4B85EACD6B2BC9D1173104F4C22555F23",
    "A7DCD22CFCD3C21871B8C9534830B2F22816168E65B54A8AE22D3DAB2130648B",
    "7B6726F8019C02DE45DDED78E6FA2F158A90CFA45C1BF062C18926E560DAEDEC",
    "8646D1FB314ADA0347B38C188F4CAC25890588227365744352BBBFF20A663889",
    "F8BBF9D36B52D6B09364B5CE1B75A3B870A41D111A368F3A75562D4FFC96E134",
    "8214AF185C46F64FACA6D3A1765CA7BC086035B74FE2971130134DE82352B04F",
    "02067250AAAEF2088AE7AE78E5ECAF5978D33A2C138048A99E734AC240152492",
    "FE3DA3FCE10E2C5A716B98069D5982E751D595151A8D893BDA8F4B94545892E4",
    "3AB0AA5C9B0470EF91D903346D46E0EAC4B8D08F66E3C62FC22B4507E2CB6507",
    "0D0822DCAF1206BBEB7CD208A76708AD18E203450C2E0450EC24631F87A648F7",
    "F5D62AF0F20B58DB3BEDED444319C77E47287D47957341E77A79A1B103FBBDB5",
];
pub const STATIC_UI_KNOWN_EN_SHAS: &[&str] = &[
    "8679E44FF0EA0493F464201DD26AC9D4185935CB3A98F99649559066C492BFDA", // v0.9.0 PC r3219598
    "B0CF69FFF31ACB0D3D9D6B9A267D0C16B15A64FBE9E27E9FA93CF7468DDDF11C", // v0.9.0 PC r3273853
    "9F0270ACF3A046A441AE25BEF3CC1CE039EBA0DE22ED179808FECD9875ACF26C", // v0.9.1 PC r3219598
    "7900C693A5C922A52B376AB3B62D03DA18E5C03E446B812D1D49CE3DA3FD6683", // v0.9.1 PC r3273853
    "3FDA5137DBBDFF1F3B706C320ECB1C28A8036E466E233D10B83FF4846F0FA5BF", // v0.9.3 PC r3219598
    "32E114D65E87D9B9B41E60566E191DC2B8C1AB534421B54CEB0684E0F257C576", // v0.9.3 PC r3273853
    "5510088DF54DE51025BF4CB8AC2964484546A272FD7216B948A4850499DA0708", // v0.9.6 PC r3219598
    "C78B1254D7F1765B344E5AF1D20EA309964CA92637F2B514A81FB53A4F4F5C30", // v0.9.6 PC r3273853
    "A2B280012B2B9D75E24332BD07116ECFECAF78A2DA3CD5D285C597BE9E27D927", // v0.9.6 PC r3283940
    "B27435AFF43E0400D18D3CD8C62E64113380CF4BE34BB8DB71CE3D191D0E42C6", // v0.9.11 PC r3330236
    "7B7737B26585B21C23A98A2BA91F814645E9CDC2E92D3B84DC4D9F22E216C885",
    "FBA892CE223602AC9586A964E08B8AD2514D2C4DD05829C94A69C67AB25EFE7A",
    "3A7EB524E2BC62346D3F24B0BFEF1D27F678E92FD81E835F5E84046873E1A9F9",
    "09F25F0D525500D301F711D9983CC08674657ABEC37D6573868ADB695A700F29",
    "9F96E50999CF2123FC4A2B0EF69B8D8D9DEA1FF6FEBD13A9DD427E7EABD03906",
    "5E2ED0820B94F957ECF3E36D00C2533AB909198E9C71FFE987EEC45B9569B038",
    "EACD769E511B78C62349DF4207F367F14CC5CC8EFB46D4C3E0B0E4676B36F9C9",
    "F1612CD29A413069873CE27345B6392963DFF67F5D732DEB419C972AD19C14AB",
    "A4644FDB858E5A632E6CE9ACDEA95145CEF9DBE26F6C0594E39B5C3322D83ACE",
    "9A8D3F0D71DD641AD87961E8492EE15DE7A3F85C4F38667F60D6619405FEB788",
    "42836F57AF4108FE70876D30D949F994285D59F5D562B70A1073D1D54E086FD4",
    "3E2CB7F01BD0845430B6028D94281B525467D86EE91D5E4FD4629BBD3C3293E7",
    "5A827FE210A00D3B7433170BE3D79C7B0183D89126D3CC4087C9FE29DFFE9386",
    "5614A1A833933E85338D94C7EDE00697BA8E21BEB0F5C656D8627237D5905FA7",
    "A7DD3E1F55D1A30BC89A2C3622EBDAADDADDD9380A41221BFB1E3DAEB3BCAAA6",
    "6A5A78390199B01D7EBCC77B779A9F00FCD1C169F0FCAD7A794E0E029365C219",
    "185E914C93A0C5B64C67B6DADB5DAD34C4054D7AE32C80F38FDC03687E5C87A8",
    "F59846D24169FEAF0CC7640AF8B04B72F350B9DF99A874E685FFA3104D778C1C",
];
pub const STATIC_UI_KNOWN_ID_SHAS: &[&str] = &[
    "E1E6E9A015DCC4E70994D81E8F2FE3ED8437805F58F61455A470991FADC05772", // v0.8.x PC r3219598
    "502196E9F8BA4946EF0E0611EA50136482C103D712D218E674F8B015F9CE7DA9", // v0.9.0 PC r3219598
    "6A64B6FCEAA1C42264F966A1870F4A36E8B1044D93EF1DFDCA046F0617E7FE5F", // v0.9.0 PC r3273853
    "5A6B51F93E398EB3B01FF68D52FA6C122B8D70852342FAC47B5095FAFFA18483", // v0.9.1 PC r3219598
    "DE9E6053428625B8CC78E4C126EB8BDDB41A4B5E5D895FD7FE14C5A37CE59336", // v0.9.1 PC r3273853
    "B72C958952825CD1429AF61A18976EBD996E6084DEE6CC6059F68EED4A860B8B", // v0.9.3 PC r3219598
    "9F609EA2D2EAF5E4FA23CA6DBA09FE6E98A6213B3D0FB46D20CAD7C39E46C9B5", // v0.9.3 PC r3273853
    "A1B5C9F6D960590720C90DECB9BF92778AEFFB0660C11BCBEA5DE4AF105DE809", // v0.9.6 PC r3219598
    "F4F36748DD9522EFA2A08F34871B472A92690F6EE676929BCF59021CD0428C51", // v0.9.6 PC r3273853
    "B96BCCBCC7ED583EFECD463814B36D646DF19EFF79D93A070040B10664E3B988", // v0.9.6 PC r3283940
    "758C903C0AB610699ACBC06E50CBD9F846C3DBF36C4CEAF2E11CCA9D8B8DB996", // v0.9.11 PC r3330236
    "51C86C751CAD68A72D947D22FC3EC119EA9ECFC1861E6B6A80EE652EEE67762E",
    "3C0F06CA70EFC6368FB234A2A811E4D71659D48FE953C895F93A4C49F024FF5E",
    "6F07626252900181C1A5AB903DDB5593486DA0B6EE528AD885AF1995A0F07D60",
    "90168B56F1E31001DDB2FB713F9133BD8E3AA78FA1A2290E1F27D45F03F09E74",
    "2178D3E42E945D793962C33BCC4704B66C689D076610CBF4CE6F7241D8772867",
    "32E0BF10D3B9F60752D7F4845E8704CE8436DFA74F0B95E2A8A32E49C169C962",
    "8236B45C0359C35A73B16ED3E21FE8462F9096C5D919EA208620EBC6D5769EEB",
    "9317DF5E66D17C79D8AE9D2C53BFB416FFC1E8AD89B0981D3D4C21A4AE18D1F7",
    "1173988359C45F28F6A497E056AD581A5A6073DF4950638EB3368D851FB1723B",
    "44B8B69C02A59D841BA2DB08839F4DBA2C0DE4F98AB51151D16D2D9B2637E99C",
    "FEC7987016DD8196C684903A4C200BE3D20403904A190E7FD4E6A5115536C5A5",
    "425C8FAC55BEE29A5904F301991ABB86F8815141B39A46510F0E86561FD1B629",
    "5454CBFA44A541E784B8BCA319776737226DD3F9224339212038812CD0690C8B",
    "E15260F1ED96ACE2351C323C7582D3389B223DA1EF7B07E577D851069F4886B4",
    "9A3CF99D6A7E71233D93D9101CA856FE6572C2F7DC51729622CB076C0D9182ED",
    "6D9192632180B3EFE55DE6B84CBB8A986382EE75231B0917F9D80C91896281CE",
    "EA164F338BC054C5B2B0D01EEDF6700C9746421D2AE4DD9200476B3C83CBEA61",
    "24A4D3BC96E68E235119FFDFA7AAC7D79B3608076B42E5A4B8BE808234467A5B",
];
pub const ANDROID_VSTRING_KNOWN_EN_SHAS: &[&str] = &[
    "0739151C287863A4CD45150CC85DE3DDFDD3A7587FB159437F3F5FEED513A4E5", // v0.8.x Android r3219596
    "3216E4E2A56F2BC36EAA2FFF79B203C854FA834A93A97C2CA218B40E909FF5F1", // v0.9.0 Android r3219596
    "2124FBF99624837DD6C36F0712EDB573ACFDE62DAC304FEF87678E6B91EDE1FF", // v0.9.1 Android r3219596
    "08DC13585E76D90C11784B3B5F17E5A829FC353FFADE19A744FF9936477EBBBF", // v0.9.2 Android r3219596
    "358A1F81F987304C8A9BB8E862F26045BFD779B160F7ED4D28CACDBEBE2EC15E", // v0.9.3 Android r3219596
    "D7C4AE04E783F8CFA2B0B107909C47156962AF0DD74EEBF49B6FFA09C08D8567", // v0.9.6 Android r3219596
    "B639DB478212ACC79B6E7579C3BA141C45915AA218E8695ACAAEA6B8CA6C8A9A",
    "C7BA69B58C8A73199206063D964915B56F5087DFC5D9A541E789B4F3DCA9CDF1",
    "4809DA593BBFAD31E12A64E5C3C71BE99E80969711EE360BF6EAFDF25D03E333",
    "1AFF1872071AFCBFC7227EE3EEE3D560FCC3485D18A20098C7905C234F27BDA6",
    "1CC6E46001BCE958C5B0724222D8C9108767DFF76E2A7BC20B768B9EB45906A1",
    "EB8FCF3F97648B3CC6050F12F5FFD74DBD6DC18D6EF321AE14B2F941892DDC2B",
];
pub const ANDROID_VSTRING_KNOWN_ID_SHAS: &[&str] = &[
    "BD9A20B6BE6F9228E12F435F72374386F8C15D270E30B442927401A2EB36A0AF", // v0.8.x Android r3219596
    "EBC5EE0155910A58D3B62AB978A886CCD1BA4FA68F4CE929B7763E32454531DE", // v0.9.0 Android r3219596
    "43DA80F93DACA269313BCBF0B6D14BC3685F25AE479806419DFF848E24AD7150", // v0.9.1 Android r3219596
    "42B324F18C05D8F4DFEFCA605F82D082526CB54C1F621BE77991CD3F13EE305D", // v0.9.2 Android r3219596
    "94C10742827E93879306B767055BE1B7D0B9F53DC8AEE18C32D049097EE374A7", // v0.9.3 Android r3219596
    "F33894F409FF32A77B05E1FC63248BB062BD7DF9ED4E7F043EBEC3934105D6A2", // v0.9.6 Android r3219596
    "EAC658DCE2B7351F51BB66B17B8515F3BA1D12C05FDAE00A38503870EEC20B86",
    "2B901BE438DB6544B7512FD0A9DE05CF5964981D3281284ABEF457B3F3532FB2",
    "7E503A86784511DCB01C010BF49EE9E92E27F37A3D377F408C6EF68E6D5B47B1",
    "BDBD9A71341F51D43988C2D4F766FA2002C80F4E67238C5BB4B4F49E07C45F43",
    "AA948ECB6AE3058AF4F82318400B1F7264EC6F91D764AF541177103810C07CEB",
    "680984DAC4115FD51D3C89793E0208D43F243FCD5DFECDD187737D4188CC6441",
];
pub const ANDROID_STATIC_UI_KNOWN_EN_SHAS: &[&str] = &[
    "2A4428AE21009DB19621A123B1A2561ED1F83A685B4C9160B94BA74CD50E8DAC", // v0.9.0 Android r3219596
    "EB18599A3513CDF558F4716E0B70DEA233CAC9076D50BA6EFEB0D7958C87F01B", // v0.9.1 Android r3219596
    "93A6E529D3773A08D98F40678F540C3D83B927E924295F8D75C24AF1A9CCEA6F", // v0.9.3 Android r3219596
    "B4587626188FDE1B839F89FE411308EC9E71937609C5B8F0C34BDB13BAA8376B", // v0.9.6 Android r3219596
    "4EC2300B0D176D8E6EBCCF23806D871BC75BBF39F328897167254342B6FC4574",
    "4A4E85671D441EC3B5E14CB00E884D262AA3CA82521BF0683733598901DF0F2D",
    "8954980DA96DC7B0B5A7D8627421ABF82006A578B0DBDBC8CA150CABB6137855",
    "BE85B502979F71AB01903F482CC4BDC4A0AC8B463D938C3FD8E4FA1E0276C147",
];
pub const ANDROID_STATIC_UI_KNOWN_ID_SHAS: &[&str] = &[
    "0017773EB20E5B56D3E02179A9F94A6FBC862B48CFD9FF7CF443CCAE9E6A64B2", // v0.8.x Android r3219596
    "60F0B86F98FCA84D46AE1AD7531510320812972D5371F80FC358860B660BC308", // v0.9.0 Android r3219596
    "10939AD972515B9A6DF118AC5D7ADA99BBA7F0C0FBF54FCAE79698987B7EE59B", // v0.9.1 Android r3219596
    "505D56196E49B08C9B1FC79A40D06BC42655C21EA3BAF1DC48645C2A4C674C2E", // v0.9.3 Android r3219596
    "05907CE278D5546221B821FEDC1757BFAC1BE07FBD2BACE8B28EB857B920AEA3", // v0.9.6 Android r3219596
    "2FC6B4F3D1B0808DC0E66FAD4DAA489E5EEB49CE121EDAD41DE3ED926CB160E9",
    "2943C08C937AA39E0AD7B563EF57EA9475583A6EF205E75A2D29AA1301CC801A",
    "5A04DF8F40E641EEAA4524F0A34F682643BEF1952F88B4C6604D1C1131005CE1",
    "2B06F066253DCBD29ED9D54FDD2C98183C3FEF82C879F11E3D5DEDBC51005F94",
];

pub const STATIC_PKG_ORIG_SHA: &str = "C7C80B98B263F161583A2AB52A5B7039636ACBABCAC8C365F9F37224D11BC4B3";
pub const RESOURCES_ORIG_SHA: &str = "DF93CE7192D6A46B33350204349E66A45E410124E3057224AD1A17E6F24B115B";

pub const STATIC_PKG_EN_SHA: &str = "7FEB394BD2FEAC1F8FC862A1254CD954EDC1D49544DE285D3E6D9C914755F33E";
pub const RESOURCES_EN_SHA: &str = "4ECE1EBFEF6207DA1CA0B44E65440AADA04FEDE9D7B679748EED5CDB309E0715";
pub const RESOURCES_KNOWN_EN_SHAS: &[&str] = &[
    RESOURCES_EN_SHA,
    "C95E1A2C5C5977E105022B49266D3E2E32173A0E1F4E75BD807C7A93A9299883",
];

pub const STATIC_PKG_ID_SHA: &str = "3EBE582B61D995108E1DA1F333D102B6218A5C9D33E03C931CB7EEEE585DC1FC";
pub const RESOURCES_ID_SHA: &str = "85FADFAAC9708C845803FA438C5C2AA634A798FAE48405C9FC40953B4A7772A2";

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BundlePatchState {
    pub file_name: String,
    pub sub_offset: usize,
    pub lang: String,        // "patched_en" | "patched_id" | "patched_custom" | "original"
    pub custom_code: String,
    pub orig_sha: String,
    pub patched_sha: String,
    pub matched_count: usize,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PatchStateFile {
    pub schema: u32,
    pub font_mode: String, // "default" | "barlow"
    pub ui_images_mode: bool,
    pub vstring: BundlePatchState,
    pub static_ui: BundlePatchState,
    pub static_pkg: BundlePatchState,
    pub resources: BundlePatchState,
    pub font_bundles: Vec<BundlePatchState>,
    pub ui_image_bundles: Vec<BundlePatchState>,
}

pub fn load_patch_state(bak_dir: &Path) -> PatchStateFile {
    let p = bak_dir.join("_ruza_state.json");
    let Ok(txt) = fs::read_to_string(&p) else {
        return PatchStateFile { schema: 1, ..Default::default() };
    };
    serde_json::from_str::<PatchStateFile>(&txt).unwrap_or(PatchStateFile { schema: 1, ..Default::default() })
}

pub fn save_patch_state(bak_dir: &Path, state: &PatchStateFile) {
    let _ = fs::create_dir_all(bak_dir);
    let mut s = state.clone();
    s.schema = 1;
    if let Ok(txt) = serde_json::to_string_pretty(&s) {
        let _ = fs::write(bak_dir.join("_ruza_state.json"), txt);
    }
}

pub fn state_tag_for(lang: PatchLang, custom: Option<&CustomPack>) -> String {
    if custom.is_some() {
        "patched_custom".to_string()
    } else {
        match lang {
            PatchLang::En => "patched_en".to_string(),
            PatchLang::Id => "patched_id".to_string(),
        }
    }
}

pub fn sha_in_list(sha: &str, list: &[&str]) -> bool {
    list.iter().any(|h| !h.is_empty() && sha.eq_ignore_ascii_case(h))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PatchLang {
    En,
    Id,
}

impl PatchLang {
    pub fn from_opt(s: Option<&str>) -> Self {
        match s.map(|v| v.to_ascii_lowercase()).as_deref() {
            Some("id") => PatchLang::Id,
            _ => PatchLang::En,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PatchLang::En => "English (EN)",
            PatchLang::Id => "Bahasa Indonesia (ID)",
        }
    }

    pub fn short_code(self) -> &'static str {
        match self {
            PatchLang::En => "EN",
            PatchLang::Id => "ID",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomBase {
    En,
    Id,
    Jp,
}

impl CustomBase {
    pub fn from_str_opt(s: Option<&str>) -> Self {
        match s.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
            Some("id") => CustomBase::Id,
            Some("jp") | Some("none") | Some("orig") | Some("original") => CustomBase::Jp,
            _ => CustomBase::En,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            CustomBase::En => "en",
            CustomBase::Id => "id",
            CustomBase::Jp => "jp",
        }
    }
}

#[derive(Clone, Serialize)]
pub struct CustomPackMeta {
    pub path: String,
    pub file_name: String,
    pub name: String,
    pub code: String,
    pub author: String,
    pub base: String, // "en" | "id" | "jp"
    pub vstring_count: usize,
    pub static_ui_count: usize,
    pub builtin_count: usize,
    pub total_count: usize,
}

#[derive(Clone)]
pub struct CustomPack {
    pub meta: CustomPackMeta,
    pub base: CustomBase,
    pub vstring: HashMap<usize, Vec<u8>>,
    pub static_ui: HashMap<String, String>,
    pub builtin: HashMap<String, String>,
}

fn is_static_ui_key(k: &str) -> bool {
    let mut parts = k.split('+');
    let Some(hex_part) = parts.next() else {
        return false;
    };
    if hex_part.len() != 8 || !hex_part.bytes().all(|b| b.is_ascii_hexdigit()) {
        return false;
    }
    match parts.next() {
        None => true,
        Some(suf) => parts.next().is_none() && !suf.is_empty() && suf.bytes().all(|b| b.is_ascii_digit()),
    }
}

fn sanitize_pack_code(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(8)
        .collect();
    if cleaned.is_empty() {
        "CUSTOM".to_string()
    } else {
        cleaned.to_ascii_uppercase()
    }
}

pub fn parse_custom_pack_str(raw: &str, source_path: &str, file_name: &str) -> Result<CustomPack, String> {
    let cleaned_raw = raw.strip_prefix('\u{FEFF}').unwrap_or(raw);
    let root: serde_json::Value = serde_json::from_str(cleaned_raw)
        .map_err(|e| format!("Invalid custom pack JSON: {}", e))?;
    let obj = root
        .as_object()
        .ok_or_else(|| "Custom pack JSON root must be an object { ... }.".to_string())?;

    let default_name = Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("Custom Pack")
        .to_string();

    let meta_obj = obj.get("meta").and_then(|v| v.as_object());
    let name = meta_obj
        .and_then(|m| m.get("name").and_then(|v| v.as_str()))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(default_name);
    let code = sanitize_pack_code(
        meta_obj
            .and_then(|m| m.get("code").and_then(|v| v.as_str()))
            .unwrap_or("CUSTOM"),
    );
    let author = meta_obj
        .and_then(|m| m.get("author").and_then(|v| v.as_str()))
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let base = CustomBase::from_str_opt(
        meta_obj.and_then(|m| m.get("base").and_then(|v| v.as_str())),
    );

    let mut vstring: HashMap<usize, Vec<u8>> = HashMap::new();
    let mut static_ui: HashMap<String, String> = HashMap::new();
    let mut builtin: HashMap<String, String> = HashMap::new();

    let has_structured = obj.get("vstring").and_then(|v| v.as_object()).is_some()
        || obj.get("static_ui").and_then(|v| v.as_object()).is_some()
        || obj.get("builtin").and_then(|v| v.as_object()).is_some();

    if has_structured {
        if let Some(vs_obj) = obj.get("vstring").and_then(|v| v.as_object()) {
            for (k, val) in vs_obj {
                if k.starts_with('_') {
                    continue;
                }
                let Some(s) = val.as_str() else {
                    return Err(format!("Custom pack vstring[\"{}\"] must be a string.", k));
                };
                let id = k
                    .parse::<usize>()
                    .map_err(|_| format!("Custom pack vstring key \"{}\" must be a numeric ID.", k))?;
                vstring.insert(id, s.as_bytes().to_vec());
            }
        }
        if let Some(ui_obj) = obj.get("static_ui").and_then(|v| v.as_object()) {
            for (k, val) in ui_obj {
                if k.starts_with('_') {
                    continue;
                }
                let Some(s) = val.as_str() else {
                    return Err(format!("Custom pack static_ui[\"{}\"] must be a string.", k));
                };
                static_ui.insert(k.clone(), s.to_string());
            }
        }
        if let Some(bi_obj) = obj.get("builtin").and_then(|v| v.as_object()) {
            for (k, val) in bi_obj {
                if k.starts_with('_') {
                    continue;
                }
                let Some(s) = val.as_str() else {
                    return Err(format!("Custom pack builtin[\"{}\"] must be a string.", k));
                };
                builtin.insert(k.clone(), s.to_string());
            }
        }
    } else {
        // Raw dictionary drop-in (e.g. direct copy/edit of patches/full-en-3219598.json or static-ui-en-3219598.json)
        for (k, val) in obj {
            if k == "meta" || k.starts_with('_') {
                continue;
            }
            let Some(s) = val.as_str() else {
                continue;
            };
            if is_static_ui_key(k) {
                static_ui.insert(k.clone(), s.to_string());
            } else if !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) {
                if let Ok(id) = k.parse::<usize>() {
                    vstring.insert(id, s.as_bytes().to_vec());
                }
            } else {
                builtin.insert(k.clone(), s.to_string());
            }
        }
    }

    let total_count = vstring.len() + static_ui.len() + builtin.len();
    if total_count == 0 {
        return Err(
            "Custom pack contains 0 translation entries. Add entries under \"vstring\", \"static_ui\", or \"builtin\" (or provide a flat ID->text JSON dictionary)."
                .to_string(),
        );
    }

    let meta = CustomPackMeta {
        path: source_path.to_string(),
        file_name: file_name.to_string(),
        name,
        code,
        author,
        base: base.as_str().to_string(),
        vstring_count: vstring.len(),
        static_ui_count: static_ui.len(),
        builtin_count: builtin.len(),
        total_count,
    };

    Ok(CustomPack {
        meta,
        base,
        vstring,
        static_ui,
        builtin,
    })
}

pub fn load_custom_pack(path: &Path) -> Result<CustomPack, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("Failed reading custom pack {:?}: {}", path, e))?;
    let fname = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("custom-pack.json");
    parse_custom_pack_str(&raw, &path.to_string_lossy(), fname)
}

pub const CUSTOM_PACK_TEMPLATE_JSON: &str = r#"{
  "_comment": "Ruza-Lang Bring-Your-Own Language Pack Template (PC & Android). Set meta.base to 'en', 'id', or 'jp' (untranslated keys inherit from base). Keys starting with '_' are ignored.",
  "meta": {
    "name": "My Custom Language",
    "code": "CUSTOM",
    "author": "YourName",
    "base": "en"
  },
  "vstring": {
    "_hint": "Canonical PC VStringPool numeric IDs (auto-remapped for Android!)",
    "1504449": "Equip",
    "1562150": "Skills",
    "1496956": "Guard",
    "1510370": "Perfect Dodge",
    "1510372": "Dodge Counter",
    "1510387": "Parry Window",
    "1526899": "Perfect Guard: Counter"
  },
  "static_ui": {
    "_hint": "Static UI KeyConfig prefab labels (works on both PC & Android)",
    "15DC305A": "Equip",
    "4C4E41E1": "Upgrade",
    "5A304CCA": "Compare",
    "106FC6A7": "Ascend",
    "2F7A37CE": "Party",
    "4EFE9AA0": "Bag",
    "5F411223": "Back",
    "38CF16F2": "Confirm",
    "3186527E": "Cancel"
  },
  "builtin": {
    "_hint": "PC startup & updater messages (optional, ignored on Android)",
    "alert_title": "Alert",
    "confirm": "Confirm",
    "cancel": "Cancel",
    "retry": "Retry",
    "quit": "Quit",
    "initializing": "Initializing…",
    "checking_update": "Checking update…"
  }
}
"#;

pub fn export_custom_pack_template(dst: &Path) -> Result<(), String> {
    fs::write(dst, CUSTOM_PACK_TEMPLATE_JSON)
        .map_err(|e| format!("Failed writing template to {:?}: {}", dst, e))
}

#[derive(Clone, Serialize)]
pub struct ProcessInfo {
    pub name: String,
    pub pid: u32,
}

#[derive(Clone, Serialize)]
pub struct TargetStatus {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub rel_path: String,
    pub backup_name: String,
    pub string_count: usize,
    pub state: String, // "patched_en" | "patched_id" | "original" | "modified" | "missing"
    pub has_backup: bool,
    pub sha256: String,
}

#[derive(Clone, Serialize)]
pub struct ClientVersionInfo {
    pub detected_version: String,
    pub expected_version: String,
    pub detected_res_rev: String,
    pub expected_res_rev: String,
    pub detected_build_guid: String,
    pub expected_build_guid: String,
    pub status: String, // "synced" | "mismatch"
    pub reasons: Vec<String>,
}

#[derive(Clone, Copy)]
pub enum LogLevel {
    Info,
    Ok,
    Warn,
    Error,
    Diff,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Info => "info",
            LogLevel::Ok => "ok",
            LogLevel::Warn => "warn",
            LogLevel::Error => "err",
            LogLevel::Diff => "diff",
        }
    }
}

pub fn find_running_game_processes() -> Vec<ProcessInfo> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let watched = ["azurpromiliajp.exe", "azupro_jp_gamelauncher.exe"];
    let mut out = Vec::new();
    for (pid, proc_) in sys.processes() {
        let name = proc_.name().to_string_lossy().to_string();
        let lower = name.to_ascii_lowercase();
        if watched.iter().any(|w| lower == *w) {
            out.push(ProcessInfo {
                name,
                pid: pid.as_u32(),
            });
        }
    }
    out
}

pub fn is_valid_game_folder(dir: &Path) -> bool {
    dir.join("AzurPromiliaJP.exe").is_file() && dir.join("AzurPromiliaJP_Data").is_dir()
}

pub fn auto_detect_game_folder() -> String {
    let mut candidates: Vec<PathBuf> = vec![
        PathBuf::from(r"E:\Program Files (x86)\YostarGames\AZUPRO_JP"),
        PathBuf::from(r"C:\Program Files (x86)\YostarGames\AZUPRO_JP"),
        PathBuf::from(r"D:\Program Files (x86)\YostarGames\AZUPRO_JP"),
        PathBuf::from(r"F:\Program Files (x86)\YostarGames\AZUPRO_JP"),
        PathBuf::from(r"C:\YostarGames\AZUPRO_JP"),
        PathBuf::from(r"D:\YostarGames\AZUPRO_JP"),
        PathBuf::from(r"E:\YostarGames\AZUPRO_JP"),
        PathBuf::from(r"D:\Games\AZUPRO_JP"),
        PathBuf::from(r"E:\Games\AZUPRO_JP"),
    ];
    for drive in b'C'..=b'Z' {
        let root = format!("{}:\\", drive as char);
        if Path::new(&root).exists() {
            candidates.push(PathBuf::from(&root).join(r"Program Files (x86)\YostarGames\AZUPRO_JP"));
            candidates.push(PathBuf::from(&root).join(r"Program Files\YostarGames\AZUPRO_JP"));
            candidates.push(PathBuf::from(&root).join(r"YostarGames\AZUPRO_JP"));
        }
    }
    for c in candidates {
        if is_valid_game_folder(&c) {
            return c.to_string_lossy().to_string();
        }
    }
    String::new()
}

#[allow(dead_code)]
fn sha_matches(sha: &str, expected: &str) -> bool {
    !expected.is_empty() && sha.eq_ignore_ascii_case(expected)
}

fn read_client_version(game_dir: &Path) -> String {
    // 1. Primary: game-launcher-config.json ("version": "1.0.2")
    let cfg = game_dir.join("game-launcher-config.json");
    if let Ok(text) = fs::read_to_string(&cfg) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(v) = val.get("version").and_then(|x| x.as_str()) {
                let trimmed = v.trim();
                if !trimmed.is_empty() {
                    return trimmed.to_string();
                }
            }
        }
    }
    // 2. Fallback: header of manifest.json (read only first 1 KB)
    let man = game_dir.join("manifest.json");
    if let Ok(mut f) = fs::File::open(&man) {
        use std::io::Read;
        let mut buf = [0u8; 1024];
        if let Ok(n) = f.read(&mut buf) {
            let head = String::from_utf8_lossy(&buf[..n]);
            if let Some(idx) = head.find("\"version\"") {
                let rest = &head[idx + 9..];
                if let Some(colon) = rest.find(':') {
                    let after = rest[colon + 1..].trim_start();
                    if let Some(stripped) = after.strip_prefix('"') {
                        if let Some(endq) = stripped.find('"') {
                            let v = stripped[..endq].trim();
                            if !v.is_empty() {
                                return v.to_string();
                            }
                        }
                    }
                }
            }
        }
    }
    String::new()
}

fn read_res_revision(game_dir: &Path) -> String {
    let dirs = [
        game_dir.join(r"AzurPromiliaJP_Data\.res\raw_base_package\ManifestFiles"),
        game_dir.join(r"AzurPromiliaJP_Data\.res\default_package\ManifestFiles"),
    ];
    let mut best_num: Option<u64> = None;
    let mut best_str = String::new();
    for d in dirs {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let Some(stem) = name.strip_suffix(".bytes") else { continue };
            if !stem.contains("_package_") {
                continue;
            }
            if let Some(rev) = stem.rsplit('_').next() {
                if !rev.is_empty() && rev.bytes().all(|b| b.is_ascii_digit()) {
                    if let Ok(num) = rev.parse::<u64>() {
                        if best_num.map(|b| num > b).unwrap_or(true) {
                            best_num = Some(num);
                            best_str = rev.to_string();
                        }
                    }
                }
            }
        }
    }
    best_str
}

fn read_build_guid(game_dir: &Path) -> String {
    let boot = game_dir.join(r"AzurPromiliaJP_Data\boot.config");
    if let Ok(text) = fs::read_to_string(&boot) {
        for line in text.lines() {
            if let Some(v) = line.trim().strip_prefix("build-guid=") {
                let g = v.trim();
                if !g.is_empty() {
                    return g.to_string();
                }
            }
        }
    }
    String::new()
}

pub fn detect_client_version(game_dir: &Path, targets: &[TargetStatus]) -> ClientVersionInfo {
    let detected_version = read_client_version(game_dir);
    let detected_res_rev = read_res_revision(game_dir);
    let detected_build_guid = read_build_guid(game_dir);

    let mut reasons = Vec::new();
    if !detected_version.is_empty() && detected_version != EXPECTED_CLIENT_VERSION {
        reasons.push(format!(
            "Client version {} != {}",
            detected_version, EXPECTED_CLIENT_VERSION
        ));
    }
    if !detected_build_guid.is_empty()
        && !detected_build_guid.eq_ignore_ascii_case(EXPECTED_BUILD_GUID)
    {
        reasons.push(format!(
            "Build GUID {}... differs from verified build",
            &detected_build_guid[..8.min(detected_build_guid.len())]
        ));
    }

    let missing_core = targets
        .iter()
        .filter(|t| (t.id == "vstring" || t.id == "static_ui") && t.state == "missing")
        .count();
    let missing_cnt = targets.iter().filter(|t| t.state == "missing").count();
    let modified_cnt = targets
        .iter()
        .filter(|t| t.state == "modified" && !t.has_backup)
        .count();

    // Hotfix-proof Smart Version Sync: if both core bundles (VStringPool + Static UI) were
    // dynamically discovered & validated, resource hotfix revisions (e.g. r3219598 / r3273853 / r3300000+)
    // stay Synced automatically without false mismatch popups!
    if missing_core > 0 && !detected_res_rev.is_empty() && detected_res_rev != EXPECTED_RES_REVISION {
        reasons.push(format!(
            "Resource revision r{} != r{}",
            detected_res_rev, EXPECTED_RES_REVISION
        ));
    }
    if modified_cnt > 0 {
        reasons.push(format!(
            "{} package file(s) differ from verified SHA-256 hashes",
            modified_cnt
        ));
    }
    if missing_cnt > 0 {
        reasons.push(format!("{} package file(s) missing", missing_cnt));
    }

    let status = if reasons.is_empty() {
        "synced".to_string()
    } else {
        "mismatch".to_string()
    };

    ClientVersionInfo {
        detected_version,
        expected_version: EXPECTED_CLIENT_VERSION.to_string(),
        detected_res_rev,
        expected_res_rev: EXPECTED_RES_REVISION.to_string(),
        detected_build_guid,
        expected_build_guid: EXPECTED_BUILD_GUID.to_string(),
        status,
        reasons,
    }
}

pub struct DiscoveredVString {
    pub file_name: String,
    pub rel_path: String,
    pub full_path: PathBuf,
    pub entry_count: usize,
}

pub struct DiscoveredStaticUi {
    pub file_name: String,
    pub rel_path: String,
    pub full_path: PathBuf,
    pub sub_offset: usize,
    pub sub_size: usize,
}

fn file_mtime_secs(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn probe_vstring_file(path: &Path) -> Option<usize> {
    let meta = fs::metadata(path).ok()?;
    let fsize = meta.len() as usize;
    if fsize < 50_000_000 {
        return None;
    }
    let mut f = File::open(path).ok()?;
    f.seek(SeekFrom::Start(4120)).ok()?;
    let mut h1 = [0u8; 24];
    f.read_exact(&mut h1).ok()?;
    xor_mmap_in_place(&mut h1, 4120, EMBED_MMAP_KEY);
    let hash_bytes = read_u32_le(&h1, 0) as usize;
    let hash_start = read_u32_le(&h1, 4) as usize;
    if hash_start != 4120 {
        return None;
    }
    let str_sec_off = 4120usize.checked_add(hash_bytes)?;
    if str_sec_off + 20 > fsize {
        return None;
    }
    f.seek(SeekFrom::Start(str_sec_off as u64)).ok()?;
    let mut sh = [0u8; 20];
    f.read_exact(&mut sh).ok()?;
    xor_mmap_in_place(&mut sh, str_sec_off, EMBED_MMAP_KEY);
    let count = read_u32_le(&sh, 16) as usize;
    if count < 500_000 || str_sec_off + 20 + count.saturating_mul(4) >= fsize {
        return None;
    }
    Some(count)
}

pub fn discover_pc_vstring(game_dir: &Path) -> Option<DiscoveredVString> {
    let dir = game_dir.join(RAW_BUNDLE_REL_DIR);
    let rd = fs::read_dir(&dir).ok()?;
    let mut best: Option<(usize, u64, String, PathBuf)> = None;
    for ent in rd.flatten() {
        let path = ent.path();
        if !path.is_file() {
            continue;
        }
        let fname = ent.file_name().to_string_lossy().to_string();
        if !fname.ends_with(".r") {
            continue;
        }
        let Some(cnt) = probe_vstring_file(&path) else {
            continue;
        };
        let mt = file_mtime_secs(&path);
        let better = match &best {
            None => true,
            Some((bc, bm, _, _)) => cnt > *bc || (cnt == *bc && mt > *bm),
        };
        if better {
            best = Some((cnt, mt, fname, path));
        }
    }
    let (entry_count, _, file_name, full_path) = best?;
    let rel_path = format!(r"{}\{}", RAW_BUNDLE_REL_DIR, file_name);
    Some(DiscoveredVString {
        file_name,
        rel_path,
        full_path,
        entry_count,
    })
}

pub fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

pub fn find_static_ui_subbundle_in_bytes(buf: &[u8]) -> Option<(usize, usize)> {
    const MAGIC: &[u8; 8] = b"UnityFS\0";
    if buf.len() < 128 {
        return None;
    }
    let mut fallback_candidates: Vec<usize> = Vec::new();
    let mut pos = 0usize;
    while pos + 8 <= buf.len() {
        let Some(rel) = find_bytes(&buf[pos..], MAGIC) else {
            break;
        };
        let off = pos + rel;
        pos = off + 8;
        if let Ok(bundle) = UnityCnBundle::parse(buf, off) {
            if bundle.dirs.len() == 1 && bundle.dirs[0].name == STATIC_UI_CAB_NAME {
                return Some((off, bundle.fsize));
            }
            if bundle.dirs.len() == 1
                && bundle.fsize >= 30_000
                && bundle.fsize <= 500_000
                && bundle.dirs[0].size >= 80_000
                && bundle.dirs[0].size <= 450_000
            {
                fallback_candidates.push(off);
            }
        }
    }
    // Fallback if a future major client changes the Unity CAB hash: verify ast_staticTextKeyConfig inside decrypted SF
    for off in fallback_candidates {
        if let Ok(bundle) = UnityCnBundle::parse(buf, off) {
            if let Ok(sf) = bundle.read_all() {
                if find_bytes(&sf, b"ast_staticTextKeyConfig").is_some() {
                    return Some((off, bundle.fsize));
                }
            }
        }
    }
    None
}

pub fn is_static_ui_subbundle_jp(buf: &[u8], sub_offset: usize) -> bool {
    let Ok(bundle) = UnityCnBundle::parse(buf, sub_offset) else {
        return true;
    };
    let Ok(sf) = bundle.read_all() else {
        return true;
    };
    let s = String::from_utf8_lossy(&sf);
    let mut cjk = 0usize;
    for ch in s.chars() {
        if ('\u{3040}'..='\u{30ff}').contains(&ch) || ('\u{4e00}'..='\u{9fff}').contains(&ch) {
            cjk += 1;
            if cjk >= 500 {
                return true;
            }
        }
    }
    false
}

fn repair_delta_carried_static_ui_backup<L>(
    bak_dir: &Path,
    bak_path: &Path,
    disc: &DiscoveredStaticUi,
    prev_state: &BundlePatchState,
    log: &mut L,
) -> Result<Option<String>, String>
where
    L: FnMut(&str, LogLevel),
{
    if !bak_path.is_file() {
        return Ok(None);
    }
    let mut bak_buf = fs::read(bak_path).map_err(|e| format!("Read Static UI backup failed: {}", e))?;
    if is_static_ui_subbundle_jp(&bak_buf, disc.sub_offset) {
        return Ok(None);
    }
    // Delta-updater carried over an already-patched Static UI sub-bundle into a new container!
    // Recover the clean original JP sub-bundle from an earlier .r.original backup in _ENPatchBackup.
    let mut cands: Vec<PathBuf> = Vec::new();
    if !prev_state.file_name.is_empty() && prev_state.file_name != disc.file_name {
        cands.push(bak_dir.join(format!("{}.original", prev_state.file_name)));
    }
    for &known in KNOWN_PC_STATIC_UI_NAMES {
        if known != disc.file_name {
            cands.push(bak_dir.join(format!("{}.original", known)));
        }
    }
    if let Ok(rd) = fs::read_dir(bak_dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.is_file() && p != bak_path {
                let n = ent.file_name().to_string_lossy().to_string();
                if n.ends_with(".r.original") && !cands.contains(&p) {
                    cands.push(p);
                }
            }
        }
    }
    for cand in cands {
        if !cand.is_file() {
            continue;
        }
        let Ok(cbuf) = fs::read(&cand) else { continue };
        let Some((c_off, c_sz)) = find_static_ui_subbundle_in_bytes(&cbuf) else { continue };
        if c_sz != disc.sub_size || !is_static_ui_subbundle_jp(&cbuf, c_off) {
            continue;
        }
        if disc.sub_offset + disc.sub_size > bak_buf.len() || c_off + c_sz > cbuf.len() {
            continue;
        }
        bak_buf[disc.sub_offset..disc.sub_offset + disc.sub_size]
            .copy_from_slice(&cbuf[c_off..c_off + c_sz]);
        let tmp = bak_dir.join(format!("{}.repair.tmp", disc.file_name));
        fs::write(&tmp, &bak_buf).map_err(|e| format!("Write repaired Static UI backup failed: {}", e))?;
        fs::rename(&tmp, bak_path).map_err(|e| format!("Replace repaired Static UI backup failed: {}", e))?;
        let new_orig_sha = sha256_bytes(&bak_buf);
        log(
            &format!(
                "  Delta-update safeguard: restored genuine JP Static UI sub-bundle into {}.original from {} (Rollback JP preserved).",
                disc.file_name,
                cand.file_name().unwrap_or_default().to_string_lossy()
            ),
            LogLevel::Ok,
        );
        return Ok(Some(new_orig_sha));
    }
    Ok(None)
}

pub fn discover_pc_static_ui(game_dir: &Path, cached_name: Option<&str>) -> Option<DiscoveredStaticUi> {
    let dir = game_dir.join(DEFAULT_BUNDLE_REL_DIR);
    if !dir.is_dir() {
        return None;
    }
    let mut checked = std::collections::HashSet::new();

    // Tier 1: cached filename from _ruza_state.json + known filenames (< 5ms)
    let mut fast_names: Vec<String> = Vec::new();
    if let Some(c) = cached_name {
        if !c.is_empty() {
            fast_names.push(c.to_string());
        }
    }
    for &k in KNOWN_PC_STATIC_UI_NAMES {
        fast_names.push(k.to_string());
    }
    for fname in fast_names {
        if !checked.insert(fname.clone()) {
            continue;
        }
        let p = dir.join(&fname);
        if !p.is_file() {
            continue;
        }
        if let Ok(buf) = fs::read(&p) {
            if let Some((sub_offset, sub_size)) = find_static_ui_subbundle_in_bytes(&buf) {
                return Some(DiscoveredStaticUi {
                    rel_path: format!(r"{}\{}", DEFAULT_BUNDLE_REL_DIR, fname),
                    file_name: fname,
                    full_path: p,
                    sub_offset,
                    sub_size,
                });
            }
        }
    }

    // Tier 2/3: scan default_package/BundleFiles/*.r (3-10 MB newest-first, then remaining 100 KB-30 MB)
    let Ok(rd) = fs::read_dir(&dir) else {
        return None;
    };
    let mut cands: Vec<(bool, u64, String, PathBuf)> = Vec::new();
    for ent in rd.flatten() {
        let p = ent.path();
        if !p.is_file() {
            continue;
        }
        let fname = ent.file_name().to_string_lossy().to_string();
        if !fname.ends_with(".r") || checked.contains(&fname) {
            continue;
        }
        let Ok(meta) = fs::metadata(&p) else { continue };
        let sz = meta.len();
        if !(100_000..=30_000_000).contains(&sz) {
            continue;
        }
        let in_sweet_spot = (2_500_000..=10_000_000).contains(&sz);
        let mt = file_mtime_secs(&p);
        cands.push((!in_sweet_spot, u64::MAX - mt, fname, p));
    }
    cands.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    for (_, _, fname, p) in cands {
        if let Ok(buf) = fs::read(&p) {
            if let Some((sub_offset, sub_size)) = find_static_ui_subbundle_in_bytes(&buf) {
                return Some(DiscoveredStaticUi {
                    rel_path: format!(r"{}\{}", DEFAULT_BUNDLE_REL_DIR, fname),
                    file_name: fname,
                    full_path: p,
                    sub_offset,
                    sub_size,
                });
            }
        }
    }
    None
}

pub fn classify_bundle_state(
    file_name: &str,
    cur_sha: &str,
    bak_path: &Path,
    state_entry: &BundlePatchState,
    known_orig: &[&str],
    known_en: &[&str],
    known_id: &[&str],
    is_dynamic_bundle: bool,
) -> String {
    if state_entry.file_name == file_name
        && !state_entry.patched_sha.is_empty()
        && cur_sha.eq_ignore_ascii_case(&state_entry.patched_sha)
        && !state_entry.lang.is_empty()
    {
        return state_entry.lang.clone();
    }
    if sha_in_list(cur_sha, known_id) {
        return "patched_id".into();
    }
    if sha_in_list(cur_sha, known_en) {
        return "patched_en".into();
    }
    if sha_in_list(cur_sha, known_orig) {
        return "original".into();
    }
    if state_entry.file_name == file_name
        && !state_entry.orig_sha.is_empty()
        && cur_sha.eq_ignore_ascii_case(&state_entry.orig_sha)
    {
        return "original".into();
    }
    if bak_path.is_file() {
        if let Ok(bak_sha) = sha256_file(bak_path) {
            if cur_sha.eq_ignore_ascii_case(&bak_sha) {
                return "original".into();
            }
        }
        return "modified".into();
    }
    // Newly discovered hotfix bundle (no backup saved yet for this filename, and doesn't match any known patched SHA)
    if is_dynamic_bundle {
        "original".into()
    } else {
        "modified".into()
    }
}

pub fn scan_game_folder<F>(game_dir: &Path, mut log: F) -> Vec<TargetStatus>
where
    F: FnMut(&str, LogLevel),
{
    let bak_dir = game_dir.join("_ENPatchBackup");
    let state_file = load_patch_state(&bak_dir);

    let disc_vs = discover_pc_vstring(game_dir);
    let cached_ui = if state_file.static_ui.file_name.is_empty() {
        None
    } else {
        Some(state_file.static_ui.file_name.as_str())
    };
    let disc_ui = discover_pc_static_ui(game_dir, cached_ui);

    let mut out = Vec::with_capacity(4);

    // 1. VStringPool (dynamically discovered!)
    match disc_vs {
        Some(vs) => {
            let bak_name = format!("{}.original", vs.file_name);
            let bak = bak_dir.join(&bak_name);
            let has_backup = bak.is_file();
            let sha = sha256_file(&vs.full_path).unwrap_or_default();
            let state = classify_bundle_state(
                &vs.file_name,
                &sha,
                &bak,
                &state_file.vstring,
                VSTRING_ORIG_SHAS,
                VSTRING_KNOWN_EN_SHAS,
                VSTRING_KNOWN_ID_SHAS,
                true,
            );
            let disp_cnt = if state_file.vstring.file_name == vs.file_name && state_file.vstring.matched_count > 0 {
                state_file.vstring.matched_count
            } else {
                VSTRING_STRINGS
            };
            let lvl = if state.starts_with("patched_") { LogLevel::Ok } else { LogLevel::Info };
            let state_lbl = match state.as_str() {
                "patched_en" => "ENGLISH",
                "patched_id" => "INDONESIAN",
                "patched_custom" => "CUSTOM",
                "original" => "ORIGINAL JP",
                _ => "MODIFIED",
            };
            log(
                &format!(
                    "  [{}] VStringPool [{}] ({} strings, pool={}, backup={})",
                    state_lbl,
                    vs.file_name,
                    disp_cnt,
                    vs.entry_count,
                    if has_backup { "YES" } else { "NO" }
                ),
                lvl,
            );
            out.push(TargetStatus {
                id: "vstring".into(),
                name: "VStringPool".into(),
                subtitle: "Story, Quests, Skills, Kibo, Settings".into(),
                rel_path: vs.rel_path,
                backup_name: bak_name,
                string_count: disp_cnt,
                state,
                has_backup,
                sha256: sha,
            });
        }
        None => {
            log("  [MISSING] VStringPool (raw_base_package/BundleFiles/*.r)", LogLevel::Warn);
            out.push(TargetStatus {
                id: "vstring".into(),
                name: "VStringPool".into(),
                subtitle: "Story, Quests, Skills, Kibo, Settings".into(),
                rel_path: RAW_BUNDLE_REL_DIR.into(),
                backup_name: String::new(),
                string_count: VSTRING_STRINGS,
                state: "missing".into(),
                has_backup: false,
                sha256: String::new(),
            });
        }
    }

    // 2. Static UI KeyConfig (dynamically discovered!)
    match disc_ui {
        Some(ui) => {
            let bak_name = format!("{}.original", ui.file_name);
            let bak = bak_dir.join(&bak_name);
            let has_backup = bak.is_file();
            let sha = sha256_file(&ui.full_path).unwrap_or_default();
            let mut state = classify_bundle_state(
                &ui.file_name,
                &sha,
                &bak,
                &state_file.static_ui,
                STATIC_UI_ORIG_SHAS,
                STATIC_UI_KNOWN_EN_SHAS,
                STATIC_UI_KNOWN_ID_SHAS,
                true,
            );
            if state == "original"
                && state_file.ui_images_mode
                && state_file.static_ui.lang.starts_with("patched_")
                && state_file.ui_image_bundles.iter().any(|b| {
                    b.file_name == ui.file_name && !b.patched_sha.is_empty() && b.patched_sha.eq_ignore_ascii_case(&sha)
                })
            {
                state = state_file.static_ui.lang.clone();
            }
            if state == "original" {
                if let Ok(ui_buf) = fs::read(&ui.full_path) {
                    if !is_static_ui_subbundle_jp(&ui_buf, ui.sub_offset) {
                        state = if state_file.static_ui.lang.starts_with("patched_") {
                            state_file.static_ui.lang.clone()
                        } else {
                            "modified".into()
                        };
                    }
                }
            }
            let lvl = if state.starts_with("patched_") { LogLevel::Ok } else { LogLevel::Info };
            let state_lbl = match state.as_str() {
                "patched_en" => "ENGLISH",
                "patched_id" => "INDONESIAN",
                "patched_custom" => "CUSTOM",
                "original" => "ORIGINAL JP",
                _ => "MODIFIED",
            };
            log(
                &format!(
                    "  [{}] Static UI KeyConfig [{}] ({} strings, sub={}B, backup={})",
                    state_lbl,
                    ui.file_name,
                    STATIC_UI_STRINGS,
                    ui.sub_size,
                    if has_backup { "YES" } else { "NO" }
                ),
                lvl,
            );
            out.push(TargetStatus {
                id: "static_ui".into(),
                name: "Static UI KeyConfig".into(),
                subtitle: "Prefab Buttons, Headers, Notices".into(),
                rel_path: ui.rel_path,
                backup_name: bak_name,
                string_count: STATIC_UI_STRINGS,
                state,
                has_backup,
                sha256: sha,
            });
        }
        None => {
            log("  [MISSING] Static UI KeyConfig (default_package/BundleFiles/*.r)", LogLevel::Warn);
            out.push(TargetStatus {
                id: "static_ui".into(),
                name: "Static UI KeyConfig".into(),
                subtitle: "Prefab Buttons, Headers, Notices".into(),
                rel_path: DEFAULT_BUNDLE_REL_DIR.into(),
                backup_name: String::new(),
                string_count: STATIC_UI_STRINGS,
                state: "missing".into(),
                has_backup: false,
                sha256: String::new(),
            });
        }
    }

    // 3 & 4. StaticPackage CSV & Resources Assets
    let fixed_specs: [(&str, &str, &str, &str, &str, usize, &str, &[&str], &str, &BundlePatchState); 2] = [
        (
            "static_pkg",
            "StaticPackage CSV",
            "Boot & Updater Messages",
            STATIC_PKG_REL,
            "6pq4a7hlp7zidu91dvvww.r.original",
            STATIC_PKG_STRINGS,
            STATIC_PKG_ORIG_SHA,
            &[STATIC_PKG_EN_SHA][..],
            STATIC_PKG_ID_SHA,
            &state_file.static_pkg,
        ),
        (
            "resources",
            "Resources Assets",
            "Fallback Startup & SDK",
            RESOURCES_REL,
            "resources.assets.original",
            RESOURCES_STRINGS,
            RESOURCES_ORIG_SHA,
            RESOURCES_KNOWN_EN_SHAS,
            RESOURCES_ID_SHA,
            &state_file.resources,
        ),
    ];

    for (id, name, sub, rel, bak_name, count, orig_sha, en_shas, id_sha, st_entry) in fixed_specs {
        let full = game_dir.join(rel);
        let bak = bak_dir.join(bak_name);
        let has_backup = bak.is_file();
        let fname = full.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        if !full.is_file() {
            log(&format!("  [MISSING] {}", rel), LogLevel::Warn);
            out.push(TargetStatus {
                id: id.into(),
                name: name.into(),
                subtitle: sub.into(),
                rel_path: rel.into(),
                backup_name: bak_name.into(),
                string_count: count,
                state: "missing".into(),
                has_backup,
                sha256: String::new(),
            });
            continue;
        }
        let sha = sha256_file(&full).unwrap_or_default();
        let state = classify_bundle_state(
            &fname,
            &sha,
            &bak,
            st_entry,
            &[orig_sha],
            en_shas,
            &[id_sha],
            false,
        );
        let lvl = if state.starts_with("patched_") { LogLevel::Ok } else { LogLevel::Info };
        let state_lbl = match state.as_str() {
            "patched_en" => "ENGLISH",
            "patched_id" => "INDONESIAN",
            "patched_custom" => "CUSTOM",
            "original" => "ORIGINAL JP",
            "modified" => "MODIFIED",
            _ => "MISSING",
        };
        log(
            &format!(
                "  [{}] {} ({} strings, backup={})",
                state_lbl,
                name,
                count,
                if has_backup { "YES" } else { "NO" }
            ),
            lvl,
        );
        out.push(TargetStatus {
            id: id.into(),
            name: name.into(),
            subtitle: sub.into(),
            rel_path: rel.into(),
            backup_name: bak_name.into(),
            string_count: count,
            state,
            has_backup,
            sha256: sha,
        });
    }
    out
}

fn is_known_patched_sha(
    file_name: &str,
    cur_sha: &str,
    state_entry: &BundlePatchState,
    known_en: &[&str],
    known_id: &[&str],
) -> bool {
    sha_in_list(cur_sha, known_en)
        || sha_in_list(cur_sha, known_id)
        || (state_entry.file_name == file_name
            && !state_entry.patched_sha.is_empty()
            && cur_sha.eq_ignore_ascii_case(&state_entry.patched_sha))
}

fn ensure_backup_v2<F>(
    target: &Path,
    bak: &Path,
    file_name: &str,
    state_entry: &BundlePatchState,
    known_en: &[&str],
    known_id: &[&str],
    log: &mut F,
) -> Result<String, String>
where
    F: FnMut(&str, LogLevel),
{
    let cur_sha = sha256_file(target)?;
    let known_patched = is_known_patched_sha(file_name, &cur_sha, state_entry, known_en, known_id);
    if bak.is_file() {
        let tgt_len = fs::metadata(target).map(|m| m.len()).ok();
        let bak_len = fs::metadata(bak).map(|m| m.len()).ok();
        if tgt_len == bak_len || known_patched {
            return if state_entry.file_name == file_name
                && !state_entry.orig_sha.is_empty()
                && tgt_len == bak_len
            {
                Ok(state_entry.orig_sha.clone())
            } else {
                sha256_file(bak)
            };
        }
        fs::copy(target, bak).map_err(|e| format!("Backup refresh failed: {}", e))?;
        log(
            &format!(
                "  Client updated {} — refreshed original JP backup (SHA256={}...)",
                file_name,
                &cur_sha[..12.min(cur_sha.len())]
            ),
            LogLevel::Ok,
        );
        return Ok(cur_sha);
    }
    if known_patched {
        log(
            "  Target is already patched; skipping backup overwrite so original backup is never polluted.",
            LogLevel::Warn,
        );
        return Ok(String::new());
    }
    if let Some(parent) = bak.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Create backup dir failed: {}", e))?;
    }
    fs::copy(target, bak).map_err(|e| format!("Backup copy failed: {}", e))?;
    log(
        &format!(
            "  Saved verified original backup: {} (SHA256={}...)",
            bak.file_name().unwrap().to_string_lossy(),
            &cur_sha[..12.min(cur_sha.len())]
        ),
        LogLevel::Ok,
    );
    Ok(cur_sha)
}

fn check_no_backup_switch_guard_v2(
    target: &Path,
    bak: &Path,
    file_name: &str,
    lang: PatchLang,
    custom: Option<&CustomPack>,
    state_entry: &BundlePatchState,
    known_en: &[&str],
    known_id: &[&str],
) -> Result<bool, String> {
    if bak.is_file() {
        return Ok(false);
    }
    let cur = sha256_file(target)?;
    let st_match = state_entry.file_name == file_name
        && !state_entry.patched_sha.is_empty()
        && cur.eq_ignore_ascii_case(&state_entry.patched_sha);
    let is_en = sha_in_list(&cur, known_en) || (st_match && state_entry.lang == "patched_en");
    let is_id = sha_in_list(&cur, known_id) || (st_match && state_entry.lang == "patched_id");
    let is_custom = st_match && state_entry.lang == "patched_custom";
    if custom.is_some() {
        if is_en || is_id || is_custom {
            return Err(
                "Target is already patched and _ENPatchBackup is missing. Restore Original JP files before applying a Custom Language Pack."
                    .into(),
            );
        }
        return Ok(false);
    }
    if is_custom {
        return Err(
            "Target is currently patched with a Custom Language Pack and _ENPatchBackup is missing. Restore Original JP files first."
                .into(),
        );
    }
    match lang {
        PatchLang::En if is_en && st_match => Ok(true),
        PatchLang::Id if is_id && st_match => Ok(true),
        PatchLang::En if is_en || is_id => Err(
            "Target is already patched by an earlier version and _ENPatchBackup is missing. Restore Original JP files before updating/switching."
                .into(),
        ),
        PatchLang::Id if is_en || is_id => Err(
            "Target is already patched by an earlier version and _ENPatchBackup is missing. Restore Original JP files before updating/switching."
                .into(),
        ),
        _ => Ok(false),
    }
}

fn write_exclusive_verified(target: &Path, new_bytes: &[u8], backup_for_rollback: &Path) -> Result<(), String> {
    let prev_bytes = if backup_for_rollback.is_file() {
        fs::read(backup_for_rollback).map_err(|e| format!("Read rollback backup failed: {}", e))?
    } else {
        fs::read(target).map_err(|e| format!("Read current target failed: {}", e))?
    };

    // Exclusive open (share_mode = 0 => no concurrent readers/writers)
    let mut f = OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(target)
        .map_err(|e| format!("Exclusive open {:?} failed (is the game open?): {}", target, e))?;

    let cur_len = f.metadata().map_err(|e| format!("Stat failed: {}", e))?.len() as usize;
    if cur_len != new_bytes.len() {
        return Err(format!(
            "Target size mismatch ({} != {})",
            cur_len,
            new_bytes.len()
        ));
    }

    let write_res = (|| -> Result<(), String> {
        f.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        f.write_all(new_bytes).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = f.seek(SeekFrom::Start(0));
        let _ = f.write_all(&prev_bytes);
        let _ = f.sync_all();
        return Err(format!("Write failed (auto-rolled back safely): {}", err));
    }
    Ok(())
}

fn load_rzv2_vstring(gz: &[u8]) -> Result<(HashMap<(u64, u32), Vec<u8>>, HashMap<usize, (u64, u32)>), String> {
    let raw = gunzip(gz)?;
    if raw.len() < 8 || &raw[0..4] != b"RZV2" {
        return Err("Corrupt RZV2 VStringPool payload header".into());
    }
    let count = read_u32_le(&raw, 4) as usize;
    let mut by_hash = HashMap::with_capacity(count);
    let mut pc_id_to_jp = HashMap::with_capacity(count);
    let mut p = 8usize;
    for _ in 0..count {
        if p + 20 > raw.len() {
            return Err("Truncated RZV2 record header".into());
        }
        let pc_id = read_u32_le(&raw, p) as usize;
        let jp_hash = u64::from_le_bytes([
            raw[p + 4], raw[p + 5], raw[p + 6], raw[p + 7],
            raw[p + 8], raw[p + 9], raw[p + 10], raw[p + 11],
        ]);
        let jp_len = read_u32_le(&raw, p + 12);
        let tr_len = read_u32_le(&raw, p + 16) as usize;
        p += 20;
        if p + tr_len > raw.len() {
            return Err("Truncated RZV2 record payload".into());
        }
        let key = (jp_hash, jp_len);
        by_hash.insert(key, raw[p..p + tr_len].to_vec());
        pc_id_to_jp.insert(pc_id, key);
        p += tr_len;
    }
    Ok((by_hash, pc_id_to_jp))
}

pub fn build_vstring_lookup(
    lang: PatchLang,
    custom: Option<&CustomPack>,
    allow_direct_ids: bool,
) -> Result<(HashMap<(u64, u32), Vec<u8>>, HashMap<usize, Vec<u8>>), String> {
    let (mut by_hash, pc_id_to_jp) = match custom {
        Some(c) => match c.base {
            CustomBase::En => load_rzv2_vstring(EMBED_VSTRING_EN_GZ)?,
            CustomBase::Id => load_rzv2_vstring(EMBED_VSTRING_ID_GZ)?,
            CustomBase::Jp => {
                let (_, id_map) = load_rzv2_vstring(EMBED_VSTRING_EN_GZ)?;
                (HashMap::with_capacity(c.vstring.len()), id_map)
            }
        },
        None => match lang {
            PatchLang::En => load_rzv2_vstring(EMBED_VSTRING_EN_GZ)?,
            PatchLang::Id => load_rzv2_vstring(EMBED_VSTRING_ID_GZ)?,
        },
    };
    let mut direct_overrides: HashMap<usize, Vec<u8>> = HashMap::new();
    if let Some(c) = custom {
        for (&pc_id, bytes) in &c.vstring {
            if let Some(&fp) = pc_id_to_jp.get(&pc_id) {
                by_hash.insert(fp, bytes.clone());
            } else if allow_direct_ids {
                direct_overrides.insert(pc_id, bytes.clone());
            }
        }
    }
    Ok((by_hash, direct_overrides))
}

fn load_string_dict(gz: &[u8]) -> Result<HashMap<String, String>, String> {
    let raw = gunzip(gz)?;
    let count = read_u32_le(&raw, 0) as usize;
    let mut map = HashMap::with_capacity(count);
    let mut p = 4usize;
    for _ in 0..count {
        let klen = (raw[p] as usize) | ((raw[p + 1] as usize) << 8);
        p += 2;
        let k = String::from_utf8_lossy(&raw[p..p + klen]).into_owned();
        p += klen;
        let vlen = read_u32_le(&raw, p) as usize;
        p += 4;
        let v = String::from_utf8_lossy(&raw[p..p + vlen]).into_owned();
        p += vlen;
        map.insert(k, v);
    }
    Ok(map)
}

fn ensure_no_running_game_processes(action: &str) -> Result<(), String> {
    let procs = find_running_game_processes();
    if !procs.is_empty() {
        let s = procs
            .iter()
            .map(|p| format!("{} (PID {})", p.name, p.pid))
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!("Blocked: {} is currently running. Close it before {}!", s, action));
    }
    Ok(())
}

pub fn apply_patch<L, P>(
    game_dir: &Path,
    lang: PatchLang,
    custom: Option<&CustomPack>,
    font_mode: FontMode,
    ui_images: bool,
    log: L,
    on_progress: P,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, usize, &str),
{
    ensure_no_running_game_processes("patching")?;
    apply_patch_inner(game_dir, lang, custom, font_mode, ui_images, log, on_progress)
}

pub fn apply_patch_for_selftest<L, P>(
    game_dir: &Path,
    lang: PatchLang,
    custom: Option<&CustomPack>,
    log: L,
    on_progress: P,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, usize, &str),
{
    apply_patch_inner(game_dir, lang, custom, FontMode::Default, false, log, on_progress)
}

fn any_backed_file_differs<'a, I>(game_dir: &Path, bak_dir: &Path, pairs: I) -> bool
where
    I: IntoIterator<Item = (&'a str, &'a str)>,
{
    pairs.into_iter().any(|(rel, fname)| {
        let full = game_dir.join(rel);
        let bak = bak_dir.join(format!("{}.original", fname));
        if !full.is_file() || !bak.is_file() {
            return false;
        }
        let same_len = fs::metadata(&full).map(|m| m.len()).ok()
            == fs::metadata(&bak).map(|m| m.len()).ok();
        same_len && sha256_file(&full).ok() != sha256_file(&bak).ok()
    })
}

fn has_restorable_patch_state(
    game_dir: &Path,
    bak_dir: &Path,
    targets: &[TargetStatus],
    state_file: &PatchStateFile,
) -> bool {
    let target_patched = targets.iter().any(|t| {
        if !t.has_backup || t.state == "original" || t.backup_name.is_empty() {
            return false;
        }
        let full = game_dir.join(&t.rel_path);
        let bak = bak_dir.join(&t.backup_name);
        let full_len = fs::metadata(&full).map(|m| m.len()).ok();
        let bak_len = fs::metadata(&bak).map(|m| m.len()).ok();
        full_len.is_some() && full_len == bak_len
    });
    let font_patched = state_file.font_mode == "barlow"
        || any_backed_file_differs(
            game_dir,
            bak_dir,
            PC_EXTRA_FONT_SPECS.iter().map(|&(rel, fname, _)| (rel, fname)),
        );
    let img_patched = state_file.ui_images_mode
        || !state_file.ui_image_bundles.is_empty()
        || any_backed_file_differs(game_dir, bak_dir, PC_UI_IMAGE_SPECS.iter().copied());
    target_patched || font_patched || img_patched
}

fn apply_patch_inner<L, P>(
    game_dir: &Path,
    lang: PatchLang,
    custom: Option<&CustomPack>,
    font_mode: FontMode,
    ui_images: bool,
    mut log: L,
    mut on_progress: P,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, usize, &str),
{
    let bak_dir = game_dir.join("_ENPatchBackup");
    fs::create_dir_all(&bak_dir).map_err(|e| format!("Failed creating backup dir: {}", e))?;
    let mut state_file = load_patch_state(&bak_dir);

    let active_label = match custom {
        Some(c) => format!("{} ({} · base={})", c.meta.name, c.meta.code, c.base.as_str().to_uppercase()),
        None => lang.label().to_string(),
    };
    let active_code = match custom {
        Some(c) => c.meta.code.as_str(),
        None => lang.short_code(),
    };

    let mut rewritten = 0usize;
    log(
        &format!("=== Starting {} Patch Installation ===", active_label),
        LogLevel::Info,
    );
    if let Some(c) = custom {
        log(
            &format!(
                "  Custom Pack: {} ({} vstring + {} static_ui + {} builtin overrides)",
                c.meta.file_name, c.meta.vstring_count, c.meta.static_ui_count, c.meta.builtin_count
            ),
            LogLevel::Info,
        );
    }
    let pre_targets = scan_game_folder(game_dir, |_, _| {});
    if has_restorable_patch_state(game_dir, &bak_dir, &pre_targets, &state_file) {
        log(
            "=== Pre-Install Rollback: Existing patch detected — restoring Original JP before reinstalling ===",
            LogLevel::Info,
        );
        on_progress(0, TOTAL_STRINGS, "Restoring Original JP before reinstalling...");
        restore_pc_bundles_to_original(
            game_dir,
            &bak_dir,
            &pre_targets,
            &mut state_file,
            true,
            &mut log,
            &mut |cur, tot, st| {
                let scaled = (cur * TOTAL_STRINGS) / tot.max(1) / 10;
                on_progress(scaled, TOTAL_STRINGS, st);
            },
        )?;
    }
    on_progress(0, TOTAL_STRINGS, &format!("Unpacking {} payloads...", active_code));

    // [1/4] VStringPool (universal hash-keyed, up to 76,180 strings)
    log(
        &format!("=== [1/4] Patching VStringPool ({}) ===", active_code),
        LogLevel::Info,
    );
    rewritten += patch_vstring_pool(
        game_dir,
        &bak_dir,
        &mut state_file,
        lang,
        custom,
        &mut log,
        &mut |delta, stage| on_progress(rewritten + delta, TOTAL_STRINGS, stage),
    )?;
    save_patch_state(&bak_dir, &state_file);

    // [2/4] Static UI KeyConfig (3,135 strings, dynamically discovered!)
    log(
        &format!("=== [2/4] Patching Static UI KeyConfig ({}) ===", active_code),
        LogLevel::Info,
    );
    rewritten += patch_static_ui(
        game_dir,
        &bak_dir,
        &mut state_file,
        lang,
        custom,
        &mut log,
        &mut |delta, stage| on_progress(rewritten + delta, TOTAL_STRINGS, stage),
    )?;
    save_patch_state(&bak_dir, &state_file);

    // [3/4] StaticPackage updatableBuiltInLangString (113 strings) + optional PC UI Font swap
    log(
        &format!(
            "=== [3/4] Patching Startup/Updater StaticPackage ({} · Font: {}) ===",
            active_code,
            font_mode.label()
        ),
        LogLevel::Info,
    );
    rewritten += patch_static_pkg(
        game_dir,
        &bak_dir,
        &mut state_file,
        lang,
        custom,
        font_mode,
        &mut log,
        &mut |delta, stage| on_progress(rewritten + delta, TOTAL_STRINGS, stage),
    )?;
    save_patch_state(&bak_dir, &state_file);

    // [4/4] resources.assets (358 strings)
    log(
        &format!("=== [4/4] Patching Startup/SDK Resources ({}) ===", active_code),
        LogLevel::Info,
    );
    rewritten += patch_resources_assets(
        game_dir,
        &bak_dir,
        &mut state_file,
        lang,
        custom,
        font_mode,
        &mut log,
        &mut |delta, stage| on_progress(rewritten + delta, TOTAL_STRINGS, stage),
    )?;
    save_patch_state(&bak_dir, &state_file);

    // [Font] Active In-Game PC UI Font Pack (default_package + sharedassets0)
    match font_mode {
        FontMode::Barlow => {
            log(
                "=== [Font] Applying Barlow Semi Condensed (Compact) to Active In-Game Fonts ===",
                LogLevel::Info,
            );
            on_progress(rewritten, TOTAL_STRINGS, "Applying Barlow Semi Condensed UI font...");
            apply_pc_extra_barlow_fonts(game_dir, &bak_dir, &mut state_file, &mut log)?;
            state_file.font_mode = "barlow".into();
            save_patch_state(&bak_dir, &state_file);
        }
        FontMode::Default => {
            restore_pc_extra_barlow_fonts(game_dir, &bak_dir, &mut state_file, &mut log)?;
            state_file.font_mode = "default".into();
            save_patch_state(&bak_dir, &state_file);
        }
    }

    if ui_images {
        let img_lang = match custom {
            Some(c) if c.base.as_str() == "id" => PatchLang::Id,
            Some(_) => PatchLang::En,
            None => lang,
        };
        let img_code = img_lang.short_code();
        log(
            &format!(
                "=== [UI Images · {} · PC Test] Applying Translated UI Images across {} Bundle Containers ===",
                img_code,
                PC_UI_IMAGE_SPECS.len()
            ),
            LogLevel::Info,
        );
        on_progress(
            rewritten,
            TOTAL_STRINGS,
            &format!("Applying Translated UI Images ({} · PC Test)...", img_code),
        );
        apply_pc_ui_images(game_dir, &bak_dir, img_lang, &mut state_file, &mut log)?;
        state_file.ui_images_mode = true;
        save_patch_state(&bak_dir, &state_file);
    } else {
        state_file.ui_images_mode = false;
        save_patch_state(&bak_dir, &state_file);
    }

    on_progress(
        rewritten,
        rewritten.max(TOTAL_STRINGS),
        &format!("All 4 targets verified 100% ({})!", active_code),
    );
    log(
        &format!(
            "=== COMPLETE [{}]! Rewritten & verified: {} strings ===",
            active_label,
            rewritten
        ),
        LogLevel::Ok,
    );
    Ok(rewritten)
}

pub fn patch_vstring_universal_bytes<L, P>(
    orig_buf: &[u8],
    lang: PatchLang,
    custom: Option<&CustomPack>,
    allow_direct_ids: bool,
    log: &mut L,
    on_sub: &mut P,
) -> Result<(Vec<u8>, usize), String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, &str),
{
    if orig_buf.len() < 4144 {
        return Err("VStringPool file too small".into());
    }
    let code = custom.map(|c| c.meta.code.as_str()).unwrap_or_else(|| lang.short_code());
    on_sub(0, &format!("Loading universal {} dictionary (RZV2)...", code));
    let (by_hash, direct_overrides) = build_vstring_lookup(lang, custom, allow_direct_ids)?;
    log(
        &format!(
            "  Loaded {} universal {} VStringPool hash entries.",
            by_hash.len() + direct_overrides.len(),
            code
        ),
        LogLevel::Info,
    );

    on_sub(0, "Decrypting VStringPool (MMap)...");
    let mut h1 = orig_buf[4120..4144].to_vec();
    xor_mmap_in_place(&mut h1, 4120, EMBED_MMAP_KEY);
    let hash_bytes = read_u32_le(&h1, 0) as usize;
    let hash_start = read_u32_le(&h1, 4) as usize;
    if hash_start != 4120 {
        return Err(format!("Unexpected VStringHashWR startPos: {}", hash_start));
    }

    let str_sec_off = 4120 + hash_bytes;
    if str_sec_off + 20 > orig_buf.len() {
        return Err("VStringPool string section offset out of bounds".into());
    }
    let mut str_buf = orig_buf[str_sec_off..].to_vec();
    xor_mmap_in_place(&mut str_buf, str_sec_off, EMBED_MMAP_KEY);
    let count = read_u32_le(&str_buf, 16) as usize;
    if 20 + count.saturating_mul(4) > str_buf.len() {
        return Err(format!("VStringPool offset table out of bounds (count={})", count));
    }
    log(&format!("  Decrypted VStringPool: {} total strings.", count), LogLevel::Info);

    // Universal content-hash scan across all pool strings (hotfix-proof & platform-agnostic!)
    on_sub(0, &format!("Matching {} strings by content hash...", code));
    let mut matched_ids: Vec<usize> = Vec::with_capacity(by_hash.len().min(count));
    let mut matched_map: HashMap<usize, Vec<u8>> = HashMap::with_capacity(by_hash.len().min(count));
    for id in 0..count {
        let o_abs = read_u32_le(&str_buf, 20 + id * 4) as usize;
        if o_abs < str_sec_off {
            return Err(format!("VStringPool offset underflow at #{}", id));
        }
        let o_rel = o_abs - str_sec_off;
        if o_rel + 4 > str_buf.len() {
            return Err(format!("VStringPool length header OOB at #{}", id));
        }
        let o_len_i = read_i32_le(&str_buf, o_rel);
        if o_len_i < 0 {
            continue;
        }
        let o_len = o_len_i as usize;
        if o_rel + 4 + o_len > str_buf.len() {
            return Err(format!("VStringPool string payload OOB at #{}", id));
        }
        if let Some(tr) = direct_overrides.get(&id) {
            matched_ids.push(id);
            matched_map.insert(id, tr.clone());
            continue;
        }
        let raw_bytes = &str_buf[o_rel + 4..o_rel + 4 + o_len];
        let h = fnv1a64(raw_bytes);
        if let Some(tr) = by_hash.get(&(h, o_len as u32)) {
            matched_ids.push(id);
            matched_map.insert(id, tr.clone());
        }
    }
    if matched_ids.is_empty() {
        return Err("No matching VStringPool entries found in this bundle.".into());
    }
    log(
        &format!("  Matched {} strings dynamically across pool (count={}).", matched_ids.len(), count),
        LogLevel::Info,
    );

    // Group matched IDs into contiguous repackable spans (MAX_GAP=4096 bridges non-JP gaps cleanly)
    const MAX_GAP: usize = 4096;
    const MIN_SPAN_LEN: usize = 2;
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut inplace_ids: Vec<usize> = Vec::new();
    let mut s = matched_ids[0];
    let mut e = matched_ids[0];
    for &id in &matched_ids[1..] {
        if id - e <= MAX_GAP {
            e = id;
        } else {
            if e - s + 1 >= MIN_SPAN_LEN {
                spans.push((s, e));
            } else {
                inplace_ids.push(s);
            }
            s = id;
            e = id;
        }
    }
    if e - s + 1 >= MIN_SPAN_LEN {
        spans.push((s, e));
    } else {
        inplace_ids.push(s);
    }

    let mut new_str_buf = str_buf.clone();
    let total_tr = matched_ids.len();
    let mut rewritten = 0usize;
    let mut slack_pools: Vec<(usize, usize)> = Vec::new();

    for (span_idx, (start, end)) in spans.iter().copied().enumerate() {
        let span_start_abs = read_u32_le(&str_buf, 20 + start * 4) as usize;
        let span_end_abs = if end + 1 < count {
            read_u32_le(&str_buf, 20 + (end + 1) * 4) as usize
        } else {
            orig_buf.len()
        };
        if span_end_abs < span_start_abs {
            return Err(format!("Non-monotonic span offsets [{}..{}]", start, end));
        }
        let capacity = span_end_abs - span_start_abs;
        let mut needed_bytes = 0usize;
        let mut span_matched_ids: Vec<usize> = Vec::new();
        for id in start..=end {
            if let Some(tr) = matched_map.get(&id) {
                needed_bytes += 4 + tr.len();
                span_matched_ids.push(id);
            } else {
                let o_abs = read_u32_le(&str_buf, 20 + id * 4) as usize;
                let o_rel = o_abs - str_sec_off;
                let o_len = read_i32_le(&str_buf, o_rel) as usize;
                needed_bytes += 4 + o_len;
            }
        }
        if needed_bytes > capacity {
            if span_matched_ids.len() <= 64 {
                inplace_ids.extend(span_matched_ids);
                continue;
            }
            return Err(format!(
                "Span #{} [{}..{}] overflowed by {} bytes",
                span_idx + 1,
                start,
                end,
                needed_bytes - capacity
            ));
        }

        let mut packed = Vec::with_capacity(capacity);
        let mut cursor = span_start_abs;

        for id in start..=end {
            let payload: &[u8] = if let Some(tr) = matched_map.get(&id) {
                rewritten += 1;
                if rewritten % 2500 == 0 {
                    on_sub(
                        rewritten,
                        &format!(
                            "Rewriting VStringPool [{} / span {}]: {} / {}",
                            code,
                            span_idx + 1,
                            rewritten,
                            total_tr
                        ),
                    );
                }
                tr.as_slice()
            } else {
                let o_abs = read_u32_le(&str_buf, 20 + id * 4) as usize;
                let o_rel = o_abs - str_sec_off;
                let o_len = read_i32_le(&str_buf, o_rel) as usize;
                &str_buf[o_rel + 4..o_rel + 4 + o_len]
            };
            write_u32_le(&mut new_str_buf, 20 + id * 4, cursor as u32);
            packed.extend_from_slice(&(payload.len() as i32).to_le_bytes());
            packed.extend_from_slice(payload);
            cursor += 4 + payload.len();
        }
        let used = cursor - span_start_abs;
        let dst_off = span_start_abs - str_sec_off;
        new_str_buf[dst_off..dst_off + used].copy_from_slice(&packed);
        if used < capacity {
            new_str_buf[dst_off + used..dst_off + capacity].fill(0);
            slack_pools.push((span_start_abs + used, span_end_abs));
        }
        log(
            &format!(
                "  Repacked span #{} [#{}..#{}]: {}/{} B (free slack {} B)",
                span_idx + 1,
                start,
                end,
                used,
                capacity,
                capacity - used
            ),
            LogLevel::Diff,
        );
    }

    inplace_ids.sort_unstable();
    let mut skipped_inplace = 0usize;
    let mut relocated_inplace = 0usize;
    for id in inplace_ids {
        let o_abs = read_u32_le(&str_buf, 20 + id * 4) as usize;
        let o_rel = o_abs - str_sec_off;
        let o_len = read_i32_le(&str_buf, o_rel) as usize;
        let payload = &matched_map[&id];
        if payload.len() > o_len {
            // Relocate isolated singleton (e.g. interned CN/JP string like 853401 "元素" -> "Elemental")
            // into free zero-padded tail slack from a repacked span!
            let need = 4 + payload.len();
            if let Some(pool) = slack_pools.iter_mut().find(|(s_abs, e_abs)| *e_abs - *s_abs >= need) {
                let dst_abs = pool.0;
                let dst_rel = dst_abs - str_sec_off;
                write_i32_le(&mut new_str_buf, dst_rel, payload.len() as i32);
                new_str_buf[dst_rel + 4..dst_rel + 4 + payload.len()].copy_from_slice(payload);
                write_u32_le(&mut new_str_buf, 20 + id * 4, dst_abs as u32);
                pool.0 += need;
                rewritten += 1;
                relocated_inplace += 1;
                continue;
            }
            // Gracefully skip if no slack space is available
            matched_map.remove(&id);
            skipped_inplace += 1;
            continue;
        }
        write_i32_le(&mut new_str_buf, o_rel, payload.len() as i32);
        new_str_buf[o_rel + 4..o_rel + 4 + payload.len()].copy_from_slice(payload);
        if payload.len() < o_len {
            new_str_buf[o_rel + 4 + payload.len()..o_rel + 4 + o_len].fill(0);
        }
        rewritten += 1;
    }
    if relocated_inplace > 0 {
        log(
            &format!("  Relocated {} isolated interned string(s) into repacked span slack.", relocated_inplace),
            LogLevel::Info,
        );
    }
    if skipped_inplace > 0 {
        log(
            &format!("  Skipped {} isolated singleton string(s) exceeding in-place byte length.", skipped_inplace),
            LogLevel::Warn,
        );
    }

    on_sub(rewritten, &format!("Re-encrypting & verifying {} VStringPool strings...", rewritten));
    let mut out_buf = orig_buf.to_vec();
    out_buf[str_sec_off..].copy_from_slice(&new_str_buf);
    xor_mmap_in_place(&mut out_buf[str_sec_off..], str_sec_off, EMBED_MMAP_KEY);

    // Round-trip verification
    let mut v_sec = out_buf[str_sec_off..].to_vec();
    xor_mmap_in_place(&mut v_sec, str_sec_off, EMBED_MMAP_KEY);
    for (&id, expected) in &matched_map {
        let a = read_u32_le(&v_sec, 20 + id * 4) as usize;
        let rel = a - str_sec_off;
        let l = read_i32_le(&v_sec, rel) as usize;
        if l != expected.len() || &v_sec[rel + 4..rel + 4 + l] != expected.as_slice() {
            return Err(format!("VStringPool round-trip mismatch on #{}", id));
        }
    }
    if out_buf.len() != orig_buf.len() {
        return Err(format!("VStringPool output size mismatch ({} != {})", out_buf.len(), orig_buf.len()));
    }
    Ok((out_buf, rewritten))
}

pub fn patch_android_vstring_bytes<L, P>(
    orig_buf: &[u8],
    lang: PatchLang,
    custom: Option<&CustomPack>,
    log: &mut L,
    on_sub: &mut P,
) -> Result<(Vec<u8>, usize), String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, &str),
{
    patch_vstring_universal_bytes(orig_buf, lang, custom, false, log, on_sub)
}

fn patch_vstring_pool<L, P>(
    game_dir: &Path,
    bak_dir: &Path,
    state_file: &mut PatchStateFile,
    lang: PatchLang,
    custom: Option<&CustomPack>,
    log: &mut L,
    on_sub: &mut P,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, &str),
{
    let disc = discover_pc_vstring(game_dir)
        .ok_or_else(|| "VStringPool bundle not found in raw_base_package\\BundleFiles\\".to_string())?;
    let target = &disc.full_path;
    let bak = bak_dir.join(format!("{}.original", disc.file_name));

    let orig_sha = ensure_backup_v2(
        target,
        &bak,
        &disc.file_name,
        &state_file.vstring,
        VSTRING_KNOWN_EN_SHAS,
        VSTRING_KNOWN_ID_SHAS,
        log,
    )?;
    if check_no_backup_switch_guard_v2(
        target,
        &bak,
        &disc.file_name,
        lang,
        custom,
        &state_file.vstring,
        VSTRING_KNOWN_EN_SHAS,
        VSTRING_KNOWN_ID_SHAS,
    )? {
        let cnt = state_file.vstring.matched_count.max(VSTRING_STRINGS);
        log(
            &format!("  VStringPool [{}] already matches {} ({} strings).", disc.file_name, lang.short_code(), cnt),
            LogLevel::Ok,
        );
        on_sub(cnt, "VStringPool already up-to-date");
        return Ok(cnt);
    }

    let src_path = if bak.is_file() { &bak } else { target };
    let code = custom.map(|c| c.meta.code.as_str()).unwrap_or_else(|| lang.short_code());
    let orig_buf = fs::read(src_path).map_err(|e| format!("Read VStringPool failed: {}", e))?;
    let (out_buf, rewritten) = patch_vstring_universal_bytes(&orig_buf, lang, custom, true, log, on_sub)?;

    write_exclusive_verified(target, &out_buf, &bak)?;
    let post_sha = sha256_file(target)?;
    state_file.vstring = BundlePatchState {
        file_name: disc.file_name.clone(),
        sub_offset: 0,
        lang: state_tag_for(lang, custom),
        custom_code: custom.map(|c| c.meta.code.clone()).unwrap_or_default(),
        orig_sha: if orig_sha.is_empty() { state_file.vstring.orig_sha.clone() } else { orig_sha },
        patched_sha: post_sha.clone(),
        matched_count: rewritten,
    };
    log(
        &format!(
            "  VStringPool [{} · {}] installed & verified! Rewritten={}, SHA256={}",
            disc.file_name,
            code,
            rewritten,
            post_sha
        ),
        LogLevel::Ok,
    );
    on_sub(rewritten, &format!("VStringPool verified ({} strings)", rewritten));
    Ok(rewritten)
}

#[inline]
fn align4(n: usize) -> usize {
    (n + 3) & !3
}

fn find_obj0_size_offset(sf: &[u8], data_off: usize, orig_mb_size: usize) -> Option<usize> {
    // Fast path: Unity 2022 standard ObjectInfo byteSize offset
    if 3220 + 4 <= data_off && read_u32_le(sf, 3220) as usize == orig_mb_size {
        return Some(3220);
    }
    // Dynamic scan inside ObjectInfo table (< data_off): byteStart == 0 (8 bytes) followed by byteSize == orig_mb_size
    let target_u32 = orig_mb_size as u32;
    let mut o = 8usize;
    while o + 4 <= data_off {
        if read_u32_le(sf, o) == target_u32 && sf[o - 8..o] == [0u8; 8] {
            return Some(o);
        }
        o += 4;
    }
    // Broader fallback: any 4-byte-aligned u32 match near end of header
    let mut o2 = data_off.saturating_sub(512) & !3;
    while o2 + 4 <= data_off {
        if read_u32_le(sf, o2) == target_u32 {
            return Some(o2);
        }
        o2 += 4;
    }
    None
}

pub fn patch_static_ui_bytes<L, P>(
    orig_buf: &[u8],
    sub_offset: usize,
    lang: PatchLang,
    custom: Option<&CustomPack>,
    _log: &mut L,
    on_sub: &mut P,
) -> Result<(Vec<u8>, usize), String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, &str),
{
    let mut tr_map = match custom {
        Some(c) => match c.base {
            CustomBase::En => load_string_dict(EMBED_STATIC_UI_EN_GZ)?,
            CustomBase::Id => load_string_dict(EMBED_STATIC_UI_ID_GZ)?,
            CustomBase::Jp => HashMap::with_capacity(c.static_ui.len()),
        },
        None => match lang {
            PatchLang::En => load_string_dict(EMBED_STATIC_UI_EN_GZ)?,
            PatchLang::Id => load_string_dict(EMBED_STATIC_UI_ID_GZ)?,
        },
    };
    if let Some(c) = custom {
        for (k, v) in &c.static_ui {
            tr_map.insert(k.clone(), v.clone());
        }
    }
    let code = custom.map(|c| c.meta.code.as_str()).unwrap_or_else(|| lang.short_code());
    on_sub(0, "Decrypting UnityCN ast_staticTextKeyConfig.asset...");
    let bundle = UnityCnBundle::parse(orig_buf, sub_offset)?;
    let sub_size = bundle.fsize;
    if sub_offset + sub_size > orig_buf.len() {
        return Err(format!(
            "Static UI sub-bundle out of range ({} + {} > {})",
            sub_offset,
            sub_size,
            orig_buf.len()
        ));
    }
    if bundle.blocks.is_empty() {
        return Err("Static UI sub-bundle has 0 blocks".into());
    }
    let orig_sf = bundle.read_all()?;

    // Locate ast_staticTextKeyConfig dynamically inside the decrypted SerializedFile
    const MARKER: &[u8] = b"ast_staticTextKeyConfig";
    let marker_pos = find_bytes(&orig_sf, MARKER)
        .ok_or("ast_staticTextKeyConfig marker not found in Static UI bundle")?;
    if marker_pos < 32 || read_i32_le(&orig_sf, marker_pos - 4) as usize != MARKER.len() {
        return Err("Unexpected ast_staticTextKeyConfig MonoBehaviour layout".into());
    }
    let mb_name_off = marker_pos - 4;
    let data_off = mb_name_off - 28;
    let name_end = mb_name_off + 4 + align4(MARKER.len());

    let mut cur = name_end;
    let lang_len = read_i32_le(&orig_sf, cur) as usize;
    cur += 4;
    let lang_tag = String::from_utf8_lossy(&orig_sf[cur..cur + lang_len]).into_owned();
    cur = align4(cur + lang_len);
    let pair_count = read_i32_le(&orig_sf, cur) as usize;
    cur += 4;

    let mut new_mb = Vec::with_capacity(orig_sf.len().saturating_sub(data_off));
    new_mb.extend_from_slice(&orig_sf[data_off..name_end]);
    let write_str = |dst: &mut Vec<u8>, s: &str| {
        let b = s.as_bytes();
        dst.extend_from_slice(&(b.len() as i32).to_le_bytes());
        dst.extend_from_slice(b);
        let pad = align4(b.len()) - b.len();
        for _ in 0..pad {
            dst.push(0);
        }
    };
    write_str(&mut new_mb, &lang_tag);
    new_mb.extend_from_slice(&(pair_count as i32).to_le_bytes());

    let mut replaced = 0usize;
    for _ in 0..pair_count {
        let kl = read_i32_le(&orig_sf, cur) as usize;
        cur += 4;
        let k = String::from_utf8_lossy(&orig_sf[cur..cur + kl]).into_owned();
        cur = align4(cur + kl);
        let vl = read_i32_le(&orig_sf, cur) as usize;
        cur += 4;
        let orig_v = String::from_utf8_lossy(&orig_sf[cur..cur + vl]).into_owned();
        cur = align4(cur + vl);

        let v = if let Some(tr) = tr_map.get(&k) {
            replaced += 1;
            if replaced % 400 == 0 {
                on_sub(
                    replaced,
                    &format!("Rewriting Static UI KeyConfig [{}]: {} / {}", code, replaced, STATIC_UI_STRINGS),
                );
            }
            tr.as_str()
        } else {
            orig_v.as_str()
        };
        write_str(&mut new_mb, &k);
        write_str(&mut new_mb, v);
    }

    let orig_mb_size = cur - data_off;
    let obj0_size_off = find_obj0_size_offset(&orig_sf, data_off, orig_mb_size)
        .ok_or_else(|| format!("Could not locate MonoBehaviour ObjectInfo size={} in Static UI SF", orig_mb_size))?;

    if new_mb.len() > orig_mb_size {
        return Err(format!("Rebuilt Static UI exceeds slot ({} > {})", new_mb.len(), orig_mb_size));
    }

    let mut new_sf = orig_sf.clone();
    new_sf[data_off..data_off + orig_mb_size].fill(0);
    new_sf[data_off..data_off + new_mb.len()].copy_from_slice(&new_mb);
    write_u32_le(&mut new_sf, obj0_size_off, new_mb.len() as u32);

    on_sub(replaced, "Compressing (LZ4HC exact) & UnityCN encrypting Static UI...");
    let total_budget = sub_size - bundle.data_start;
    let mut comp_blocks: Vec<Vec<u8>> = Vec::with_capacity(bundle.blocks.len());
    let mut sf_pos = 0usize;
    let mut used_comp = 0usize;
    let last_idx = bundle.blocks.len() - 1;
    for (idx, blk) in bundle.blocks.iter().enumerate() {
        let slice = &new_sf[sf_pos..sf_pos + blk.u_size];
        sf_pos += blk.u_size;
        let mut c = if idx < last_idx {
            lz4_compress(slice, 1024)
        } else {
            if used_comp >= total_budget {
                return Err(format!("Static UI compressed blocks exceeded budget ({} >= {})", used_comp, total_budget));
            }
            lz4_compress_exact(slice, total_budget - used_comp, 1024)?
        };
        if (blk.flags & 0x100) != 0 {
            bundle.cipher.encrypt_block_in_place(&mut c, idx);
        }
        used_comp += c.len();
        comp_blocks.push(c);
    }

    let mut new_bi_plain = Vec::with_capacity(128);
    new_bi_plain.extend_from_slice(&bundle.data_hash);
    new_bi_plain.extend_from_slice(&(bundle.blocks.len() as u32).to_be_bytes());
    for (blk, c) in bundle.blocks.iter().zip(comp_blocks.iter()) {
        new_bi_plain.extend_from_slice(&(blk.u_size as u32).to_be_bytes());
        new_bi_plain.extend_from_slice(&(c.len() as u32).to_be_bytes());
        new_bi_plain.extend_from_slice(&blk.flags.to_be_bytes());
    }
    new_bi_plain.extend_from_slice(&(bundle.dirs.len() as u32).to_be_bytes());
    for d in &bundle.dirs {
        new_bi_plain.extend_from_slice(&d.offset.to_be_bytes());
        new_bi_plain.extend_from_slice(&d.size.to_be_bytes());
        new_bi_plain.extend_from_slice(&d.flags.to_be_bytes());
        new_bi_plain.extend_from_slice(d.name.as_bytes());
        new_bi_plain.push(0);
    }
    let new_bi_comp = lz4_compress(&new_bi_plain, 256);
    if bundle.blocks_info_off + new_bi_comp.len() > bundle.data_start {
        return Err("Compressed blocksInfo overflowed data_start".into());
    }

    let mut new_sub = vec![0u8; sub_size];
    new_sub[..bundle.header_prefix.len()].copy_from_slice(&bundle.header_prefix);
    write_i64_be(&mut new_sub, bundle.fsize_off, sub_size as i64);
    write_u32_be(&mut new_sub, bundle.cinfo_off, new_bi_comp.len() as u32);
    write_u32_be(&mut new_sub, bundle.cinfo_off + 4, new_bi_plain.len() as u32);
    new_sub[bundle.blocks_info_off..bundle.blocks_info_off + new_bi_comp.len()].copy_from_slice(&new_bi_comp);
    let mut wp = bundle.data_start;
    for c in &comp_blocks {
        new_sub[wp..wp + c.len()].copy_from_slice(c);
        wp += c.len();
    }

    let mut out_buf = orig_buf.to_vec();
    out_buf[sub_offset..sub_offset + sub_size].copy_from_slice(&new_sub);

    // Round-trip verify decrypted SerializedFile
    let v_bundle = UnityCnBundle::parse(&out_buf, sub_offset)?;
    let v_sf = v_bundle.read_all()?;
    if v_sf != new_sf {
        return Err("Static UI round-trip verification failed".into());
    }
    Ok((out_buf, replaced))
}

fn patch_static_ui<L, P>(
    game_dir: &Path,
    bak_dir: &Path,
    state_file: &mut PatchStateFile,
    lang: PatchLang,
    custom: Option<&CustomPack>,
    log: &mut L,
    on_sub: &mut P,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, &str),
{
    let cached_ui = if state_file.static_ui.file_name.is_empty() {
        None
    } else {
        Some(state_file.static_ui.file_name.as_str())
    };
    let disc = discover_pc_static_ui(game_dir, cached_ui)
        .ok_or_else(|| "Static UI bundle not found in default_package\\BundleFiles\\".to_string())?;
    let target = &disc.full_path;
    let bak = bak_dir.join(format!("{}.original", disc.file_name));

    let mut orig_sha = ensure_backup_v2(
        target,
        &bak,
        &disc.file_name,
        &state_file.static_ui,
        STATIC_UI_KNOWN_EN_SHAS,
        STATIC_UI_KNOWN_ID_SHAS,
        log,
    )?;
    if let Some(repaired_sha) =
        repair_delta_carried_static_ui_backup(bak_dir, &bak, &disc, &state_file.static_ui, log)?
    {
        orig_sha = repaired_sha;
    }
    if check_no_backup_switch_guard_v2(
        target,
        &bak,
        &disc.file_name,
        lang,
        custom,
        &state_file.static_ui,
        STATIC_UI_KNOWN_EN_SHAS,
        STATIC_UI_KNOWN_ID_SHAS,
    )? {
        log(
            &format!("  Static UI KeyConfig [{}] already matches {} ({} strings).", disc.file_name, lang.short_code(), STATIC_UI_STRINGS),
            LogLevel::Ok,
        );
        on_sub(STATIC_UI_STRINGS, "Static UI already up-to-date");
        return Ok(STATIC_UI_STRINGS);
    }
    let src_path = if bak.is_file() { &bak } else { target };
    let code = custom.map(|c| c.meta.code.as_str()).unwrap_or_else(|| lang.short_code());
    let orig_buf = fs::read(src_path).map_err(|e| format!("Read Static UI failed: {}", e))?;
    let (out_buf, replaced) = patch_static_ui_bytes(&orig_buf, disc.sub_offset, lang, custom, log, on_sub)?;

    write_exclusive_verified(target, &out_buf, &bak)?;
    let post_sha = sha256_file(target)?;
    state_file.static_ui = BundlePatchState {
        file_name: disc.file_name.clone(),
        sub_offset: disc.sub_offset,
        lang: state_tag_for(lang, custom),
        custom_code: custom.map(|c| c.meta.code.clone()).unwrap_or_default(),
        orig_sha: if orig_sha.is_empty() { state_file.static_ui.orig_sha.clone() } else { orig_sha },
        patched_sha: post_sha.clone(),
        matched_count: replaced,
    };
    log(
        &format!(
            "  Static UI KeyConfig [{} · {}] installed & verified! Rewritten={}, SHA256={}",
            disc.file_name,
            code,
            replaced,
            post_sha
        ),
        LogLevel::Ok,
    );
    on_sub(replaced, &format!("Static UI KeyConfig verified ({} strings)", replaced));
    Ok(replaced)
}

fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_q = false;
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if in_q {
            if ch == '"' {
                if i + 1 < chars.len() && chars[i + 1] == '"' {
                    field.push('"');
                    i += 1;
                } else {
                    in_q = false;
                }
            } else {
                field.push(ch);
            }
        } else if ch == '"' {
            in_q = true;
        } else if ch == ',' {
            row.push(std::mem::take(&mut field));
        } else if ch == '\n' {
            row.push(std::mem::take(&mut field));
            rows.push(std::mem::take(&mut row));
        } else if ch != '\r' {
            field.push(ch);
        }
        i += 1;
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

fn serialize_csv_field(s: &str) -> String {
    if s.contains('"') || s.contains(',') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn has_cjk(s: &str) -> bool {
    s.chars().any(|c| {
        let u = c as u32;
        (0x3040..=0x30FF).contains(&u) || (0x4E00..=0x9FFF).contains(&u)
    })
}

fn parse_ttf_cmap_unicodes(ttf: &[u8]) -> Result<std::collections::HashSet<u32>, String> {
    if ttf.len() < 12 {
        return Err("TTF too small".into());
    }
    let u16be = |b: &[u8], o: usize| u16::from_be_bytes([b[o], b[o + 1]]);
    let u32be = |b: &[u8], o: usize| u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    let num_tables = u16be(ttf, 4) as usize;
    let mut cmap_off = 0usize;
    for i in 0..num_tables {
        let o = 12 + i * 16;
        if o + 16 > ttf.len() {
            break;
        }
        if &ttf[o..o + 4] == b"cmap" {
            cmap_off = u32be(ttf, o + 8) as usize;
            break;
        }
    }
    if cmap_off == 0 || cmap_off + 4 > ttf.len() {
        return Err("TTF cmap table not found".into());
    }
    let num_sub = u16be(ttf, cmap_off + 2) as usize;
    let mut set = std::collections::HashSet::with_capacity(600);
    for i in 0..num_sub {
        let so = cmap_off + 4 + i * 8;
        if so + 8 > ttf.len() {
            break;
        }
        let sub_off = cmap_off + u32be(ttf, so + 4) as usize;
        if sub_off + 14 > ttf.len() {
            continue;
        }
        if u16be(ttf, sub_off) == 4 {
            let seg_count = (u16be(ttf, sub_off + 6) as usize) >> 1;
            let end_codes = sub_off + 14;
            let start_codes = end_codes + seg_count * 2 + 2;
            if start_codes + seg_count * 2 > ttf.len() {
                continue;
            }
            for s in 0..seg_count {
                let sc = u16be(ttf, start_codes + s * 2) as u32;
                let ec = u16be(ttf, end_codes + s * 2) as u32;
                if sc == 0xFFFF {
                    break;
                }
                for u in sc..=ec {
                    set.insert(u);
                }
            }
        }
    }
    Ok(set)
}

fn should_redirect_to_barlow(u: u32, supported: &std::collections::HashSet<u32>) -> bool {
    if !supported.contains(&u) {
        return false;
    }
    if (0x0020..=0x007E).contains(&u) {
        return true;
    }
    if (0x00A0..=0x00FF).contains(&u) && u != 0x00A5 {
        return true;
    }
    matches!(
        u,
        0x2013 | 0x2014 | 0x2018 | 0x2019 | 0x201C | 0x201D | 0x2022 | 0x2026
    )
}

fn repack_unitycn_subbundle_exact(
    orig_buf: &[u8],
    sub_offset: usize,
    bundle: &UnityCnBundle<'_>,
    dirty_blocks: &HashMap<usize, Vec<u8>>,
    preferred_absorber: Option<usize>,
) -> Result<Vec<u8>, String> {
    if dirty_blocks.is_empty() {
        return Ok(orig_buf[sub_offset..sub_offset + bundle.fsize].to_vec());
    }
    let mut dirty_ids: Vec<usize> = dirty_blocks.keys().copied().collect();
    dirty_ids.sort_unstable();

    // Fast path: try compressing every dirty block into its OWN original compressed size (zero blocksInfo changes!)
    let mut fast_comp: HashMap<usize, Vec<u8>> = HashMap::with_capacity(dirty_ids.len());
    let mut all_fit_in_place = true;
    for &bi in &dirty_ids {
        let bk = &bundle.blocks[bi];
        if (bk.flags & 0x3F) == 0 {
            if dirty_blocks[&bi].len() == bk.c_size {
                fast_comp.insert(bi, dirty_blocks[&bi].clone());
            } else {
                all_fit_in_place = false;
                break;
            }
        } else {
            match lz4_compress_exact(&dirty_blocks[&bi], bk.c_size, 1024) {
                Ok(c) => {
                    fast_comp.insert(bi, c);
                }
                Err(_) => {
                    all_fit_in_place = false;
                    break;
                }
            }
        }
    }
    if all_fit_in_place {
        let mut out = orig_buf[sub_offset..sub_offset + bundle.fsize].to_vec();
        for &bi in &dirty_ids {
            let bk = &bundle.blocks[bi];
            let mut enc = fast_comp.remove(&bi).unwrap();
            if (bk.flags & 0x100) != 0 {
                bundle.cipher.encrypt_block_in_place(&mut enc, bi);
            }
            out[bk.file_offset..bk.file_offset + enc.len()].copy_from_slice(&enc);
        }
        let v_bundle = UnityCnBundle::parse(&out, 0)?;
        for &bi in &dirty_ids {
            if v_bundle.read_block(bi)? != dirty_blocks[&bi] {
                return Err(format!("In-place UnityCN round-trip mismatch on block #{}", bi));
            }
        }
        return Ok(out);
    }

    // Multi-block exact path: pool LZ4HC slack across modified blocks (+ sibling blocks on small sub-bundles)
    let mut work_blocks: HashMap<usize, Vec<u8>> = dirty_blocks.clone();
    if bundle.blocks.len() <= 8 {
        for bi in 0..bundle.blocks.len() {
            if !work_blocks.contains_key(&bi) {
                work_blocks.insert(bi, bundle.read_block(bi)?);
            }
        }
    }
    if let Some(abs) = preferred_absorber {
        if abs < bundle.blocks.len() && !work_blocks.contains_key(&abs) {
            work_blocks.insert(abs, bundle.read_block(abs)?);
        }
    }
    let mut work_ids: Vec<usize> = work_blocks.keys().copied().collect();
    work_ids.sort_unstable();

    let mut min_comp: HashMap<usize, Vec<u8>> = HashMap::with_capacity(work_ids.len());
    let mut min_c: HashMap<usize, usize> = HashMap::with_capacity(work_ids.len());
    let mut max_c: HashMap<usize, usize> = HashMap::with_capacity(work_ids.len());
    for &bi in &work_ids {
        let bk = &bundle.blocks[bi];
        if (bk.flags & 0x3F) == 0 {
            let len = work_blocks[&bi].len();
            min_c.insert(bi, len);
            max_c.insert(bi, len);
            min_comp.insert(bi, work_blocks[&bi].clone());
        } else {
            let c = lz4_compress(&work_blocks[&bi], 1024);
            let raw_len = work_blocks[&bi].len();
            // Max LZ4 literal-only encoded size: 1 + ((len-15)/255 + 1) + len
            let raw_cap = if raw_len >= 15 {
                1 + ((raw_len - 15) / 255 + 1) + raw_len
            } else {
                1 + raw_len
            };
            min_c.insert(bi, c.len());
            max_c.insert(bi, raw_cap);
            min_comp.insert(bi, c);
        }
    }

    // Balance per-block compressed sizes cleanly within [min_c, max_c] so sum(cur_c) == sum(orig_c)
    let mut cur_c: HashMap<usize, usize> = HashMap::with_capacity(work_ids.len());
    let mut deficit: i64 = 0;
    for &bi in &work_ids {
        let orig = bundle.blocks[bi].c_size;
        let clamped = orig.clamp(min_c[&bi], max_c[&bi]);
        cur_c.insert(bi, clamped);
        deficit += clamped as i64 - orig as i64;
    }

    // Order donors: preferred_absorber first, then descending available slack
    let mut donors: Vec<usize> = work_ids
        .iter()
        .copied()
        .filter(|&bi| (bundle.blocks[bi].flags & 0x3F) != 0)
        .collect();
    donors.sort_by_key(|&bi| {
        let pref = if Some(bi) == preferred_absorber { 0 } else { 1 };
        let slack = cur_c[&bi].saturating_sub(min_c[&bi]);
        (pref, std::cmp::Reverse(slack))
    });

    if deficit > 0 {
        for &bi in &donors {
            if deficit <= 0 {
                break;
            }
            let avail = (cur_c[&bi] - min_c[&bi]) as i64;
            let take = deficit.min(avail);
            *cur_c.get_mut(&bi).unwrap() -= take as usize;
            deficit -= take;
        }
        if deficit > 0 {
            return Err(format!(
                "Insufficient multi-block LZ4HC slack across {} blocks (short by {} B)",
                work_ids.len(),
                deficit
            ));
        }
    } else if deficit < 0 {
        let mut surplus = (-deficit) as usize;
        for &bi in &donors {
            if surplus == 0 {
                break;
            }
            let room = max_c[&bi] - cur_c[&bi];
            let add = surplus.min(room);
            *cur_c.get_mut(&bi).unwrap() += add;
            surplus -= add;
        }
        if surplus > 0 {
            return Err(format!(
                "Cannot absorb surplus {} B across {} blocks",
                surplus,
                work_ids.len()
            ));
        }
    }

    // Converge blocksInfo compressed size + 16-byte aligned dataStart
    let mut est_shift: i64 = 0;
    let mut final_info_comp: Option<Vec<u8>> = None;
    let mut final_targets: HashMap<usize, usize> = HashMap::new();
    let mut final_data_start: usize = bundle.data_start;

    for _ in 0..8 {
        let mut trial_c = cur_c.clone();
        let adj = -est_shift; // positive => add bytes to blocks; negative => remove bytes from blocks
        if adj < 0 {
            let mut need = (-adj) as usize;
            for &bi in &donors {
                if need == 0 {
                    break;
                }
                let avail = trial_c[&bi] - min_c[&bi];
                let take = need.min(avail);
                *trial_c.get_mut(&bi).unwrap() -= take;
                need -= take;
            }
            if need > 0 {
                return Err(format!("Cannot absorb blocksInfo shift {} B (short {} B)", est_shift, need));
            }
        } else if adj > 0 {
            let mut add_rem = adj as usize;
            for &bi in &donors {
                if add_rem == 0 {
                    break;
                }
                let room = max_c[&bi] - trial_c[&bi];
                let give = add_rem.min(room);
                *trial_c.get_mut(&bi).unwrap() += give;
                add_rem -= give;
            }
            if add_rem > 0 {
                return Err(format!("Cannot pad blocksInfo shift {} B (rem {} B)", est_shift, add_rem));
            }
        }
        let mut info_buf = bundle.blocks_info.clone();
        for (&bi, &sz) in &trial_c {
            let off = 20 + bi * 10 + 4;
            info_buf[off..off + 4].copy_from_slice(&(sz as u32).to_be_bytes());
        }
        let info_comp = lz4_compress(&info_buf, 256);
        let new_data_start = (bundle.blocks_info_off + info_comp.len() + 15) & !15;
        let shift = new_data_start as i64 - bundle.data_start as i64;
        if shift == est_shift {
            final_info_comp = Some(info_comp);
            final_targets = trial_c;
            final_data_start = new_data_start;
            break;
        }
        est_shift = shift;
    }
    let info_comp = final_info_comp.ok_or("blocksInfo alignment shift failed to converge")?;

    let mut new_comp: HashMap<usize, Vec<u8>> = HashMap::with_capacity(work_ids.len());
    for &bi in &work_ids {
        let bk = &bundle.blocks[bi];
        let target = final_targets[&bi];
        if (bk.flags & 0x3F) == 0 {
            new_comp.insert(bi, work_blocks[&bi].clone());
        } else if target == min_c[&bi] {
            new_comp.insert(bi, min_comp.remove(&bi).unwrap());
        } else {
            new_comp.insert(bi, lz4_compress_exact(&work_blocks[&bi], target, 1024)?);
        }
    }

    let mut out = vec![0u8; bundle.fsize];
    out[..bundle.blocks_info_off]
        .copy_from_slice(&orig_buf[sub_offset..sub_offset + bundle.blocks_info_off]);
    out[bundle.cinfo_off..bundle.cinfo_off + 4]
        .copy_from_slice(&(info_comp.len() as u32).to_be_bytes());
    out[bundle.blocks_info_off..bundle.blocks_info_off + info_comp.len()]
        .copy_from_slice(&info_comp);

    let mut wp = final_data_start;
    for (i, bk) in bundle.blocks.iter().enumerate() {
        if let Some(comp) = new_comp.get(&i) {
            let mut enc = comp.clone();
            if (bk.flags & 0x100) != 0 {
                bundle.cipher.encrypt_block_in_place(&mut enc, i);
            }
            if wp + enc.len() > out.len() {
                return Err("Repacked UnityCN sub-bundle overflowed size".into());
            }
            out[wp..wp + enc.len()].copy_from_slice(&enc);
            wp += enc.len();
        } else {
            if wp + bk.c_size > out.len() {
                return Err("Repacked UnityCN sub-bundle overflowed on untouched block".into());
            }
            out[wp..wp + bk.c_size].copy_from_slice(
                &orig_buf[sub_offset + bk.file_offset..sub_offset + bk.file_offset + bk.c_size],
            );
            wp += bk.c_size;
        }
    }
    if wp != bundle.fsize {
        return Err(format!(
            "UnityCN sub-bundle exact-size mismatch: {} != {}",
            wp, bundle.fsize
        ));
    }

    let v_bundle = UnityCnBundle::parse(&out, 0)?;
    for &bi in &work_ids {
        if v_bundle.read_block(bi)? != work_blocks[&bi] {
            return Err(format!(
                "UnityCN sub-bundle round-trip mismatch on block #{}",
                bi
            ));
        }
    }
    Ok(out)
}

fn redirect_tmp_obj_in_place(
    buf: &mut [u8],
    name: &str,
    supported: &std::collections::HashSet<u32>,
    zero_static_free_rects: bool,
) -> Result<usize, String> {
    let v_idx = find_bytes(buf, b"1.1.0")
        .ok_or_else(|| format!("TMP_FontAsset '1.1.0' header not found in {}", name))?;
    let mut q = v_idx + 8;
    let g_len = read_i32_le(buf, q) as usize;
    q += 4 + align4(g_len);
    let pop_mode = read_i32_le(buf, q + 12);
    q += 12 + 4 + 4;
    let f_len = read_i32_le(buf, q) as usize;
    q += 4 + align4(f_len);
    let s_len = read_i32_le(buf, q) as usize;
    q += 4 + align4(s_len);
    q += 18 * 4;
    let glyph_count = read_i32_le(buf, q) as usize;
    q += 4;
    let char_table_off = q + glyph_count * 52;
    if char_table_off + 4 > buf.len() {
        return Err(format!("TMP m_CharacterTable OOB in {}", name));
    }
    let cc = read_i32_le(buf, char_table_off) as usize;
    let mut redirected = 0usize;
    for i in 0..cc {
        let u_rel = char_table_off + 4 + i * 16 + 4;
        if u_rel + 4 > buf.len() {
            break;
        }
        let u = read_u32_le(buf, u_rel);
        if should_redirect_to_barlow(u, supported) {
            let pua = (0x000F_0000u32 + u).to_le_bytes();
            buf[u_rel..u_rel + 4].copy_from_slice(&pua);
            redirected += 1;
        }
    }
    // On Static (popMode == 0) TMP_FontAssets, m_FreeGlyphRects holds editor-time atlas-packing
    // leftover slivers that Unity never reads at runtime; zeroing them to GlyphRect(0,0,0,0)
    // provides clean LZ4HC compression slack for exact 0B-delta repacking.
    if zero_static_free_rects && pop_mode == 0 && redirected > 0 {
        let mut a = char_table_off + 4 + cc * 16;
        if a + 4 <= buf.len() {
            let tex_cnt = read_i32_le(buf, a) as usize;
            a += 4 + tex_cnt * 12 + 12; // atlasTextures + atlasTexIdx + isMulti + clearDyn
            if a + 4 <= buf.len() {
                let used_cnt = read_i32_le(buf, a) as usize;
                a += 4 + used_cnt * 16;
                if a + 4 <= buf.len() {
                    let free_cnt = read_i32_le(buf, a) as usize;
                    let free_start = a + 4;
                    let free_end = free_start.saturating_add(free_cnt.saturating_mul(16));
                    if free_cnt > 0 && free_end <= buf.len() {
                        buf[free_start..free_end].fill(0);
                    }
                }
            }
        }
    }
    Ok(redirected)
}

fn patch_unitycn_subbundle_fonts(
    orig_buf: &[u8],
    sub_offset: usize,
    tmp_names: &[&str],
    font_swaps: &[(&str, &[u8])],
    supported: &std::collections::HashSet<u32>,
    extra_dirty: Option<(usize, Vec<u8>)>,
) -> Result<(Vec<u8>, usize, usize), String> {
    let bundle = UnityCnBundle::parse(orig_buf, sub_offset)?;
    if bundle.dirs.is_empty() || bundle.blocks.is_empty() {
        return Err("UnityCN sub-bundle has no directories/blocks".into());
    }
    let blk_unit = bundle.blocks[0].u_size;
    if blk_unit == 0 {
        return Err("Invalid block unit size".into());
    }
    let dir0_off = bundle.dirs[0].offset as usize;

    let mut read_cache: HashMap<usize, Vec<u8>> = HashMap::new();
    let mut dirty_blocks: HashMap<usize, Vec<u8>> = HashMap::new();
    if let Some((bi, data)) = extra_dirty {
        dirty_blocks.insert(bi, data);
    }

    let read_cab = |cab_off: usize,
                    len: usize,
                    read_cache: &mut HashMap<usize, Vec<u8>>,
                    dirty_blocks: &HashMap<usize, Vec<u8>>|
     -> Result<Vec<u8>, String> {
        let mut out = vec![0u8; len];
        let mut rem = len;
        let mut dst = 0usize;
        let mut cur = dir0_off + cab_off;
        while rem > 0 {
            let bi = cur / blk_unit;
            let bo = cur % blk_unit;
            if bi >= bundle.blocks.len() {
                return Err(format!("CAB read OOB block {}", bi));
            }
            let take = rem.min(bundle.blocks[bi].u_size - bo);
            let src_blk: &[u8] = if let Some(d) = dirty_blocks.get(&bi) {
                d
            } else {
                if !read_cache.contains_key(&bi) {
                    read_cache.insert(bi, bundle.read_block(bi)?);
                }
                read_cache.get(&bi).unwrap()
            };
            out[dst..dst + take].copy_from_slice(&src_blk[bo..bo + take]);
            cur += take;
            dst += take;
            rem -= take;
        }
        Ok(out)
    };

    let write_cab = |cab_off: usize,
                     src: &[u8],
                     read_cache: &mut HashMap<usize, Vec<u8>>,
                     dirty_blocks: &mut HashMap<usize, Vec<u8>>|
     -> Result<(), String> {
        let mut rem = src.len();
        let mut sp = 0usize;
        let mut cur = dir0_off + cab_off;
        while rem > 0 {
            let bi = cur / blk_unit;
            let bo = cur % blk_unit;
            if bi >= bundle.blocks.len() {
                return Err(format!("CAB write OOB block {}", bi));
            }
            let take = rem.min(bundle.blocks[bi].u_size - bo);
            if !dirty_blocks.contains_key(&bi) {
                let base = if let Some(c) = read_cache.get(&bi) {
                    c.clone()
                } else {
                    bundle.read_block(bi)?
                };
                dirty_blocks.insert(bi, base);
            }
            let dst_blk = dirty_blocks.get_mut(&bi).unwrap();
            dst_blk[bo..bo + take].copy_from_slice(&src[sp..sp + take]);
            cur += take;
            sp += take;
            rem -= take;
        }
        Ok(())
    };

    // Dynamically parse SerializedFile header (version 22+)
    let hdr48 = read_cab(0, 48, &mut read_cache, &dirty_blocks)?;
    let sf_ver = u32::from_be_bytes([hdr48[8], hdr48[9], hdr48[10], hdr48[11]]);
    if sf_ver < 22 {
        return Err(format!("Unsupported SerializedFile version {} for font swap", sf_ver));
    }
    let meta_size = u32::from_be_bytes([hdr48[20], hdr48[21], hdr48[22], hdr48[23]]) as usize;
    let data_offset = u64::from_be_bytes([
        hdr48[32], hdr48[33], hdr48[34], hdr48[35], hdr48[36], hdr48[37], hdr48[38], hdr48[39],
    ]) as usize;
    let max_meta = (bundle.dirs[0].size as usize).min(meta_size + 64);
    let meta_buf = read_cab(0, max_meta, &mut read_cache, &dirty_blocks)?;

    let mut p = 48usize;
    let z = meta_buf[p..]
        .iter()
        .position(|&b| b == 0)
        .ok_or("Missing unity version string")?;
    p += z + 1 + 4;
    let enable_type_tree = meta_buf[p] != 0;
    p += 1;
    let type_count = read_i32_le(&meta_buf, p) as usize;
    p += 4;
    let mut type_cids: Vec<i32> = Vec::with_capacity(type_count);
    for _ in 0..type_count {
        let cid = read_i32_le(&meta_buf, p);
        p += 4 + 3;
        if cid == 114 {
            p += 16;
        }
        p += 16;
        if enable_type_tree {
            let nc = read_i32_le(&meta_buf, p) as usize;
            let sb = read_i32_le(&meta_buf, p + 4) as usize;
            p += 8 + nc * 32 + sb;
            let dc = read_i32_le(&meta_buf, p) as usize;
            p += 4 + dc * 4;
        }
        type_cids.push(cid);
    }

    let obj_count = read_i32_le(&meta_buf, p) as usize;
    p += 4;
    let mut tmp_targets: Vec<(String, usize, usize)> = Vec::new();
    let mut font_targets: Vec<(String, usize, usize)> = Vec::new();

    for _ in 0..obj_count {
        p = align4(p);
        let byte_start = u64::from_le_bytes([
            meta_buf[p + 8],
            meta_buf[p + 9],
            meta_buf[p + 10],
            meta_buf[p + 11],
            meta_buf[p + 12],
            meta_buf[p + 13],
            meta_buf[p + 14],
            meta_buf[p + 15],
        ]) as usize;
        let byte_size = read_u32_le(&meta_buf, p + 16) as usize;
        let type_idx = read_i32_le(&meta_buf, p + 20) as usize;
        p += 24;
        let cid = *type_cids.get(type_idx).unwrap_or(&0);
        if cid != 114 && cid != 128 {
            continue;
        }
        let abs_off = data_offset + byte_start;
        let name_off = if cid == 128 { abs_off } else { abs_off + 28 };
        if byte_size < 40 {
            continue;
        }
        let head = read_cab(name_off, 48.min(byte_size), &mut read_cache, &dirty_blocks)?;
        let nl = read_i32_le(&head, 0);
        if nl <= 0 || nl > 40 || (4 + nl as usize) > head.len() {
            continue;
        }
        let name = String::from_utf8_lossy(&head[4..4 + nl as usize]).into_owned();
        if cid == 114 && tmp_names.iter().any(|&t| t == name) {
            tmp_targets.push((name, abs_off, byte_size));
        } else if cid == 128 && font_swaps.iter().any(|&(fnm, _)| fnm == name) {
            font_targets.push((name, abs_off, byte_size));
        }
    }

    let mut total_redirected = 0usize;
    for (name, obj_off, obj_sz) in &tmp_targets {
        let mut obj_buf = read_cab(*obj_off, *obj_sz, &mut read_cache, &dirty_blocks)?;
        let red = redirect_tmp_obj_in_place(&mut obj_buf, name, supported, true)?;
        if red > 0 {
            write_cab(*obj_off, &obj_buf, &mut read_cache, &mut dirty_blocks)?;
            total_redirected += red;
        }
    }

    let mut swapped_fonts = 0usize;
    let mut preferred_absorber: Option<usize> = None;
    for (name, obj_off, obj_sz) in &font_targets {
        let Some(&(_, ttf)) = font_swaps.iter().find(|&&(fnm, _)| fnm == name) else {
            continue;
        };
        let hdr = read_cab(*obj_off, 256.min(*obj_sz), &mut read_cache, &dirty_blocks)?;
        let otto_rel = find_bytes(&hdr, b"OTTO")
            .ok_or_else(|| format!("OTTO header not found in Font '{}'", name))?;
        let data_len = read_u32_le(&hdr, otto_rel - 4) as usize;
        if ttf.len() > data_len {
            return Err(format!("Replacement TTF larger than '{}' slot ({} > {})", name, ttf.len(), data_len));
        }
        let font_off = *obj_off + otto_rel;
        write_cab(font_off, ttf, &mut read_cache, &mut dirty_blocks)?;
        if preferred_absorber.is_none() {
            preferred_absorber = Some((dir0_off + font_off) / blk_unit);
        }
        swapped_fonts += 1;
    }

    let out_sub = repack_unitycn_subbundle_exact(
        orig_buf,
        sub_offset,
        &bundle,
        &dirty_blocks,
        preferred_absorber,
    )?;
    Ok((out_sub, total_redirected, swapped_fonts))
}

fn patch_raw_sf_fonts(
    sf: &mut [u8],
    tmp_names: &[&str],
    font_swaps: &[(&str, &[u8])],
    supported: &std::collections::HashSet<u32>,
) -> Result<(usize, usize), String> {
    if sf.len() < 64 {
        return Err("SerializedFile too small".into());
    }
    let sf_ver = u32::from_be_bytes([sf[8], sf[9], sf[10], sf[11]]);
    if sf_ver < 22 {
        return Err(format!("Unsupported raw SerializedFile version {}", sf_ver));
    }
    let data_offset = u64::from_be_bytes([
        sf[32], sf[33], sf[34], sf[35], sf[36], sf[37], sf[38], sf[39],
    ]) as usize;

    let mut p = 48usize;
    let z = sf[p..]
        .iter()
        .position(|&b| b == 0)
        .ok_or("Missing unity version string in raw SF")?;
    p += z + 1 + 4;
    let enable_type_tree = sf[p] != 0;
    p += 1;
    let type_count = read_i32_le(sf, p) as usize;
    p += 4;
    let mut type_cids: Vec<i32> = Vec::with_capacity(type_count);
    for _ in 0..type_count {
        let cid = read_i32_le(sf, p);
        p += 4 + 3;
        if cid == 114 {
            p += 16;
        }
        p += 16;
        if enable_type_tree {
            let nc = read_i32_le(sf, p) as usize;
            let sb = read_i32_le(sf, p + 4) as usize;
            p += 8 + nc * 32 + sb;
            let dc = read_i32_le(sf, p) as usize;
            p += 4 + dc * 4;
        }
        type_cids.push(cid);
    }

    let obj_count = read_i32_le(sf, p) as usize;
    p += 4;
    let mut tmp_targets: Vec<(String, usize, usize)> = Vec::new();
    let mut font_targets: Vec<(String, usize, usize)> = Vec::new();

    for _ in 0..obj_count {
        p = align4(p);
        let byte_start = u64::from_le_bytes([
            sf[p + 8], sf[p + 9], sf[p + 10], sf[p + 11],
            sf[p + 12], sf[p + 13], sf[p + 14], sf[p + 15],
        ]) as usize;
        let byte_size = read_u32_le(sf, p + 16) as usize;
        let type_idx = read_i32_le(sf, p + 20) as usize;
        p += 24;
        let cid = *type_cids.get(type_idx).unwrap_or(&0);
        if cid != 114 && cid != 128 {
            continue;
        }
        let abs_off = data_offset + byte_start;
        if abs_off + byte_size > sf.len() || byte_size < 40 {
            continue;
        }
        let name_off = if cid == 128 { abs_off } else { abs_off + 28 };
        let nl = read_i32_le(sf, name_off);
        if nl <= 0 || nl > 40 || name_off + 4 + nl as usize > sf.len() {
            continue;
        }
        let name = String::from_utf8_lossy(&sf[name_off + 4..name_off + 4 + nl as usize]).into_owned();
        if cid == 114 && tmp_names.iter().any(|&t| t == name) {
            tmp_targets.push((name, abs_off, byte_size));
        } else if cid == 128 && font_swaps.iter().any(|&(fnm, _)| fnm == name) {
            font_targets.push((name, abs_off, byte_size));
        }
    }

    let mut total_redirected = 0usize;
    for (name, obj_off, obj_sz) in tmp_targets {
        total_redirected += redirect_tmp_obj_in_place(&mut sf[obj_off..obj_off + obj_sz], &name, supported, false)?;
    }

    let mut swapped = 0usize;
    for (name, obj_off, obj_sz) in font_targets {
        let Some(&(_, ttf)) = font_swaps.iter().find(|&&(fnm, _)| fnm == name) else {
            continue;
        };
        let hdr_end = (obj_off + 256).min(obj_off + obj_sz);
        let otto_rel = find_bytes(&sf[obj_off..hdr_end], b"OTTO")
            .ok_or_else(|| format!("OTTO header not found in raw SF Font '{}'", name))?;
        let data_len = read_u32_le(sf, obj_off + otto_rel - 4) as usize;
        if ttf.len() > data_len {
            return Err(format!("TTF too large for raw SF Font '{}'", name));
        }
        sf[obj_off + otto_rel..obj_off + otto_rel + ttf.len()].copy_from_slice(ttf);
        swapped += 1;
    }
    Ok((total_redirected, swapped))
}

fn patch_jp_sdf_container_bytes(
    orig_buf: &[u8],
    supported: &std::collections::HashSet<u32>,
) -> Result<(Vec<u8>, usize), String> {
    const MAGIC: &[u8; 8] = b"UnityFS\0";
    let mut out = orig_buf.to_vec();
    let mut pos = 0usize;
    let mut total_red = 0usize;
    let mut found = 0usize;
    while pos + 8 <= orig_buf.len() {
        let Some(rel) = find_bytes(&orig_buf[pos..], MAGIC) else {
            break;
        };
        let off = pos + rel;
        let bundle = match UnityCnBundle::parse(orig_buf, off) {
            Ok(b) => b,
            Err(_) => {
                pos = off + 8;
                continue;
            }
        };
        let fsize = bundle.fsize;
        let is_target = bundle
            .dirs
            .iter()
            .any(|d| d.name == JP_SDF_A00_CAB || d.name == JP_SDF_B00_CAB);
        if is_target {
            let (new_sub, red, _) = patch_unitycn_subbundle_fonts(
                orig_buf,
                off,
                &["sdf_a00", "sdf_b00"],
                &[],
                supported,
                None,
            )?;
            if new_sub.len() != fsize {
                return Err(format!(
                    "JP SDF sub-bundle size mismatch ({} != {})",
                    new_sub.len(),
                    fsize
                ));
            }
            out[off..off + fsize].copy_from_slice(&new_sub);
            total_red += red;
            found += 1;
        }
        pos = off + fsize.max(8);
    }
    if found < 2 {
        return Err(format!(
            "Expected 2 JP SDF sub-bundles (sdf_a00 & sdf_b00), found {}",
            found
        ));
    }
    Ok((out, total_red))
}

fn apply_barlow_font_to_static_pkg_bytes<L>(
    orig_buf: &[u8],
    _bundle: &UnityCnBundle<'_>,
    csv_blk_idx: usize,
    csv_blk_data: Vec<u8>,
    log: &mut L,
) -> Result<Vec<u8>, String>
where
    L: FnMut(&str, LogLevel),
{
    let ttf_med = gunzip(EMBED_FONT_BARLOW_MED_GZ)?;
    let ttf_semi = gunzip(EMBED_FONT_BARLOW_SEMI_GZ)?;
    let supported = parse_ttf_cmap_unicodes(&ttf_med)?;

    let (out, total_redirected, swapped_fonts) = patch_unitycn_subbundle_fonts(
        orig_buf,
        0,
        &["sdf_a00", "sdf_b00", "fallback_sdf_a00", "fallback_sdf_b00"],
        &[("a00", &ttf_med), ("b00", &ttf_semi)],
        &supported,
        Some((csv_blk_idx, csv_blk_data)),
    )?;
    if swapped_fonts < 2 {
        return Err(format!(
            "Expected 2 swapped fonts (a00/b00) in StaticPackage, got {}",
            swapped_fonts
        ));
    }
    log(
        &format!(
            "  UI Font [Barlow] applied to Boot StaticPackage: {} fonts swapped, {} Latin glyphs redirected (0B delta).",
            swapped_fonts, total_redirected
        ),
        LogLevel::Ok,
    );
    Ok(out)
}

#[derive(Clone, Copy)]
enum PcFontTargetKind {
    JpSdfContainer,
    UnityCnFontA00,
    UnityCnFontB00,
    UnityCnDefSdf,
    RawSfFontA00,
}

const PC_EXTRA_FONT_SPECS: &[(&str, &str, PcFontTargetKind)] = &[
    (PC_FONT_JP_SDF_REL, "hqqoy0ojvzpggukcf5m85w.r", PcFontTargetKind::JpSdfContainer),
    (PC_FONT_JP_A00_REL, "xlpsyuxnoz1cjmawi1wcxa.r", PcFontTargetKind::UnityCnFontA00),
    (PC_FONT_JP_B00_REL, "awcxxitzquckttvmx0c5q.r", PcFontTargetKind::UnityCnFontB00),
    (PC_FONT_DEF_SDF_REL, "xyqjdcxirj4zgne0y168pw.r", PcFontTargetKind::UnityCnDefSdf),
    (PC_FONT_DEF_A00_REL, "0cisenmukjlgwwq2lypujw.r", PcFontTargetKind::UnityCnFontA00),
    (SHAREDASSETS0_REL, "sharedassets0.assets", PcFontTargetKind::RawSfFontA00),
];

fn apply_pc_extra_barlow_fonts<L>(
    game_dir: &Path,
    bak_dir: &Path,
    state_file: &mut PatchStateFile,
    log: &mut L,
) -> Result<(), String>
where
    L: FnMut(&str, LogLevel),
{
    let ttf_med = gunzip(EMBED_FONT_BARLOW_MED_GZ)?;
    let ttf_semi = gunzip(EMBED_FONT_BARLOW_SEMI_GZ)?;
    let supported = parse_ttf_cmap_unicodes(&ttf_med)?;

    let mut new_states: Vec<BundlePatchState> = Vec::with_capacity(PC_EXTRA_FONT_SPECS.len());
    let mut applied = 0usize;

    for &(rel_path, fname, kind) in PC_EXTRA_FONT_SPECS {
        let target = game_dir.join(rel_path);
        if !target.is_file() {
            log(
                &format!("  [WARN] Optional font target not found: {} (skipped)", rel_path),
                LogLevel::Warn,
            );
            continue;
        }
        let bak = bak_dir.join(format!("{}.original", fname));
        let prev_state = state_file
            .font_bundles
            .iter()
            .find(|s| s.file_name == fname)
            .cloned()
            .unwrap_or_default();
        let orig_sha = ensure_backup_v2(&target, &bak, fname, &prev_state, &[], &[], log)?;
        let src_path = if bak.is_file() { &bak } else { &target };
        let orig_buf = fs::read(src_path)
            .map_err(|e| format!("Read font target {} failed: {}", fname, e))?;

        let (out_buf, desc) = match kind {
            PcFontTargetKind::JpSdfContainer => {
                let (out, red) = patch_jp_sdf_container_bytes(&orig_buf, &supported)?;
                (out, format!("JP sdf_a00/b00 ({} glyphs redirected)", red))
            }
            PcFontTargetKind::UnityCnFontA00 => {
                let (out, _, sw) = patch_unitycn_subbundle_fonts(
                    &orig_buf,
                    0,
                    &[],
                    &[("a00", &ttf_med)],
                    &supported,
                    None,
                )?;
                if sw == 0 {
                    return Err(format!("Font 'a00' not found in {}", fname));
                }
                (out, "a00 -> Barlow Medium".to_string())
            }
            PcFontTargetKind::UnityCnFontB00 => {
                let (out, _, sw) = patch_unitycn_subbundle_fonts(
                    &orig_buf,
                    0,
                    &[],
                    &[("b00", &ttf_semi)],
                    &supported,
                    None,
                )?;
                if sw == 0 {
                    return Err(format!("Font 'b00' not found in {}", fname));
                }
                (out, "b00 -> Barlow SemiBold".to_string())
            }
            PcFontTargetKind::UnityCnDefSdf => {
                let (out, red, _) = patch_unitycn_subbundle_fonts(
                    &orig_buf,
                    0,
                    &["sdf_a00", "fallback_sdf_a00"],
                    &[],
                    &supported,
                    None,
                )?;
                (out, format!("Default sdf_a00 ({} glyphs redirected)", red))
            }
            PcFontTargetKind::RawSfFontA00 => {
                let mut out = orig_buf.clone();
                let (_, sw) = patch_raw_sf_fonts(&mut out, &[], &[("a00", &ttf_med)], &supported)?;
                if sw == 0 {
                    return Err(format!("Font 'a00' not found in {}", fname));
                }
                (out, "Startup a00 -> Barlow Medium".to_string())
            }
        };

        if out_buf.len() != orig_buf.len() {
            return Err(format!(
                "Font target {} size mismatch ({} != {})",
                fname,
                out_buf.len(),
                orig_buf.len()
            ));
        }
        write_exclusive_verified(&target, &out_buf, &bak)?;
        let post_sha = sha256_file(&target)?;
        new_states.push(BundlePatchState {
            file_name: fname.to_string(),
            sub_offset: 0,
            lang: "barlow".into(),
            custom_code: rel_path.to_string(),
            orig_sha: if orig_sha.is_empty() { prev_state.orig_sha } else { orig_sha },
            patched_sha: post_sha.clone(),
            matched_count: 1,
        });
        applied += 1;
        log(
            &format!(
                "  [FONT OK] {} — {} (0B delta, SHA256={}...)",
                fname,
                desc,
                &post_sha[..12]
            ),
            LogLevel::Ok,
        );
    }
    state_file.font_bundles = new_states;
    log(
        &format!(
            "  Barlow Semi Condensed active across {}/{} PC in-game font packages.",
            applied,
            PC_EXTRA_FONT_SPECS.len()
        ),
        LogLevel::Ok,
    );
    Ok(())
}

fn restore_pc_extra_barlow_fonts<L>(
    game_dir: &Path,
    bak_dir: &Path,
    state_file: &mut PatchStateFile,
    log: &mut L,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
{
    let mut restored = 0usize;
    for &(rel_path, fname, _) in PC_EXTRA_FONT_SPECS {
        let target = game_dir.join(rel_path);
        let bak = bak_dir.join(format!("{}.original", fname));
        if !target.is_file() || !bak.is_file() {
            continue;
        }
        if fs::metadata(&target).map(|m| m.len()).ok() != fs::metadata(&bak).map(|m| m.len()).ok() {
            continue;
        }
        let bak_sha = sha256_file(&bak)?;
        let cur_sha = sha256_file(&target)?;
        if !cur_sha.eq_ignore_ascii_case(&bak_sha) {
            let bak_bytes = fs::read(&bak)
                .map_err(|e| format!("Read font backup {} failed: {}", fname, e))?;
            write_exclusive_verified(&target, &bak_bytes, &target)?;
            let post_sha = sha256_file(&target)?;
            if !post_sha.eq_ignore_ascii_case(&bak_sha) {
                return Err(format!("Font rollback SHA-256 mismatch for {}", fname));
            }
            log(
                &format!(
                    "  [RESTORED FONT] {} -> Original JP (SHA256={}...)",
                    fname,
                    &post_sha[..12]
                ),
                LogLevel::Ok,
            );
            restored += 1;
        }
    }
    state_file.font_bundles.clear();
    Ok(restored)
}

#[derive(Clone)]
struct UiImageEntry {
    width: usize,
    height: usize,
    fmt: i32,
    orig_hash: u64,
    data: Vec<u8>,
}

struct TexStreamInfo {
    name: String,
    width: usize,
    height: usize,
    fmt: i32,
    stream_offset: usize,
    stream_size: usize,
}

fn load_rzimg_pack(lang: PatchLang) -> Result<HashMap<String, Vec<UiImageEntry>>, String> {
    let raw = gunzip(match lang {
        PatchLang::Id => EMBED_UI_IMAGES_ID_GZ,
        PatchLang::En => EMBED_UI_IMAGES_EN_GZ,
    })?;
    if raw.len() < 10 || &raw[0..6] != b"RZIMG2" {
        return Err("Corrupt RZIMG2 UI image payload header".into());
    }
    let count = read_u32_le(&raw, 6) as usize;
    let mut map: HashMap<String, Vec<UiImageEntry>> = HashMap::with_capacity(count);
    let mut pos = 10usize;
    for _ in 0..count {
        if pos + 2 > raw.len() {
            return Err("Truncated RZIMG2 entry header".into());
        }
        let nlen = u16::from_le_bytes([raw[pos], raw[pos + 1]]) as usize;
        pos += 2;
        if pos + nlen + 24 > raw.len() {
            return Err("Truncated RZIMG2 entry body".into());
        }
        let name = std::str::from_utf8(&raw[pos..pos + nlen])
            .map_err(|e| format!("Invalid UTF-8 in RZIMG2 entry name: {}", e))?
            .to_string();
        pos += nlen;
        let width = read_u32_le(&raw, pos) as usize;
        let height = read_u32_le(&raw, pos + 4) as usize;
        let fmt = read_i32_le(&raw, pos + 8);
        let orig_hash = u64::from_le_bytes([
            raw[pos + 12], raw[pos + 13], raw[pos + 14], raw[pos + 15],
            raw[pos + 16], raw[pos + 17], raw[pos + 18], raw[pos + 19],
        ]);
        let dlen = read_u32_le(&raw, pos + 20) as usize;
        pos += 24;
        if pos + dlen > raw.len() {
            return Err(format!("Truncated RZIMG2 pixel stream for {}", name));
        }
        map.entry(name).or_default().push(UiImageEntry {
            width,
            height,
            fmt,
            orig_hash,
            data: raw[pos..pos + dlen].to_vec(),
        });
        pos += dlen;
    }
    Ok(map)
}

fn parse_sf_tex_streams(sf: &[u8]) -> Result<Vec<TexStreamInfo>, String> {
    if sf.len() < 64 {
        return Err("SerializedFile too small".into());
    }
    let sf_ver = read_u32_be(sf, 8);
    if sf_ver < 22 {
        return Err(format!("Unsupported SerializedFile version {}", sf_ver));
    }
    let data_offset = u64::from_be_bytes([
        sf[32], sf[33], sf[34], sf[35], sf[36], sf[37], sf[38], sf[39],
    ]) as usize;
    let mut p = 48usize;
    let ver_end = sf[p..].iter().position(|&b| b == 0).ok_or("Missing unity version string")?;
    p += ver_end + 1 + 4;
    if p + 5 > sf.len() {
        return Err("SerializedFile type table OOB".into());
    }
    let has_tt = sf[p] != 0;
    p += 1;
    let type_count = read_i32_le(sf, p) as usize;
    p += 4;
    let mut type_cids = Vec::with_capacity(type_count);
    for _ in 0..type_count {
        if p + 23 > sf.len() {
            return Err("SerializedFile type entry OOB".into());
        }
        let cid = read_i32_le(sf, p);
        p += 7;
        if cid == 114 {
            p += 16;
        }
        p += 16;
        if has_tt {
            let n = read_i32_le(sf, p) as usize;
            let s = read_i32_le(sf, p + 4) as usize;
            p += 8 + n * 32 + s;
            let dep = read_i32_le(sf, p) as usize;
            p += 4 + dep * 4;
        }
        type_cids.push(cid);
    }
    if p + 4 > sf.len() {
        return Err("SerializedFile object count OOB".into());
    }
    let obj_count = read_i32_le(sf, p) as usize;
    p += 4;
    let mut out = Vec::new();
    for _ in 0..obj_count {
        p = align4(p);
        if p + 24 > sf.len() {
            break;
        }
        let b_start = u64::from_le_bytes([
            sf[p + 8], sf[p + 9], sf[p + 10], sf[p + 11],
            sf[p + 12], sf[p + 13], sf[p + 14], sf[p + 15],
        ]) as usize;
        let b_size = read_u32_le(sf, p + 16) as usize;
        let t_idx = read_i32_le(sf, p + 20) as usize;
        p += 24;
        if *type_cids.get(t_idx).unwrap_or(&0) != 28 {
            continue;
        }
        let abs_off = data_offset + b_start;
        if abs_off + b_size > sf.len() || b_size < 110 {
            continue;
        }
        let obj = &sf[abs_off..abs_off + b_size];
        let nl = read_i32_le(obj, 0);
        if nl <= 0 || 4 + nl as usize > obj.len() {
            continue;
        }
        let name = String::from_utf8_lossy(&obj[4..4 + nl as usize]).into_owned();
        let mut q = align4(4 + nl as usize);
        if q + 88 > obj.len() {
            continue;
        }
        q += 8;
        let width = read_i32_le(obj, q).max(0) as usize;
        let height = read_i32_le(obj, q + 4).max(0) as usize;
        let fmt = read_i32_le(obj, q + 16);
        q += 28;
        let gl = read_i32_le(obj, q);
        if gl < 0 || q + 4 + gl as usize > obj.len() {
            continue;
        }
        q = align4(q + 4 + gl as usize) + 48;
        if q + 4 > obj.len() {
            continue;
        }
        let pbl = read_i32_le(obj, q);
        if pbl < 0 || q + 4 + pbl as usize > obj.len() {
            continue;
        }
        q = align4(q + 4 + pbl as usize);
        if q + 4 > obj.len() {
            continue;
        }
        let il = read_i32_le(obj, q);
        if il < 0 || q + 4 + il as usize > obj.len() {
            continue;
        }
        q = align4(q + 4 + il as usize);
        if q + 16 > obj.len() {
            continue;
        }
        let stream_offset = u64::from_le_bytes([
            obj[q], obj[q + 1], obj[q + 2], obj[q + 3],
            obj[q + 4], obj[q + 5], obj[q + 6], obj[q + 7],
        ]) as usize;
        let stream_size = read_u32_le(obj, q + 8) as usize;
        out.push(TexStreamInfo {
            name,
            width,
            height,
            fmt,
            stream_offset,
            stream_size,
        });
    }
    Ok(out)
}

fn patch_bundle_ui_images_bytes(
    orig_buf: &[u8],
    pack: &HashMap<String, Vec<UiImageEntry>>,
) -> Result<(Vec<u8>, usize, usize), String> {
    let mut out = orig_buf.to_vec();
    let mut pos = 0usize;
    let mut sub_count = 0usize;
    let mut tex_count = 0usize;

    while let Some(rel) = find_bytes(&orig_buf[pos..], b"UnityFS\0") {
        let sub_off = pos + rel;
        let bundle = match UnityCnBundle::parse(&out, sub_off) {
            Ok(b) => b,
            Err(_) => {
                pos = sub_off + 8;
                continue;
            }
        };
        let fsize = bundle.fsize;
        let res_dir_opt = bundle.dirs.iter().find(|d| d.name.ends_with(".resS"));
        let sf_dir_opt = bundle
            .dirs
            .iter()
            .find(|d| !d.name.ends_with(".resS") && !d.name.ends_with(".resource"));
        let (Some(res_dir), Some(sf_dir)) = (res_dir_opt, sf_dir_opt) else {
            pos = sub_off + fsize.max(8);
            continue;
        };
        if bundle.blocks.is_empty() {
            pos = sub_off + fsize.max(8);
            continue;
        }
        let res_dir_off = res_dir.offset as usize;
        let res_dir_end = res_dir_off + res_dir.size as usize;
        let sf_start = sf_dir.offset as usize;
        let sf_end = sf_start + sf_dir.size as usize;
        let mut block_cache: HashMap<usize, Vec<u8>> = HashMap::new();
        let mut sf_bytes = vec![0u8; sf_dir.size as usize];
        let mut blk_off = 0usize;
        let mut sf_ok = true;
        for (bi, bk) in bundle.blocks.iter().enumerate() {
            let blk_end = blk_off + bk.u_size;
            let ov_start = blk_off.max(sf_start);
            let ov_end = blk_end.min(sf_end);
            if ov_start < ov_end {
                let Ok(bdata) = bundle.read_block(bi) else {
                    sf_ok = false;
                    break;
                };
                sf_bytes[(ov_start - sf_start)..(ov_end - sf_start)]
                    .copy_from_slice(&bdata[(ov_start - blk_off)..(ov_end - blk_off)]);
                block_cache.insert(bi, bdata);
            }
            blk_off = blk_end;
        }
        if !sf_ok {
            pos = sub_off + fsize.max(8);
            continue;
        }
        let Ok(streams) = parse_sf_tex_streams(&sf_bytes) else {
            pos = sub_off + fsize.max(8);
            continue;
        };
        let mut matched: Vec<(usize, &[u8])> = Vec::new();
        for ts in &streams {
            let Some(candidates) = pack.get(&ts.name) else {
                continue;
            };
            let meta_hits: Vec<&UiImageEntry> = candidates
                .iter()
                .filter(|e| {
                    e.width == ts.width
                        && e.height == ts.height
                        && e.fmt == ts.fmt
                        && e.data.len() == ts.stream_size
                        && res_dir_off + ts.stream_offset + ts.stream_size <= res_dir_end
                })
                .collect();
            if meta_hits.is_empty() {
                continue;
            }
            let read_start = res_dir_off + ts.stream_offset;
            let read_end = read_start + ts.stream_size;
            let mut orig_tex = vec![0u8; ts.stream_size];
            let mut cur_blk_off = 0usize;
            for (bi, bk) in bundle.blocks.iter().enumerate() {
                let blk_end = cur_blk_off + bk.u_size;
                let ov_start = cur_blk_off.max(read_start);
                let ov_end = blk_end.min(read_end);
                if ov_start < ov_end {
                    if !block_cache.contains_key(&bi) {
                        block_cache.insert(bi, bundle.read_block(bi)?);
                    }
                    orig_tex[(ov_start - read_start)..(ov_end - read_start)]
                        .copy_from_slice(&block_cache[&bi][(ov_start - cur_blk_off)..(ov_end - cur_blk_off)]);
                }
                cur_blk_off = blk_end;
            }
            let h = fnv1a64(&orig_tex);
            if let Some(hit) = meta_hits.into_iter().find(|e| e.orig_hash == h) {
                matched.push((read_start, &hit.data));
            }
        }
        if !matched.is_empty() {
            let mut dirty_blocks: HashMap<usize, Vec<u8>> = HashMap::new();
            for &(abs_u_off, src) in &matched {
                let write_end = abs_u_off + src.len();
                let mut cur_blk_off = 0usize;
                for (bi, bk) in bundle.blocks.iter().enumerate() {
                    let blk_end = cur_blk_off + bk.u_size;
                    let ov_start = cur_blk_off.max(abs_u_off);
                    let ov_end = blk_end.min(write_end);
                    if ov_start < ov_end {
                        if !dirty_blocks.contains_key(&bi) {
                            let base = if let Some(c) = block_cache.get(&bi) {
                                c.clone()
                            } else {
                                bundle.read_block(bi)?
                            };
                            dirty_blocks.insert(bi, base);
                        }
                        dirty_blocks.get_mut(&bi).unwrap()[(ov_start - cur_blk_off)..(ov_end - cur_blk_off)]
                            .copy_from_slice(&src[(ov_start - abs_u_off)..(ov_end - abs_u_off)]);
                    }
                    cur_blk_off = blk_end;
                }
            }
            let new_sub = repack_unitycn_subbundle_exact(&out, sub_off, &bundle, &dirty_blocks, None)
                .map_err(|e| format!("{} (sub_off={})", e, sub_off))?;
            if new_sub.len() != fsize {
                return Err(format!("UI image sub-bundle size mismatch ({} != {})", new_sub.len(), fsize));
            }
            out[sub_off..sub_off + fsize].copy_from_slice(&new_sub);
            sub_count += 1;
            tex_count += matched.len();
        }
        pos = sub_off + fsize.max(8);
    }
    Ok((out, sub_count, tex_count))
}

fn apply_pc_ui_images<L>(
    game_dir: &Path,
    bak_dir: &Path,
    lang: PatchLang,
    state_file: &mut PatchStateFile,
    log: &mut L,
) -> Result<(), String>
where
    L: FnMut(&str, LogLevel),
{
    let pack = load_rzimg_pack(lang)?;
    let target_img_lang = match lang {
        PatchLang::Id => "ui_images_id",
        PatchLang::En => "ui_images_en",
    };
    let mut new_states = Vec::with_capacity(PC_UI_IMAGE_SPECS.len());
    let mut total_subs = 0usize;
    let mut total_texs = 0usize;

    for &(rel_path, fname) in PC_UI_IMAGE_SPECS {
        let target = game_dir.join(rel_path);
        if !target.is_file() {
            log(&format!("  [SKIP] Optional UI image bundle missing: {}", rel_path), LogLevel::Warn);
            continue;
        }
        let bak = bak_dir.join(format!("{}.original", fname));
        let prev_state = state_file
            .ui_image_bundles
            .iter()
            .find(|b| b.file_name == fname)
            .cloned()
            .unwrap_or_default();
        let orig_sha = ensure_backup_v2(&target, &bak, fname, &prev_state, &[], &[], log)?;
        let cur_sha = sha256_file(&target)?;
        if prev_state.lang == target_img_lang
            && !prev_state.patched_sha.is_empty()
            && cur_sha.eq_ignore_ascii_case(&prev_state.patched_sha)
        {
            new_states.push(prev_state);
            log(&format!("  [IMG OK] {} already matches {} pack.", fname, target_img_lang), LogLevel::Ok);
            continue;
        }
        let cur_buf = fs::read(&target).map_err(|e| format!("Read UI image target {} failed: {}", fname, e))?;
        let (out_buf, sub_cnt, tex_cnt) = patch_bundle_ui_images_bytes(&cur_buf, &pack)?;
        if out_buf.len() != cur_buf.len() {
            return Err(format!("UI image target {} size mismatch ({} != {})", fname, out_buf.len(), cur_buf.len()));
        }
        write_exclusive_verified(&target, &out_buf, &bak)?;
        let post_sha = sha256_file(&target)?;
        new_states.push(BundlePatchState {
            file_name: fname.to_string(),
            sub_offset: 0,
            lang: target_img_lang.into(),
            custom_code: rel_path.to_string(),
            orig_sha: if orig_sha.is_empty() { prev_state.orig_sha } else { orig_sha },
            patched_sha: post_sha.clone(),
            matched_count: tex_cnt,
        });
        total_subs += sub_cnt;
        total_texs += tex_cnt;
        log(
            &format!(
                "  [IMG OK] {} ({}) — {} textures across {} sub-bundles (0B delta, SHA256={}...)",
                fname,
                lang.short_code(),
                tex_cnt,
                sub_cnt,
                &post_sha[..12]
            ),
            LogLevel::Ok,
        );
    }
    state_file.ui_image_bundles = new_states;
    log(
        &format!(
            "  Translated UI Images ({} · PC Test) active across {} bundle container(s) ({} textures / {} sub-bundles updated).",
            lang.short_code(),
            state_file.ui_image_bundles.len(),
            total_texs,
            total_subs
        ),
        LogLevel::Ok,
    );
    Ok(())
}

fn restore_pc_ui_images<L>(
    game_dir: &Path,
    bak_dir: &Path,
    state_file: &mut PatchStateFile,
    log: &mut L,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
{
    let mut restored = 0usize;
    for &(rel_path, fname) in PC_UI_IMAGE_SPECS {
        let target = game_dir.join(rel_path);
        let bak = bak_dir.join(format!("{}.original", fname));
        if !target.is_file() || !bak.is_file() {
            continue;
        }
        if fs::metadata(&target).map(|m| m.len()).ok() != fs::metadata(&bak).map(|m| m.len()).ok() {
            continue;
        }
        let bak_sha = sha256_file(&bak)?;
        let cur_sha = sha256_file(&target)?;
        if !cur_sha.eq_ignore_ascii_case(&bak_sha) {
            let bak_bytes = fs::read(&bak)
                .map_err(|e| format!("Read UI image backup {} failed: {}", fname, e))?;
            write_exclusive_verified(&target, &bak_bytes, &target)?;
            let post_sha = sha256_file(&target)?;
            if !post_sha.eq_ignore_ascii_case(&bak_sha) {
                return Err(format!("UI image rollback SHA-256 mismatch for {}", fname));
            }
            log(
                &format!("  [RESTORED IMG] {} -> Original JP (SHA256={}...)", fname, &post_sha[..12]),
                LogLevel::Ok,
            );
            restored += 1;
        }
    }
    state_file.ui_image_bundles.clear();
    Ok(restored)
}

fn patch_static_pkg<L, P>(
    game_dir: &Path,
    bak_dir: &Path,
    state_file: &mut PatchStateFile,
    lang: PatchLang,
    custom: Option<&CustomPack>,
    font_mode: FontMode,
    log: &mut L,
    on_sub: &mut P,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, &str),
{
    let target = game_dir.join(STATIC_PKG_REL);
    let fname = "6pq4a7hlp7zidu91dvvww.r";
    let bak = bak_dir.join("6pq4a7hlp7zidu91dvvww.r.original");
    if !target.is_file() {
        return Err(format!("StaticPackage bundle not found: {:?}", target));
    }
    let orig_sha = ensure_backup_v2(
        &target,
        &bak,
        fname,
        &state_file.static_pkg,
        &[STATIC_PKG_EN_SHA],
        &[STATIC_PKG_ID_SHA],
        log,
    )?;
    if font_mode == FontMode::Default
        && state_file.font_mode != "barlow"
        && check_no_backup_switch_guard_v2(
            &target,
            &bak,
            fname,
            lang,
            custom,
            &state_file.static_pkg,
            &[STATIC_PKG_EN_SHA],
            &[STATIC_PKG_ID_SHA],
        )?
    {
        log(
            &format!("  Startup StaticPackage already matches {} (113 strings).", lang.short_code()),
            LogLevel::Ok,
        );
        on_sub(113, "StaticPackage already up-to-date");
        return Ok(113);
    }
    let src_path = if bak.is_file() { &bak } else { &target };
    let code = custom.map(|c| c.meta.code.as_str()).unwrap_or_else(|| lang.short_code());

    let effective_base = match custom {
        Some(c) => c.base,
        None => match lang {
            PatchLang::En => CustomBase::En,
            PatchLang::Id => CustomBase::Id,
        },
    };
    let builtin_dict = match effective_base {
        CustomBase::En => load_string_dict(EMBED_BUILTIN_EN_GZ)?,
        CustomBase::Id => load_string_dict(EMBED_BUILTIN_ID_GZ)?,
        CustomBase::Jp => HashMap::new(),
    };
    let orig_buf = fs::read(src_path).map_err(|e| format!("Read StaticPackage failed: {}", e))?;
    on_sub(0, "Decrypting StaticPackage (updatableBuiltInLangString)...");
    let bundle = UnityCnBundle::parse(&orig_buf, 0)?;
    let tag = b"updatableBuiltInLangString";
    // Try Block #5 first, fallback to scanning all blocks if future client moves it
    let mut target_blk_idx = None;
    let mut blk5 = Vec::new();
    let mut tag_pos = 0usize;
    let order: Vec<usize> = std::iter::once(5)
        .filter(|&i| i < bundle.blocks.len())
        .chain((0..bundle.blocks.len()).filter(|&i| i != 5))
        .collect();
    for idx in order {
        if let Ok(b) = bundle.read_block(idx) {
            if let Some(pos) = find_bytes(&b, tag) {
                target_blk_idx = Some(idx);
                blk5 = b;
                tag_pos = pos;
                break;
            }
        }
    }
    let Some(blk_idx) = target_blk_idx else {
        log("  [WARN] updatableBuiltInLangString not found in StaticPackage; skipping gracefully.", LogLevel::Warn);
        return Ok(0);
    };

    let len_off = align4(tag_pos + tag.len());
    let csv_byte_len = read_i32_le(&blk5, len_off) as usize;
    let csv_data_off = len_off + 4;
    let has_bom = blk5[csv_data_off..csv_data_off + 3] == [0xEF, 0xBB, 0xBF];
    let csv_text = String::from_utf8_lossy(
        &blk5[csv_data_off + if has_bom { 3 } else { 0 }..csv_data_off + csv_byte_len],
    )
    .into_owned();

    let mut rows = parse_csv(&csv_text);
    let cht_idx = rows[0].iter().position(|x| x == "cht");
    let kr_idx = rows[0].iter().position(|x| x == "kr");
    let en_idx = rows[0].iter().position(|x| x == "en").ok_or("No 'en' column")?;
    let jp_idx = rows[0].iter().position(|x| x == "jp").ok_or("No 'jp' column")?;
    let mut replaced = 0usize;
    let clear_extra_cols = effective_base == CustomBase::Id
        || custom.map(|c| !c.builtin.is_empty()).unwrap_or(false);
    for r in rows.iter_mut().skip(1) {
        if r.len() <= jp_idx || r[0].is_empty() {
            continue;
        }
        if let Some(custom_val) = custom.and_then(|c| c.builtin.get(&r[0])) {
            if !custom_val.is_empty() {
                if clear_extra_cols {
                    r[en_idx] = custom_val.clone();
                    if let Some(ci) = cht_idx {
                        if ci < r.len() {
                            r[ci].clear();
                        }
                    }
                    if let Some(ki) = kr_idx {
                        if ki < r.len() {
                            r[ki].clear();
                        }
                    }
                }
                r[jp_idx] = custom_val.clone();
                replaced += 1;
                continue;
            }
        }
        let val = match effective_base {
            CustomBase::En => {
                let mut v = r[en_idx].trim().to_string();
                if v.is_empty() || has_cjk(&v) {
                    if let Some(fb) = builtin_dict.get(&r[0]) {
                        v = fb.clone();
                    }
                }
                v
            }
            CustomBase::Id => {
                if let Some(id_val) = builtin_dict.get(&r[0]) {
                    id_val.clone()
                } else {
                    r[en_idx].trim().to_string()
                }
            }
            CustomBase::Jp => String::new(),
        };
        if !val.is_empty() && !has_cjk(&val) {
            if clear_extra_cols {
                r[en_idx] = val.clone();
                if let Some(ci) = cht_idx {
                    if ci < r.len() {
                        r[ci].clear();
                    }
                }
                if let Some(ki) = kr_idx {
                    if ki < r.len() {
                        r[ki].clear();
                    }
                }
            }
            r[jp_idx] = val;
            replaced += 1;
        }
    }

    let mut out_csv_str = String::new();
    for r in &rows {
        for (j, f) in r.iter().enumerate() {
            if j > 0 {
                out_csv_str.push(',');
            }
            out_csv_str.push_str(&serialize_csv_field(f));
        }
        out_csv_str.push('\n');
    }
    let body = out_csv_str.as_bytes();
    let total_len = body.len() + if has_bom { 3 } else { 0 };
    if total_len > csv_byte_len {
        return Err(format!("Rebuilt CSV larger than slot ({} > {})", total_len, csv_byte_len));
    }
    let mut new_csv = vec![0x0Au8; csv_byte_len];
    let wp = if has_bom {
        new_csv[0..3].copy_from_slice(&[0xEF, 0xBB, 0xBF]);
        3
    } else {
        0
    };
    new_csv[wp..wp + body.len()].copy_from_slice(body);
    blk5[csv_data_off..csv_data_off + csv_byte_len].copy_from_slice(&new_csv);

    let out_buf = if font_mode == FontMode::Barlow {
        on_sub(replaced, "Injecting Barlow Semi Condensed UI font (exact-size)...");
        apply_barlow_font_to_static_pkg_bytes(&orig_buf, &bundle, blk_idx, blk5, log)?
    } else {
        on_sub(replaced, &format!("Compressing (LZ4HC exact) & UnityCN encrypting Block #{}...", blk_idx));
        let blk5_info = &bundle.blocks[blk_idx];
        let mut comp5 = lz4_compress_exact(&blk5, blk5_info.c_size, 1024)?;
        if (blk5_info.flags & 0x100) != 0 {
            bundle.cipher.encrypt_block_in_place(&mut comp5, blk_idx);
        }

        let mut buf = orig_buf.clone();
        buf[blk5_info.file_offset..blk5_info.file_offset + comp5.len()].copy_from_slice(&comp5);

        // Round-trip verify Block
        let v_bundle = UnityCnBundle::parse(&buf, 0)?;
        let v_blk5 = v_bundle.read_block(blk_idx)?;
        if v_blk5 != blk5 {
            return Err("StaticPackage round-trip verification failed".into());
        }
        buf
    };

    write_exclusive_verified(&target, &out_buf, &bak)?;
    let post_sha = sha256_file(&target)?;
    state_file.static_pkg = BundlePatchState {
        file_name: fname.to_string(),
        sub_offset: 0,
        lang: state_tag_for(lang, custom),
        custom_code: custom.map(|c| c.meta.code.clone()).unwrap_or_default(),
        orig_sha: if orig_sha.is_empty() { state_file.static_pkg.orig_sha.clone() } else { orig_sha },
        patched_sha: post_sha.clone(),
        matched_count: replaced,
    };
    log(
        &format!(
            "  Startup StaticPackage [{}] installed & verified! Rewritten={}, SHA256={}",
            code,
            replaced,
            post_sha
        ),
        LogLevel::Ok,
    );
    on_sub(replaced, &format!("StaticPackage verified ({} strings)", replaced));
    Ok(replaced)
}

fn patch_resources_assets<L, P>(
    game_dir: &Path,
    bak_dir: &Path,
    state_file: &mut PatchStateFile,
    lang: PatchLang,
    custom: Option<&CustomPack>,
    font_mode: FontMode,
    log: &mut L,
    on_sub: &mut P,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, &str),
{
    let target = game_dir.join(RESOURCES_REL);
    let fname = "resources.assets";
    let bak = bak_dir.join("resources.assets.original");
    if !target.is_file() {
        return Err(format!("resources.assets not found: {:?}", target));
    }
    let orig_sha = ensure_backup_v2(
        &target,
        &bak,
        fname,
        &state_file.resources,
        RESOURCES_KNOWN_EN_SHAS,
        &[RESOURCES_ID_SHA],
        log,
    )?;
    if font_mode == FontMode::Default
        && state_file.font_mode != "barlow"
        && check_no_backup_switch_guard_v2(
            &target,
            &bak,
            fname,
            lang,
            custom,
            &state_file.resources,
            &[RESOURCES_EN_SHA],
            &[RESOURCES_ID_SHA],
        )?
    {
        log(
            &format!("  resources.assets already matches {} (358 strings).", lang.short_code()),
            LogLevel::Ok,
        );
        on_sub(358, "resources.assets already up-to-date");
        return Ok(358);
    }

    let src_path = if bak.is_file() { &bak } else { &target };
    let effective_base = match custom {
        Some(c) => c.base,
        None => match lang {
            PatchLang::En => CustomBase::En,
            PatchLang::Id => CustomBase::Id,
        },
    };
    if effective_base == CustomBase::Jp {
        let mut orig_buf = fs::read(src_path).map_err(|e| format!("Read resources.assets failed: {}", e))?;
        if font_mode == FontMode::Barlow {
            let ttf_med = gunzip(EMBED_FONT_BARLOW_MED_GZ)?;
            let supported = parse_ttf_cmap_unicodes(&ttf_med)?;
            let _ = patch_raw_sf_fonts(&mut orig_buf, &["sdf_a00", "fallback_sdf_a00"], &[], &supported);
        }
        write_exclusive_verified(&target, &orig_buf, &bak)?;
        let post_sha = sha256_bytes(&orig_buf);
        state_file.resources = BundlePatchState {
            file_name: fname.to_string(),
            sub_offset: 0,
            lang: "original".into(),
            custom_code: String::new(),
            orig_sha: if orig_sha.is_empty() { state_file.resources.orig_sha.clone() } else { orig_sha },
            patched_sha: if font_mode == FontMode::Barlow { post_sha } else { String::new() },
            matched_count: 0,
        };
        log(
            "  resources.assets kept as Original JP (custom pack base=jp).",
            LogLevel::Info,
        );
        on_sub(0, "resources.assets kept as Original JP");
        return Ok(0);
    }

    let (diff_gz, expected_sha, base_code) = match effective_base {
        CustomBase::En => (EMBED_RESOURCES_DIFF_EN_GZ, RESOURCES_EN_SHA, "EN"),
        CustomBase::Id => (EMBED_RESOURCES_DIFF_ID_GZ, RESOURCES_ID_SHA, "ID"),
        CustomBase::Jp => unreachable!(),
    };
    let diff = gunzip(diff_gz)?;
    let expected_size = read_u32_le(&diff, 0) as usize;
    let span_count = read_u32_le(&diff, 4) as usize;

    let mut out_buf = fs::read(src_path).map_err(|e| format!("Read resources.assets failed: {}", e))?;
    if out_buf.len() != expected_size {
        log(
            &format!(
                "  [WARN] resources.assets size changed ({} != {}) — safely skipped (core 99.5% localization intact).",
                out_buf.len(),
                expected_size
            ),
            LogLevel::Warn,
        );
        on_sub(0, "resources.assets skipped (binary changed)");
        return Ok(0);
    }
    let mut p = 8usize;
    for _ in 0..span_count {
        let off = read_u32_le(&diff, p) as usize;
        let len = read_u32_le(&diff, p + 4) as usize;
        p += 8;
        out_buf[off..off + len].copy_from_slice(&diff[p..p + len]);
        p += len;
    }

    let cand_sha = sha256_bytes(&out_buf);
    if !expected_sha.is_empty() && !cand_sha.eq_ignore_ascii_case(expected_sha) {
        log(
            &format!(
                "  [WARN] resources.assets layout differs (SHA256={}) — safely skipped.",
                &cand_sha[..12]
            ),
            LogLevel::Warn,
        );
        on_sub(0, "resources.assets skipped (layout changed)");
        return Ok(0);
    }
    let final_sha = if font_mode == FontMode::Barlow {
        let ttf_med = gunzip(EMBED_FONT_BARLOW_MED_GZ)?;
        let supported = parse_ttf_cmap_unicodes(&ttf_med)?;
        let (red, _) = patch_raw_sf_fonts(&mut out_buf, &["sdf_a00", "fallback_sdf_a00"], &[], &supported)?;
        log(
            &format!("  UI Font [Barlow] applied to resources.assets sdf_a00 ({} glyphs redirected).", red),
            LogLevel::Ok,
        );
        sha256_bytes(&out_buf)
    } else {
        cand_sha
    };
    write_exclusive_verified(&target, &out_buf, &bak)?;
    state_file.resources = BundlePatchState {
        file_name: fname.to_string(),
        sub_offset: 0,
        lang: state_tag_for(lang, custom),
        custom_code: custom.map(|c| c.meta.code.clone()).unwrap_or_default(),
        orig_sha: if orig_sha.is_empty() { state_file.resources.orig_sha.clone() } else { orig_sha },
        patched_sha: final_sha.clone(),
        matched_count: RESOURCES_STRINGS,
    };
    log(
        &format!(
            "  resources.assets [{}] installed & verified! Rewritten=358, SHA256={}",
            base_code,
            final_sha
        ),
        LogLevel::Ok,
    );
    on_sub(358, "resources.assets verified (358 strings)");
    Ok(358)
}

pub fn rollback_to_original<L, P>(
    game_dir: &Path,
    news_cache_dir: Option<&Path>,
    log: L,
    on_progress: P,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, usize, &str),
{
    ensure_no_running_game_processes("rollback")?;
    rollback_to_original_inner(game_dir, news_cache_dir, log, on_progress)
}

pub fn rollback_to_original_for_selftest<L, P>(
    game_dir: &Path,
    news_cache_dir: Option<&Path>,
    log: L,
    on_progress: P,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, usize, &str),
{
    rollback_to_original_inner(game_dir, news_cache_dir, log, on_progress)
}

fn restore_pc_bundles_to_original<L, P>(
    game_dir: &Path,
    bak_dir: &Path,
    targets: &[TargetStatus],
    state_file: &mut PatchStateFile,
    only_patched_matching_size: bool,
    log: &mut L,
    on_progress: &mut P,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, usize, &str),
{
    let total = targets.len();
    let mut restored = 0usize;

    for (i, t) in targets.iter().enumerate() {
        let full = game_dir.join(&t.rel_path);
        let bak = bak_dir.join(&t.backup_name);
        on_progress(i, total, &format!("Restoring {}...", t.name));

        if t.backup_name.is_empty() || !bak.is_file() {
            if !only_patched_matching_size {
                log(&format!("  [SKIP] No backup found for {} ({})", t.name, t.backup_name), LogLevel::Warn);
            }
            continue;
        }
        if !full.is_file() {
            if !only_patched_matching_size {
                log(&format!("  [SKIP] Target missing: {}", t.rel_path), LogLevel::Warn);
            }
            continue;
        }
        if only_patched_matching_size {
            if t.state == "original" {
                continue;
            }
            if fs::metadata(&full).map(|m| m.len()).ok() != fs::metadata(&bak).map(|m| m.len()).ok() {
                continue;
            }
        }
        let bak_sha = sha256_file(&bak)?;
        let cur_sha = sha256_file(&full)?;
        if !cur_sha.eq_ignore_ascii_case(&bak_sha) {
            let bak_bytes = fs::read(&bak).map_err(|e| format!("Read backup failed: {}", e))?;
            write_exclusive_verified(&full, &bak_bytes, &full)?;
            let post_sha = sha256_file(&full)?;
            if !post_sha.eq_ignore_ascii_case(&bak_sha) {
                return Err(format!("Rollback SHA-256 verification failed for {}", t.name));
            }
            log(
                &format!("  [RESTORED] {} -> Original JP (SHA256={}...)", t.name, &post_sha[..16]),
                LogLevel::Ok,
            );
        } else {
            log(&format!("  [OK] {} is already Original JP.", t.name), LogLevel::Ok);
        }
        let st_entry = match t.id.as_str() {
            "vstring" => Some(&mut state_file.vstring),
            "static_ui" => Some(&mut state_file.static_ui),
            "static_pkg" => Some(&mut state_file.static_pkg),
            "resources" => Some(&mut state_file.resources),
            _ => None,
        };
        if let Some(st) = st_entry {
            st.lang = "original".into();
            st.custom_code.clear();
            st.patched_sha.clear();
            st.orig_sha = bak_sha;
        }
        restored += 1;
    }
    let restored_fonts = restore_pc_extra_barlow_fonts(game_dir, bak_dir, state_file, log)?;
    if restored_fonts > 0 {
        log(
            &format!("  Restored {} PC UI font package(s) -> Original JP.", restored_fonts),
            LogLevel::Ok,
        );
    }
    let restored_imgs = restore_pc_ui_images(game_dir, bak_dir, state_file, log)?;
    if restored_imgs > 0 {
        log(
            &format!("  Restored {} PC UI image package(s) -> Original JP.", restored_imgs),
            LogLevel::Ok,
        );
    }
    state_file.font_mode = "default".into();
    state_file.ui_images_mode = false;
    save_patch_state(bak_dir, state_file);
    Ok(restored)
}

fn rollback_to_original_inner<L, P>(
    game_dir: &Path,
    news_cache_dir: Option<&Path>,
    mut log: L,
    mut on_progress: P,
) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, usize, &str),
{
    let bak_dir = game_dir.join("_ENPatchBackup");
    let targets = scan_game_folder(game_dir, |_, _| {});
    let total = targets.len();
    let mut state_file = load_patch_state(&bak_dir);
    log("=== Starting Rollback to Original JP ===", LogLevel::Warn);
    let restored = restore_pc_bundles_to_original(
        game_dir,
        &bak_dir,
        &targets,
        &mut state_file,
        false,
        &mut log,
        &mut on_progress,
    )?;

    if let Some(cache_dir) = news_cache_dir {
        match rollback_news_cache(cache_dir, &mut log) {
            Ok(n) if n > 0 => {
                log(
                    &format!("  [RESTORED] Cached News ({} announcements) -> Original JP", n),
                    LogLevel::Ok,
                );
            }
            Ok(_) => {}
            Err(e) => {
                log(&format!("  [WARN] News cache rollback skipped: {}", e), LogLevel::Warn);
            }
        }
    }

    on_progress(total, total, &format!("Rollback complete ({}/{} restored).", restored, total));
    log(&format!("=== Rollback complete! Restored {}/{} targets to Original JP ===", restored, total), LogLevel::Ok);
    Ok(restored)
}

// ---------- Cached In-Game News / Announcements (BestHTTP HTTPCache + Library v3) ----------

pub fn default_news_cache_dir() -> Result<PathBuf, String> {
    let home = std::env::var_os("USERPROFILE")
        .ok_or_else(|| "USERPROFILE environment variable not found".to_string())?;
    Ok(PathBuf::from(home)
        .join("AppData")
        .join("LocalLow")
        .join("YostarJP")
        .join("AzurPromiliaJP"))
}

struct NewsLibEntry {
    hash: Option<String>,
    hex_name: String,
    body_len_off: usize,
    body_len: usize,
}

fn read_7bit_str(buf: &[u8], p: &mut usize) -> Result<String, String> {
    let mut len = 0usize;
    let mut shift = 0u32;
    loop {
        if *p >= buf.len() {
            return Err("Unexpected EOF while reading 7-bit string length".into());
        }
        let b = buf[*p];
        *p += 1;
        len |= ((b & 0x7F) as usize) << shift;
        if (b & 0x80) == 0 {
            break;
        }
        shift += 7;
        if shift > 28 {
            return Err("Corrupt 7-bit string length in Library".into());
        }
    }
    if *p + len > buf.len() {
        return Err("Unexpected EOF while reading 7-bit string payload".into());
    }
    let s = String::from_utf8_lossy(&buf[*p..*p + len]).into_owned();
    *p += len;
    Ok(s)
}

fn extract_announcement_hash(url: &str) -> Option<String> {
    let lower = url.to_ascii_lowercase();
    let marker = "announcement/prod/";
    let idx = lower.find(marker)?;
    let rest = &lower[idx + marker.len()..];
    let suffix = "/index.html";
    let end = rest.find(suffix)?;
    let hash = &rest[..end];
    if hash.len() == 32 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(hash.to_string())
    } else {
        None
    }
}

fn parse_httpcache_library(buf: &[u8]) -> Result<Vec<NewsLibEntry>, String> {
    if buf.len() < 16 {
        return Err("Library file too small".into());
    }
    let ver = read_i32_le(buf, 0);
    if ver != 3 {
        return Err(format!("Unsupported HTTP cache Library version: {}", ver));
    }
    let cnt = read_i32_le(buf, 12) as usize;
    let mut p = 16usize;
    let mut out = Vec::with_capacity(cnt);
    for _ in 0..cnt {
        let url = read_7bit_str(buf, &mut p)?;
        if p + 8 + 4 + 17 + 8 > buf.len() {
            return Err("Library entry truncated before metadata".into());
        }
        p += 8; // LastAccess
        let body_len_off = p;
        let body_len = read_i32_le(buf, p) as usize;
        p += 4;
        p += 17; // ver3 reserved bytes
        let mapped_idx = u64::from_le_bytes([
            buf[p],
            buf[p + 1],
            buf[p + 2],
            buf[p + 3],
            buf[p + 4],
            buf[p + 5],
            buf[p + 6],
            buf[p + 7],
        ]);
        p += 8;
        let _etag = read_7bit_str(buf, &mut p)?;
        let _last_mod = read_7bit_str(buf, &mut p)?;
        if p + 41 > buf.len() {
            return Err("Library entry truncated in footer timestamps".into());
        }
        p += 41; // Expires(8) + Age(8) + MaxAge(8) + Date(8) + MustRevalidate(1) + Received(8)
        out.push(NewsLibEntry {
            hash: extract_announcement_hash(&url),
            hex_name: format!("{:X}", mapped_idx),
            body_len_off,
            body_len,
        });
    }
    if p != buf.len() {
        return Err(format!("Library parse length mismatch ({} != {})", p, buf.len()));
    }
    Ok(out)
}

fn find_http_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn update_http_content_length(hdr_bytes: &[u8], new_len: usize) -> Vec<u8> {
    let hdr_str = String::from_utf8_lossy(hdr_bytes);
    let is_gzip = hdr_str
        .lines()
        .any(|l| l.to_ascii_lowercase().starts_with("content-encoding:") && l.to_ascii_lowercase().contains("gzip"));
    if is_gzip {
        return hdr_bytes.to_vec();
    }
    let mut lines: Vec<String> = hdr_str.split("\r\n").map(|s| s.to_string()).collect();
    for line in &mut lines {
        if line.to_ascii_lowercase().starts_with("content-length:") {
            *line = format!("Content-Length: {}", new_len);
        }
    }
    lines.join("\r\n").into_bytes()
}

pub fn patch_news_cache<L, P>(
    cache_base: &Path,
    lang: PatchLang,
    log: L,
    on_progress: P,
) -> Result<(usize, usize), String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, usize, &str),
{
    ensure_no_running_game_processes("translating news")?;
    patch_news_cache_inner(cache_base, lang, log, on_progress)
}

pub fn patch_news_cache_for_selftest<L, P>(
    cache_base: &Path,
    lang: PatchLang,
    log: L,
    on_progress: P,
) -> Result<(usize, usize), String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, usize, &str),
{
    patch_news_cache_inner(cache_base, lang, log, on_progress)
}

fn patch_news_cache_inner<L, P>(
    cache_base: &Path,
    lang: PatchLang,
    mut log: L,
    mut on_progress: P,
) -> Result<(usize, usize), String>
where
    L: FnMut(&str, LogLevel),
    P: FnMut(usize, usize, &str),
{
    let lib_path = cache_base.join("Library");
    let hc_dir = cache_base.join("HTTPCache");
    if !lib_path.is_file() || !hc_dir.is_dir() {
        return Err(
            "News cache not found in AppData\\LocalLow. Open the in-game News/Announcements screen once, close the client, then click Translate News again."
                .into(),
        );
    }

    let dict = match lang {
        PatchLang::En => load_string_dict(EMBED_NEWS_EN_GZ)?,
        PatchLang::Id => load_string_dict(EMBED_NEWS_ID_GZ)?,
    };

    log(
        &format!("=== Starting Cached News Translation ({}) ===", lang.label()),
        LogLevel::Info,
    );
    let live_lib = fs::read(&lib_path).map_err(|e| format!("Read Library failed: {}", e))?;
    let entries = parse_httpcache_library(&live_lib)?;

    let matched_total = entries
        .iter()
        .filter(|e| e.hash.as_ref().map(|h| dict.contains_key(h)).unwrap_or(false))
        .count();
    if matched_total == 0 {
        return Err(
            "No matching cached announcement HTML pages found yet. Open the in-game Announcements once, close the client, and try again."
                .into(),
        );
    }

    let bak_dir = cache_base.join("_NewsPatchBackup");
    let bak_hc = bak_dir.join("HTTPCache");
    let bak_lib = bak_dir.join("Library");
    fs::create_dir_all(&bak_hc).map_err(|e| format!("Create news backup dir failed: {}", e))?;
    let mut synced_new_bak = false;
    let mut orig_bak_lib = live_lib.clone();
    for e in &entries {
        if e.hash.is_none() {
            continue;
        }
        let live_f = hc_dir.join(&e.hex_name);
        let bak_f = bak_hc.join(&e.hex_name);
        if !bak_f.is_file() && live_f.is_file() {
            if let Ok(raw) = fs::read(&live_f) {
                if let Some(he) = find_http_header_end(&raw) {
                    if has_cjk(&String::from_utf8_lossy(&raw[he + 4..])) {
                        let _ = fs::copy(&live_f, &bak_f);
                        synced_new_bak = true;
                    }
                }
            }
        }
        if bak_f.is_file() {
            if let Ok(raw_bak) = fs::read(&bak_f) {
                if let Some(he) = find_http_header_end(&raw_bak) {
                    write_i32_le(&mut orig_bak_lib, e.body_len_off, (raw_bak.len() - (he + 4)) as i32);
                }
            }
        }
    }
    if !bak_lib.is_file() || synced_new_bak {
        fs::write(&bak_lib, &orig_bak_lib).map_err(|e| format!("Backup Library failed: {}", e))?;
        log("  Saved verified original news cache backup in _NewsPatchBackup\\.", LogLevel::Ok);
    }

    let mut new_lib = live_lib.clone();
    let mut patched = 0usize;
    for e in &entries {
        let Some(hash) = e.hash.as_ref() else { continue };
        let Some(html) = dict.get(hash) else { continue };

        let bak_file = bak_hc.join(&e.hex_name);
        let live_file = hc_dir.join(&e.hex_name);
        let src_file = if bak_file.is_file() { &bak_file } else { &live_file };
        if !src_file.is_file() {
            continue;
        }
        let raw = fs::read(src_file).map_err(|err| format!("Read HC/{} failed: {}", e.hex_name, err))?;
        let hdr_end = find_http_header_end(&raw)
            .ok_or_else(|| format!("Missing HTTP header terminator in HC/{}", e.hex_name))?;

        let new_body = html.as_bytes();
        let new_hdr = update_http_content_length(&raw[..hdr_end], new_body.len());
        let mut out_buf = Vec::with_capacity(new_hdr.len() + 4 + new_body.len());
        out_buf.extend_from_slice(&new_hdr);
        out_buf.extend_from_slice(b"\r\n\r\n");
        out_buf.extend_from_slice(new_body);

        fs::write(&live_file, &out_buf)
            .map_err(|err| format!("Write HC/{} failed: {}", e.hex_name, err))?;
        write_i32_le(&mut new_lib, e.body_len_off, new_body.len() as i32);
        patched += 1;
        log(
            &format!(
                "  [{}] HC/{} ({}): {} B -> {} B",
                lang.short_code(),
                e.hex_name,
                &hash[..8],
                e.body_len,
                new_body.len()
            ),
            LogLevel::Diff,
        );
        on_progress(
            patched,
            matched_total,
            &format!("Translating News [{}]: {} / {}", lang.short_code(), patched, matched_total),
        );
    }

    fs::write(&lib_path, &new_lib).map_err(|e| format!("Write Library failed: {}", e))?;

    // Round-trip verify updated Library + HTTPCache body lengths
    let v_lib = fs::read(&lib_path).map_err(|e| format!("Verify read Library failed: {}", e))?;
    let v_entries = parse_httpcache_library(&v_lib)?;
    for e in &v_entries {
        if e.hash.is_some() {
            let raw = fs::read(hc_dir.join(&e.hex_name))
                .map_err(|err| format!("Verify read HC/{} failed: {}", e.hex_name, err))?;
            let he = find_http_header_end(&raw).ok_or("Verify header end missing")?;
            let actual = raw.len() - (he + 4);
            if actual != e.body_len {
                return Err(format!(
                    "News cache verification mismatch on HC/{}: {} != {}",
                    e.hex_name, actual, e.body_len
                ));
            }
        }
    }

    on_progress(
        patched,
        matched_total,
        &format!("News translated & verified ({}/{} in {})!", patched, matched_total, lang.short_code()),
    );
    log(
        &format!(
            "=== COMPLETE [News {}]! Patched & verified: {}/{} cached announcements ===",
            lang.label(),
            patched,
            matched_total
        ),
        LogLevel::Ok,
    );
    Ok((patched, matched_total))
}

pub fn rollback_news_cache<L>(cache_base: &Path, log: &mut L) -> Result<usize, String>
where
    L: FnMut(&str, LogLevel),
{
    let bak_dir = cache_base.join("_NewsPatchBackup");
    let bak_lib = bak_dir.join("Library");
    let bak_hc = bak_dir.join("HTTPCache");
    if !bak_lib.is_file() {
        return Ok(0);
    }
    let lib_path = cache_base.join("Library");
    let hc_dir = cache_base.join("HTTPCache");
    let orig_lib = fs::read(&bak_lib).map_err(|e| format!("Read news Library backup failed: {}", e))?;
    let entries = parse_httpcache_library(&orig_lib)?;
    let mut restored = 0usize;
    for e in &entries {
        let src = bak_hc.join(&e.hex_name);
        if src.is_file() {
            fs::copy(&src, hc_dir.join(&e.hex_name))
                .map_err(|err| format!("Restore HC/{} failed: {}", e.hex_name, err))?;
            restored += 1;
        }
    }
    fs::write(&lib_path, &orig_lib).map_err(|e| format!("Restore Library failed: {}", e))?;
    log(
        &format!("  Restored news Library + {} original HTML announcements.", restored),
        LogLevel::Info,
    );
    Ok(restored)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_universal_pc_r3219598_r3273853_and_android_r3219596() {
        let mut noop_log = |_: &str, _: LogLevel| {};
        let mut noop_prog = |_: usize, _: &str| {};

        // 1. PC r3219598 originals in ../backups/
        let pc_vs_old = Path::new("../backups/z5xzl3cg6ao0ilpbzykexg.r.original");
        let pc_ui_old = Path::new("../backups/yr49bxop0f3reujfsmyfca.r.original");
        if pc_vs_old.is_file() && pc_ui_old.is_file() {
            let vs_orig = fs::read(pc_vs_old).unwrap();
            let ui_orig = fs::read(pc_ui_old).unwrap();
            let (ui_off, ui_sz) = find_static_ui_subbundle_in_bytes(&ui_orig).expect("find r3219598 Static UI");
            assert_eq!(ui_off, 420062);
            assert_eq!(ui_sz, 83151);
            for lang in [PatchLang::En, PatchLang::Id] {
                let (vs_out, vs_cnt) = patch_vstring_universal_bytes(&vs_orig, lang, None, true, &mut noop_log, &mut noop_prog).unwrap();
                let (ui_out, ui_cnt) = patch_static_ui_bytes(&ui_orig, ui_off, lang, None, &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(vs_out.len(), vs_orig.len());
                assert_eq!(ui_out.len(), ui_orig.len());
                assert_eq!(vs_cnt, 74121);
                assert_eq!(ui_cnt, 3135);
                println!("PC_r3219598_{}_VSTRING={} (cnt={})", lang.short_code(), sha256_bytes(&vs_out), vs_cnt);
                println!("PC_r3219598_{}_STATIC_UI={} (cnt={})", lang.short_code(), sha256_bytes(&ui_out), ui_cnt);
            }
        }

        // 2. PC r3273853 hotfix originals in ../backups/r3273853/
        let pc_vs_new = Path::new("../backups/r3273853/heqmts9lcjdvbupu0x2wpg.r.original");
        let pc_ui_new = Path::new("../backups/r3273853/h3y7ujukwn9qbhoqhzkkg.r.original");
        if pc_vs_new.is_file() && pc_ui_new.is_file() {
            assert_eq!(probe_vstring_file(pc_vs_new), Some(1667303));
            let vs_orig = fs::read(pc_vs_new).unwrap();
            let ui_orig = fs::read(pc_ui_new).unwrap();
            let (ui_off, ui_sz) = find_static_ui_subbundle_in_bytes(&ui_orig).expect("find r3273853 Static UI");
            assert_eq!(ui_off, 420062);
            assert_eq!(ui_sz, 83081);
            assert!(is_static_ui_subbundle_jp(&ui_orig, ui_off));
            for lang in [PatchLang::En, PatchLang::Id] {
                let (vs_out, vs_cnt) = patch_vstring_universal_bytes(&vs_orig, lang, None, true, &mut noop_log, &mut noop_prog).unwrap();
                let (ui_out, ui_cnt) = patch_static_ui_bytes(&ui_orig, ui_off, lang, None, &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(vs_out.len(), vs_orig.len());
                assert_eq!(ui_out.len(), ui_orig.len());
                assert_eq!(vs_cnt, 76246);
                assert_eq!(ui_cnt, 3135);
                assert!(!is_static_ui_subbundle_jp(&ui_out, ui_off));
                println!("PC_r3273853_{}_VSTRING={} (cnt={})", lang.short_code(), sha256_bytes(&vs_out), vs_cnt);
                println!("PC_r3273853_{}_STATIC_UI={} (cnt={})", lang.short_code(), sha256_bytes(&ui_out), ui_cnt);
            }
        }

        // 2b. PC r3283940 hotfix Static UI in ../backups/r3283940/
        let pc_ui_3283 = Path::new("../backups/r3283940/l6id5lhgpsnucovamff5a.r.original");
        if pc_ui_3283.is_file() {
            let ui_orig = fs::read(pc_ui_3283).unwrap();
            let (ui_off, ui_sz) = find_static_ui_subbundle_in_bytes(&ui_orig).expect("find r3283940 Static UI");
            assert_eq!(ui_off, 420062);
            assert_eq!(ui_sz, 83081);
            assert!(is_static_ui_subbundle_jp(&ui_orig, ui_off));
            for lang in [PatchLang::En, PatchLang::Id] {
                let (ui_out, ui_cnt) = patch_static_ui_bytes(&ui_orig, ui_off, lang, None, &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(ui_out.len(), ui_orig.len());
                assert_eq!(ui_cnt, 3135);
                assert!(!is_static_ui_subbundle_jp(&ui_out, ui_off));
                println!("PC_r3283940_{}_STATIC_UI={} (cnt={})", lang.short_code(), sha256_bytes(&ui_out), ui_cnt);
            }
        }

        // 2c. PC r3299062 hotfix VStringPool in ../backups/r3299062/
        let pc_vs_3299 = Path::new("../backups/r3299062/2sgfgjqifruezn3teloqq.r.original");
        if pc_vs_3299.is_file() {
            assert_eq!(probe_vstring_file(pc_vs_3299), Some(1667310));
            let vs_orig = fs::read(pc_vs_3299).unwrap();
            for lang in [PatchLang::En, PatchLang::Id] {
                let (vs_out, vs_cnt) = patch_vstring_universal_bytes(&vs_orig, lang, None, true, &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(vs_out.len(), vs_orig.len());
                assert_eq!(vs_cnt, 76246);
                let mut h1 = vs_out[4120..4144].to_vec();
                xor_mmap_in_place(&mut h1, 4120, EMBED_MMAP_KEY);
                let hash_bytes = read_u32_le(&h1, 0) as usize;
                let str_sec_off = 4120 + hash_bytes;
                let mut sb = vs_out[str_sec_off..].to_vec();
                xor_mmap_in_place(&mut sb, str_sec_off, EMBED_MMAP_KEY);
                assert_eq!(read_u32_le(&sb, 16), 1667310);
                let read_s = |id: usize| -> String {
                    let abs_off = read_u32_le(&sb, 20 + id * 4) as usize;
                    let rel = abs_off - str_sec_off;
                    let slen = read_i32_le(&sb, rel) as usize;
                    String::from_utf8(sb[rel + 4..rel + 4 + slen].to_vec()).unwrap()
                };
                assert_eq!(read_s(1667303), "Assets/ResourcesAssets/WwiseData/Raw/Windows/jp/prologue_bank13.pck");
                assert_eq!(read_s(1667309), "jp/prologue_bank13.pck");
                let out_sha = sha256_bytes(&vs_out);
                let exp_sha = match lang {
                    PatchLang::En => "DCCC898A85FE97B2FE9B8FFBFBECF54513BEFF4CF4B23234875B0068047BF8C4",
                    PatchLang::Id => "7B6726F8019C02DE45DDED78E6FA2F158A90CFA45C1BF062C18926E560DAEDEC",
                };
                assert_eq!(out_sha, exp_sha);
                println!("PC_r3299062_{}_VSTRING={} (cnt={})", lang.short_code(), out_sha, vs_cnt);
            }
        }

        let pc_vs_3330 = Path::new("../backups/r3330236/jyr8qxgmluy9lgtxnza8jw.r");
        let pc_ui_3330 = Path::new("../backups/r3330236/qdfevq5hs3qgubrgdwoyua.r");
        if pc_vs_3330.is_file() && pc_ui_3330.is_file() {
            assert_eq!(probe_vstring_file(pc_vs_3330), Some(1667468));
            let vs_orig = fs::read(pc_vs_3330).unwrap();
            let ui_orig = fs::read(pc_ui_3330).unwrap();
            let (ui_off, ui_sz) = find_static_ui_subbundle_in_bytes(&ui_orig).expect("find r3330236 Static UI");
            assert_eq!(ui_off, 420062);
            assert_eq!(ui_sz, 83011);
            assert!(is_static_ui_subbundle_jp(&ui_orig, ui_off));
            for lang in [PatchLang::En, PatchLang::Id] {
                let (vs_out, vs_cnt) = patch_vstring_universal_bytes(&vs_orig, lang, None, true, &mut noop_log, &mut noop_prog).unwrap();
                let (ui_out, ui_cnt) = patch_static_ui_bytes(&ui_orig, ui_off, lang, None, &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(vs_out.len(), vs_orig.len());
                assert_eq!(ui_out.len(), ui_orig.len());
                assert_eq!(vs_cnt, 76394);
                assert_eq!(ui_cnt, 3135);
                assert!(!is_static_ui_subbundle_jp(&ui_out, ui_off));
                let mut h1 = vs_out[4120..4144].to_vec();
                xor_mmap_in_place(&mut h1, 4120, EMBED_MMAP_KEY);
                let str_sec_off = 4120 + read_u32_le(&h1, 0) as usize;
                let mut sb = vs_out[str_sec_off..].to_vec();
                xor_mmap_in_place(&mut sb, str_sec_off, EMBED_MMAP_KEY);
                let read_s = |id: usize| -> String {
                    let abs_off = read_u32_le(&sb, 20 + id * 4) as usize;
                    let rel = abs_off - str_sec_off;
                    let slen = read_i32_le(&sb, rel) as usize;
                    String::from_utf8(sb[rel + 4..rel + 4 + slen].to_vec()).unwrap()
                };
                match lang {
                    PatchLang::En => {
                        assert_eq!(read_s(637676), "Purple");
                        assert_eq!(read_s(637680), "Gold");
                        assert_eq!(read_s(650942), "Fire");
                        assert_eq!(read_s(636364), "Earth");
                        assert_eq!(read_s(636362), "Wood");
                        assert_eq!(read_s(650946), "Water");
                        assert_eq!(read_s(636357), "Lightning");
                        assert_eq!(read_s(650947), "Light");
                        assert_eq!(read_s(1000602), "Processing");
                    }
                    PatchLang::Id => {
                        assert_eq!(read_s(637676), "Ungu");
                        assert_eq!(read_s(637680), "Emas");
                        assert_eq!(read_s(650942), "Api");
                        assert_eq!(read_s(636364), "Tanah");
                        assert_eq!(read_s(636362), "Kayu");
                        assert_eq!(read_s(650946), "Air");
                        assert_eq!(read_s(636357), "Petir");
                        assert_eq!(read_s(650947), "Cahaya");
                        assert_eq!(read_s(1000602), "Pemrosesan");
                    }
                }
                let vs_sha = sha256_bytes(&vs_out);
                let ui_sha = sha256_bytes(&ui_out);
                let (exp_vs, exp_ui) = match lang {
                    PatchLang::En => (
                        "4249FA8168744E1BEF8B574C23EC852BA75373C165001ABB982367F60C9F072E",
                        "185E914C93A0C5B64C67B6DADB5DAD34C4054D7AE32C80F38FDC03687E5C87A8",
                    ),
                    PatchLang::Id => (
                        "8646D1FB314ADA0347B38C188F4CAC25890588227365744352BBBFF20A663889",
                        "EA164F338BC054C5B2B0D01EEDF6700C9746421D2AE4DD9200476B3C83CBEA61",
                    ),
                };
                assert_eq!(vs_sha, exp_vs);
                assert_eq!(ui_sha, exp_ui);
                println!("PC_r3330236_{}_VSTRING={} (cnt={})", lang.short_code(), vs_sha, vs_cnt);
                println!("PC_r3330236_{}_STATIC_UI={} (cnt={})", lang.short_code(), ui_sha, ui_cnt);
            }
        }

        let pc_vs_3386 = Path::new("../backups/r3386147/2ehfsggkj5zn2ax4j3za.r");
        if pc_vs_3386.is_file() {
            assert_eq!(probe_vstring_file(pc_vs_3386), Some(1668079));
            let vs_orig = fs::read(pc_vs_3386).unwrap();
            for lang in [PatchLang::En, PatchLang::Id] {
                let (vs_out, vs_cnt) = patch_vstring_universal_bytes(&vs_orig, lang, None, true, &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(vs_out.len(), vs_orig.len());
                assert_eq!(vs_cnt, 76956);
                let vs_sha = sha256_bytes(&vs_out);
                let exp_vs = match lang {
                    PatchLang::En => "251C7A26F6F1E856DB1D29FB8E52525BE0BCE0609F14D99575902760E7565385",
                    PatchLang::Id => "F8BBF9D36B52D6B09364B5CE1B75A3B870A41D111A368F3A75562D4FFC96E134",
                };
                assert_eq!(vs_sha, exp_vs);
                println!("PC_r3386147_{}_VSTRING={} (cnt={})", lang.short_code(), vs_sha, vs_cnt);
            }
        }

        let pc_vs_3421 = Path::new("../backups/r3421686/sz51p396fgnnjrwmhx9tyq.r");
        if pc_vs_3421.is_file() {
            assert_eq!(probe_vstring_file(pc_vs_3421), Some(1668120));
            let vs_orig = fs::read(pc_vs_3421).unwrap();
            for lang in [PatchLang::En, PatchLang::Id] {
                let (vs_out, vs_cnt) = patch_vstring_universal_bytes(&vs_orig, lang, None, true, &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(vs_out.len(), vs_orig.len());
                assert_eq!(vs_cnt, 76972);
                let mut h1 = vs_out[4120..4144].to_vec();
                xor_mmap_in_place(&mut h1, 4120, EMBED_MMAP_KEY);
                let str_sec_off = 4120 + read_u32_le(&h1, 0) as usize;
                let mut sb = vs_out[str_sec_off..].to_vec();
                xor_mmap_in_place(&mut sb, str_sec_off, EMBED_MMAP_KEY);
                let read_s = |id: usize| -> String {
                    let abs_off = read_u32_le(&sb, 20 + id * 4) as usize;
                    let rel = abs_off - str_sec_off;
                    let slen = read_i32_le(&sb, rel) as usize;
                    String::from_utf8(sb[rel + 4..rel + 4 + slen].to_vec()).unwrap()
                };
                match lang {
                    PatchLang::En => {
                        assert_eq!(read_s(652757), "Performer");
                        assert_eq!(read_s(669737), "Rock Plating");
                        assert_eq!(read_s(669804), "Ghostfire");
                        assert_eq!(read_s(1024432), "Bursting Fireball");
                        assert_eq!(read_s(1036322), "Oni Fire");
                        assert_eq!(read_s(932999), "Starborn");
                        assert_eq!(read_s(668792), "Physical DEF");
                        assert_eq!(read_s(986691), "Chen Dynasty");
                        assert_eq!(read_s(642747), "Mon");
                        assert_eq!(read_s(1559968), "Thu");
                        assert_eq!(read_s(1073857), "Forbidden Spell");
                    }
                    PatchLang::Id => {
                        assert_eq!(read_s(652757), "Pemusik");
                        assert_eq!(read_s(669737), "Lapisan Batu");
                        assert_eq!(read_s(669804), "Api Hantu");
                        assert_eq!(read_s(1024432), "Bola Api Ledak");
                        assert_eq!(read_s(1036322), "Api Oni");
                        assert_eq!(read_s(932999), "Starborn");
                        assert_eq!(read_s(668792), "DEF Fisik");
                        assert_eq!(read_s(986691), "Dinasti Chen");
                        assert_eq!(read_s(642747), "Senin");
                        assert_eq!(read_s(1559968), "Kamis");
                        assert_eq!(read_s(1073857), "Mantra Terlarang");
                    }
                }
                let vs_sha = sha256_bytes(&vs_out);
                let exp_vs = match lang {
                    PatchLang::En => "31D79DE59E2E46C26018268AA71468C79291ADCD5514A494720CAE26E3F4DDEA",
                    PatchLang::Id => "8214AF185C46F64FACA6D3A1765CA7BC086035B74FE2971130134DE82352B04F",
                };
                assert_eq!(vs_sha, exp_vs);
                println!("PC_r3421686_{}_VSTRING={} (cnt={})", lang.short_code(), vs_sha, vs_cnt);
            }
        }

        let pc_vs_3510 = Path::new("../backups/r3510740/ncyzlg8lnuikgnj4o9zwtw.r");
        if pc_vs_3510.is_file() {
            assert_eq!(probe_vstring_file(pc_vs_3510), Some(1695777));
            let vs_orig = fs::read(pc_vs_3510).unwrap();
            for lang in [PatchLang::En, PatchLang::Id] {
                let (vs_out, vs_cnt) = patch_vstring_universal_bytes(&vs_orig, lang, None, true, &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(vs_out.len(), vs_orig.len());
                assert_eq!(vs_cnt, 80927);
                let vs_sha = sha256_bytes(&vs_out);
                let exp_vs = match lang {
                    PatchLang::En => "28D4AA5C2262B642BAAE55AA909AA7EF95922AE088D0D7127DCC1FD76FD07598",
                    PatchLang::Id => "02067250AAAEF2088AE7AE78E5ECAF5978D33A2C138048A99E734AC240152492",
                };
                assert_eq!(vs_sha, exp_vs);
                println!("PC_r35107087_{}_VSTRING={} (cnt={})", lang.short_code(), vs_sha, vs_cnt);
            }
        }

        let pc_vs_3562 = Path::new("../backups/r35620693/futodiwdymk1u5kszj6w.r");
        if pc_vs_3562.is_file() {
            assert_eq!(probe_vstring_file(pc_vs_3562), Some(1695781));
            let vs_orig = fs::read(pc_vs_3562).unwrap();
            for lang in [PatchLang::En, PatchLang::Id] {
                let (vs_out, vs_cnt) = patch_vstring_universal_bytes(&vs_orig, lang, None, true, &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(vs_out.len(), vs_orig.len());
                assert_eq!(vs_cnt, 80927);
                let vs_sha = sha256_bytes(&vs_out);
                let exp_vs = match lang {
                    PatchLang::En => "DFC7BCF5F5E51FE725CDD67843B66CF036F6BB6F2C9CB0A97B9BE8B7A26FA182",
                    PatchLang::Id => "FE3DA3FCE10E2C5A716B98069D5982E751D595151A8D893BDA8F4B94545892E4",
                };
                assert_eq!(vs_sha, exp_vs);
                println!("PC_r35620693_{}_VSTRING={} (cnt={})", lang.short_code(), vs_sha, vs_cnt);
            }
        }

        let pc_vs_3607 = Path::new("../backups/r36073714/vloposkmugjanwktsvtwa.r");
        let pc_ui_3607 = Path::new("../backups/r36073714/tn6gmjhd75nmmsa0ib5exa.r");
        if pc_vs_3607.is_file() && pc_ui_3607.is_file() {
            assert_eq!(probe_vstring_file(pc_vs_3607), Some(1695888));
            let vs_orig = fs::read(pc_vs_3607).unwrap();
            let ui_orig = fs::read(pc_ui_3607).unwrap();
            let (ui_off, ui_sz) = find_static_ui_subbundle_in_bytes(&ui_orig).expect("find r36073714 Static UI");
            assert_eq!(ui_off, 420062);
            assert_eq!(ui_sz, 82990);
            assert!(is_static_ui_subbundle_jp(&ui_orig, ui_off));
            for lang in [PatchLang::En, PatchLang::Id] {
                let (vs_out, vs_cnt) = patch_vstring_universal_bytes(&vs_orig, lang, None, true, &mut noop_log, &mut noop_prog).unwrap();
                let (ui_out, ui_cnt) = patch_static_ui_bytes(&ui_orig, ui_off, lang, None, &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(vs_out.len(), vs_orig.len());
                assert_eq!(ui_out.len(), ui_orig.len());
                assert_eq!(vs_cnt, 80962);
                assert_eq!(ui_cnt, 3135);
                assert!(!is_static_ui_subbundle_jp(&ui_out, ui_off));
                let vs_sha = sha256_bytes(&vs_out);
                let ui_sha = sha256_bytes(&ui_out);
                let (exp_vs, exp_ui) = match lang {
                    PatchLang::En => (
                        "7A2665339EE9615F1063C3AA4C24243C2E55E0C438881A535411D1BC671C4A61",
                        "F59846D24169FEAF0CC7640AF8B04B72F350B9DF99A874E685FFA3104D778C1C",
                    ),
                    PatchLang::Id => (
                        "3AB0AA5C9B0470EF91D903346D46E0EAC4B8D08F66E3C62FC22B4507E2CB6507",
                        "24A4D3BC96E68E235119FFDFA7AAC7D79B3608076B42E5A4B8BE808234467A5B",
                    ),
                };
                assert_eq!(vs_sha, exp_vs);
                assert_eq!(ui_sha, exp_ui);
                println!("PC_r36073714_{}_VSTRING={} (cnt={})", lang.short_code(), vs_sha, vs_cnt);
                println!("PC_r36073714_{}_STATIC_UI={} (cnt={})", lang.short_code(), ui_sha, ui_cnt);
            }
        }

        let pc_vs_3634 = Path::new("../backups/r36345835/c3rqbbhyn3opcm5hhykd0q.r");
        if pc_vs_3634.is_file() {
            assert_eq!(probe_vstring_file(pc_vs_3634), Some(1695978));
            let vs_orig = fs::read(pc_vs_3634).unwrap();
            for lang in [PatchLang::En, PatchLang::Id] {
                let (vs_out, vs_cnt) = patch_vstring_universal_bytes(&vs_orig, lang, None, true, &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(vs_out.len(), vs_orig.len());
                assert_eq!(vs_cnt, 80969);
                let vs_sha = sha256_bytes(&vs_out);
                let exp_vs = match lang {
                    PatchLang::En => "B4EC8B3ED47CF8E97B66A11CD89CDFBEA444E722CA6900D41881E48E712449A3",
                    PatchLang::Id => "0D0822DCAF1206BBEB7CD208A76708AD18E203450C2E0450EC24631F87A648F7",
                };
                assert_eq!(vs_sha, exp_vs);
                println!("PC_r36345835_{}_VSTRING={} (cnt={})", lang.short_code(), vs_sha, vs_cnt);
            }
        }

        let pc_vs_3694 = Path::new("../backups/r36941668/x9b7yzhh5iiwkv5v6y2cpq.r");
        if pc_vs_3694.is_file() {
            assert_eq!(probe_vstring_file(pc_vs_3694), Some(1696005));
            let vs_orig = fs::read(pc_vs_3694).unwrap();
            for lang in [PatchLang::En, PatchLang::Id] {
                let (vs_out, vs_cnt) = patch_vstring_universal_bytes(&vs_orig, lang, None, true, &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(vs_out.len(), vs_orig.len());
                assert_eq!(vs_cnt, 80973);
                let vs_sha = sha256_bytes(&vs_out);
                let exp_vs = match lang {
                    PatchLang::En => "06020EA2C48BA8872C35D99E7017AB09E2CA75D95A6687A06C407CBC8D84EFD5",
                    PatchLang::Id => "F5D62AF0F20B58DB3BEDED444319C77E47287D47957341E77A79A1B103FBBDB5",
                };
                assert_eq!(vs_sha, exp_vs);
                println!("PC_r36941668_{}_VSTRING={} (cnt={})", lang.short_code(), vs_sha, vs_cnt);
            }
        }

        // 3. Android r3219596 originals in %LOCALAPPDATA%\RuzaLang\AndroidBackups\emulator-5554\
        if let Ok(la) = std::env::var("LOCALAPPDATA") {
            let bak = PathBuf::from(la).join(r"RuzaLang\AndroidBackups\emulator-5554");
            let an_vs = bak.join("1qnamndresrohzjhuvt2lw.r.original");
            let an_ui = bak.join("nibdvaxcnfh3en5bnvhtw.r.original");
            if an_vs.is_file() && an_ui.is_file() {
                let vs_orig = fs::read(&an_vs).unwrap();
                let ui_orig = fs::read(&an_ui).unwrap();
                let (ui_off, ui_sz) = find_static_ui_subbundle_in_bytes(&ui_orig).expect("find Android Static UI");
                assert_eq!(ui_off, 4200075);
                assert_eq!(ui_sz, 83151);
                for lang in [PatchLang::En, PatchLang::Id] {
                    let (vs_out, vs_cnt) = patch_android_vstring_bytes(&vs_orig, lang, None, &mut noop_log, &mut noop_prog).unwrap();
                    let (ui_out, ui_cnt) = patch_static_ui_bytes(&ui_orig, ui_off, lang, None, &mut noop_log, &mut noop_prog).unwrap();
                    assert_eq!(vs_out.len(), vs_orig.len());
                    assert_eq!(ui_out.len(), ui_orig.len());
                    assert_eq!(vs_cnt, 74126);
                    assert_eq!(ui_cnt, 3135);
                    println!("ANDROID_r3219596_{}_VSTRING={} (cnt={})", lang.short_code(), sha256_bytes(&vs_out), vs_cnt);
                    println!("ANDROID_r3219596_{}_STATIC_UI={} (cnt={})", lang.short_code(), sha256_bytes(&ui_out), ui_cnt);
                }
            }
        }
    }

    #[test]
    fn verify_custom_pack_parsing_and_repack() {
        let mut noop_log = |_: &str, _: LogLevel| {};
        let mut noop_prog = |_: usize, _: &str| {};

        // 1. Structured custom pack template
        let pack = parse_custom_pack_str(
            CUSTOM_PACK_TEMPLATE_JSON,
            "template.json",
            "template.json",
        )
        .unwrap();
        assert_eq!(pack.meta.code, "CUSTOM");
        assert_eq!(pack.base, CustomBase::En);
        assert!(pack.vstring.contains_key(&1504449));
        assert!(pack.static_ui.contains_key("15DC305A"));
        assert!(pack.builtin.contains_key("confirm"));

        // 2. Raw flat dictionary drop-in (no meta/vstring wrapper)
        let raw_json = r#"{
            "_note": "ignored",
            "1504449": "Equipar",
            "15DC305A": "Equipar",
            "CB185163+1": "Confirmar",
            "confirm": "Confirmar"
        }"#;
        let raw_pack = parse_custom_pack_str(raw_json, "es-dropin.json", "es-dropin.json").unwrap();
        assert_eq!(raw_pack.meta.name, "es-dropin");
        assert_eq!(raw_pack.vstring.len(), 1);
        assert_eq!(raw_pack.static_ui.len(), 2);
        assert_eq!(raw_pack.builtin.len(), 1);

        // 3. Custom pack overlay on real Android bundles (if local backup exists)
        if let Ok(la) = std::env::var("LOCALAPPDATA") {
            let bak = PathBuf::from(la).join(r"RuzaLang\AndroidBackups\emulator-5554");
            let an_vs = bak.join("1qnamndresrohzjhuvt2lw.r.original");
            let an_ui = bak.join("nibdvaxcnfh3en5bnvhtw.r.original");
            if an_vs.is_file() && an_ui.is_file() {
                let es_json = r#"{
                    "meta": { "name": "Español Test", "code": "ES", "author": "Test", "base": "en" },
                    "vstring": { "1504449": "Equipar", "1526899": "Bloqueo Perfecto" },
                    "static_ui": { "15DC305A": "Equipar" }
                }"#;
                let es_pack = parse_custom_pack_str(es_json, "es.json", "es.json").unwrap();
                let vs_orig = fs::read(&an_vs).unwrap();
                let ui_orig = fs::read(&an_ui).unwrap();
                let (ui_off, _) = find_static_ui_subbundle_in_bytes(&ui_orig).unwrap();
                let (vs_en, _) = patch_android_vstring_bytes(&vs_orig, PatchLang::En, None, &mut noop_log, &mut noop_prog).unwrap();
                let (ui_en, _) = patch_static_ui_bytes(&ui_orig, ui_off, PatchLang::En, None, &mut noop_log, &mut noop_prog).unwrap();
                let (vs_out, vs_cnt) = patch_android_vstring_bytes(&vs_orig, PatchLang::En, Some(&es_pack), &mut noop_log, &mut noop_prog).unwrap();
                let (ui_out, ui_cnt) = patch_static_ui_bytes(&ui_orig, ui_off, PatchLang::En, Some(&es_pack), &mut noop_log, &mut noop_prog).unwrap();
                assert_eq!(vs_out.len(), vs_orig.len());
                assert_eq!(ui_out.len(), ui_orig.len());
                assert_eq!(vs_cnt, 74126);
                assert_eq!(ui_cnt, 3135);
                assert_ne!(sha256_bytes(&vs_out), sha256_bytes(&vs_en));
                assert_ne!(sha256_bytes(&ui_out), sha256_bytes(&ui_en));
            }
        }
    }

    #[test]
    fn verify_barlow_font_repack_on_static_pkg() {
        let mut noop_log = |_: &str, _: LogLevel| {};
        let orig_path = Path::new("../backups/6pq4a7hlp7zidu91dvvww.r.original");
        if orig_path.is_file() {
            let orig_buf = fs::read(orig_path).unwrap();
            let bundle = UnityCnBundle::parse(&orig_buf, 0).unwrap();
            let blk5 = bundle.read_block(5).unwrap();
            let out = apply_barlow_font_to_static_pkg_bytes(&orig_buf, &bundle, 5, blk5, &mut noop_log).unwrap();
            assert_eq!(out.len(), orig_buf.len());
            let v_bun = UnityCnBundle::parse(&out, 0).unwrap();
            let blk12 = v_bun.read_block(12).unwrap();
            assert_eq!(&blk12[21140..21144], &[0x00, 0x01, 0x00, 0x00]);
            let blk161 = v_bun.read_block(161).unwrap();
            assert_eq!(&blk161[97628..97632], &[0x00, 0x01, 0x00, 0x00]);
            println!("BARLOW_STATIC_PKG_SHA={}", sha256_bytes(&out));
        }

        // Verify ALL 6 active PC in-game font packages in live game dir (read-only!)
        let game_dir = Path::new(r"E:\Program Files (x86)\YostarGames\AZUPRO_JP");
        if !game_dir.is_dir() {
            return;
        }
        let ttf_med = gunzip(EMBED_FONT_BARLOW_MED_GZ).unwrap();
        let ttf_semi = gunzip(EMBED_FONT_BARLOW_SEMI_GZ).unwrap();
        let supported = parse_ttf_cmap_unicodes(&ttf_med).unwrap();

        let bak_dir = game_dir.join("_ENPatchBackup");
        let load_orig = |rel: &str, fname: &str| -> Vec<u8> {
            let bak = bak_dir.join(format!("{}.original", fname));
            if bak.is_file() {
                fs::read(bak).unwrap()
            } else {
                fs::read(game_dir.join(rel)).unwrap()
            }
        };

        // 1. hqqoy0ojvzpggukcf5m85w.r (JP sdf_a00 & sdf_b00)
        let jp_sdf = load_orig(PC_FONT_JP_SDF_REL, "hqqoy0ojvzpggukcf5m85w.r");
        let (jp_sdf_out, jp_red) = patch_jp_sdf_container_bytes(&jp_sdf, &supported).unwrap();
        assert_eq!(jp_sdf_out.len(), jp_sdf.len());
        assert!(jp_red >= 200, "expected >=200 redirected JP SDF glyphs, got {}", jp_red);
        println!("BARLOW_JP_SDF_OK red={} sha={}", jp_red, &sha256_bytes(&jp_sdf_out)[..12]);

        // 2. xlpsyuxnoz1cjmawi1wcxa.r (JP a00 -> Barlow Medium)
        let jp_a00 = load_orig(PC_FONT_JP_A00_REL, "xlpsyuxnoz1cjmawi1wcxa.r");
        let (jp_a00_out, _, sw_a) = patch_unitycn_subbundle_fonts(&jp_a00, 0, &[], &[("a00", &ttf_med)], &supported, None).unwrap();
        assert_eq!(jp_a00_out.len(), jp_a00.len());
        assert_eq!(sw_a, 1);
        println!("BARLOW_JP_A00_OK sha={}", &sha256_bytes(&jp_a00_out)[..12]);

        // 3. awcxxitzquckttvmx0c5q.r (JP b00 -> Barlow SemiBold)
        let jp_b00 = load_orig(PC_FONT_JP_B00_REL, "awcxxitzquckttvmx0c5q.r");
        let (jp_b00_out, _, sw_b) = patch_unitycn_subbundle_fonts(&jp_b00, 0, &[], &[("b00", &ttf_semi)], &supported, None).unwrap();
        assert_eq!(jp_b00_out.len(), jp_b00.len());
        assert_eq!(sw_b, 1);
        println!("BARLOW_JP_B00_OK sha={}", &sha256_bytes(&jp_b00_out)[..12]);

        // 4. xyqjdcxirj4zgne0y168pw.r (Default sdf_a00 + fallback_sdf_a00)
        let def_sdf = load_orig(PC_FONT_DEF_SDF_REL, "xyqjdcxirj4zgne0y168pw.r");
        let (def_sdf_out, def_red, _) = patch_unitycn_subbundle_fonts(&def_sdf, 0, &["sdf_a00", "fallback_sdf_a00"], &[], &supported, None).unwrap();
        assert_eq!(def_sdf_out.len(), def_sdf.len());
        assert!(def_red >= 150, "expected >=150 redirected default SDF glyphs, got {}", def_red);
        println!("BARLOW_DEF_SDF_OK red={} sha={}", def_red, &sha256_bytes(&def_sdf_out)[..12]);

        // 5. 0cisenmukjlgwwq2lypujw.r (Default a00 -> Barlow Medium)
        let def_a00 = load_orig(PC_FONT_DEF_A00_REL, "0cisenmukjlgwwq2lypujw.r");
        let (def_a00_out, _, sw_da) = patch_unitycn_subbundle_fonts(&def_a00, 0, &[], &[("a00", &ttf_med)], &supported, None).unwrap();
        assert_eq!(def_a00_out.len(), def_a00.len());
        assert_eq!(sw_da, 1);
        println!("BARLOW_DEF_A00_OK sha={}", &sha256_bytes(&def_a00_out)[..12]);

        // 6. sharedassets0.assets (Startup a00 -> Barlow Medium) + resources.assets (sdf_a00)
        let mut sh0 = load_orig(SHAREDASSETS0_REL, "sharedassets0.assets");
        let (_, sw_sh0) = patch_raw_sf_fonts(&mut sh0, &[], &[("a00", &ttf_med)], &supported).unwrap();
        assert_eq!(sw_sh0, 1);
        let mut res = load_orig(RESOURCES_REL, "resources.assets");
        let (red_res, _) = patch_raw_sf_fonts(&mut res, &["sdf_a00", "fallback_sdf_a00"], &[], &supported).unwrap();
        assert!(red_res >= 150, "expected >=150 redirected resources.assets glyphs, got {}", red_res);
        println!("BARLOW_STARTUP_OK sh0_sw={} res_red={}", sw_sh0, red_res);
    }

    #[test]
    fn verify_repatch_rolls_back_jp_first_when_already_patched() {
        let mut logs: Vec<String> = Vec::new();
        let mut capture = |m: &str, _: LogLevel| logs.push(m.to_string());
        let tmp = std::env::temp_dir().join(format!("ruza_repatch_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let bak_dir = tmp.join("_ENPatchBackup");
        fs::create_dir_all(&bak_dir).unwrap();
        let target_rel = STATIC_PKG_REL;
        let target_full = tmp.join(target_rel);
        fs::create_dir_all(target_full.parent().unwrap()).unwrap();
        let bak_file = bak_dir.join("6pq4a7hlp7zidu91dvvww.r.original");
        let v1_orig = b"ORIGINAL_JP_V1_DATA";
        fs::write(&target_full, v1_orig).unwrap();
        fs::write(&bak_file, v1_orig).unwrap();

        let st_entry = BundlePatchState::default();
        let v2_orig = b"UPDATED_CLIENT_JP_V2_LONGER_DATA";
        fs::write(&target_full, v2_orig).unwrap();
        let refreshed = ensure_backup_v2(
            &target_full,
            &bak_file,
            "6pq4a7hlp7zidu91dvvww.r",
            &st_entry,
            &[STATIC_PKG_EN_SHA],
            &[STATIC_PKG_ID_SHA],
            &mut capture,
        )
        .unwrap();
        assert_eq!(refreshed, sha256_bytes(v2_orig));
        assert_eq!(fs::read(&bak_file).unwrap(), v2_orig);

        let patched_mock = b"PATCHED_EN_DATA_DIFFERS_V2_SIZE!";
        assert_eq!(patched_mock.len(), v2_orig.len());
        fs::write(&target_full, patched_mock).unwrap();
        let targets = vec![TargetStatus {
            id: "static_pkg".into(),
            name: "StaticPackage CSV".into(),
            subtitle: String::new(),
            rel_path: target_rel.into(),
            backup_name: "6pq4a7hlp7zidu91dvvww.r.original".into(),
            string_count: STATIC_PKG_STRINGS,
            state: "patched_en".into(),
            has_backup: true,
            sha256: sha256_bytes(patched_mock),
        }];
        let mut st_file = PatchStateFile {
            schema: 1,
            font_mode: "barlow".into(),
            ..Default::default()
        };
        assert!(has_restorable_patch_state(&tmp, &bak_dir, &targets, &st_file));
        let restored = restore_pc_bundles_to_original(
            &tmp,
            &bak_dir,
            &targets,
            &mut st_file,
            true,
            &mut capture,
            &mut |_, _, _| {},
        )
        .unwrap();
        assert_eq!(restored, 1);
        assert_eq!(fs::read(&target_full).unwrap(), v2_orig);
        assert_eq!(st_file.static_pkg.lang, "original");
        assert_eq!(st_file.font_mode, "default");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn verify_ui_images_repack_all_6_bundles() {
        let game_dir = Path::new(r"E:\Program Files (x86)\YostarGames\AZUPRO_JP");
        let bak_dir = game_dir.join("_ENPatchBackup");
        for lang in [PatchLang::En, PatchLang::Id] {
            let pack = load_rzimg_pack(lang).unwrap();
            assert_eq!(pack.values().map(|v| v.len()).sum::<usize>(), 185);
            if !game_dir.is_dir() {
                continue;
            }
            let mut total_subs = 0usize;
            let mut total_texs = 0usize;
            for &(rel_path, fname) in PC_UI_IMAGE_SPECS {
                let bak = bak_dir.join(format!("{}.original", fname));
                let live = game_dir.join(rel_path);
                let src = if bak.is_file() {
                    bak
                } else if live.is_file() {
                    live
                } else {
                    continue;
                };
                let orig_buf = fs::read(&src).unwrap();
                let (out_buf, sub_cnt, tex_cnt) = patch_bundle_ui_images_bytes(&orig_buf, &pack).unwrap();
                assert_eq!(out_buf.len(), orig_buf.len());
                total_subs += sub_cnt;
                total_texs += tex_cnt;
                println!("UI_IMG_OK [{}] {} subs={} texs={} sha={}", lang.short_code(), fname, sub_cnt, tex_cnt, &sha256_bytes(&out_buf)[..12]);
            }
            println!("UI_IMG_TOTAL [{}] subs={} texs={}", lang.short_code(), total_subs, total_texs);
            assert!(total_subs >= 169);
            assert!(total_texs >= 202);
        }
    }
}
