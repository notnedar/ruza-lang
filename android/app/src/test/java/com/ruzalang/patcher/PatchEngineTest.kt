package com.ruzalang.patcher

import com.ruzalang.patcher.engine.CryptoLz4
import com.ruzalang.patcher.engine.CustomBase
import com.ruzalang.patcher.engine.PatchEngine
import com.ruzalang.patcher.engine.PatchLang
import com.ruzalang.patcher.engine.PayloadLoader
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class PatchEngineTest {

    private val repoResources = listOf(File("../../resources"), File("../resources"))
        .firstOrNull { it.isDirectory }
        ?: error("resources dir not found from ${File(".").absolutePath}")
    private val loader = object : PayloadLoader {
        override fun load(name: String): ByteArray = File(repoResources, name).readBytes()
    }

    @Test
    fun testLz4ExactRoundTripAndSemver() {
        val sample = ByteArray(16384) { i -> ((i * 7 + (i / 17)) and 0xFF).toByte() }
        val minComp = CryptoLz4.lz4Compress(sample, 256)
        assertTrue(CryptoLz4.lz4Decompress(minComp, sample.size).contentEquals(sample))
        val target = minComp.size + 137
        val exact = CryptoLz4.lz4CompressExact(sample, target, 256)
        assertEquals(target, exact.size)
        assertTrue(CryptoLz4.lz4Decompress(exact, sample.size).contentEquals(sample))

        assertTrue(UpdateChecker.isNewer("v0.9.5", "0.9.4"))
        assertTrue(!UpdateChecker.isNewer("v0.9.5", "0.9.5"))
        assertTrue(!UpdateChecker.isNewer("v0.9.4", "0.9.5"))
    }

    @Test
    fun testCustomPackParsingAndRzv2HashTable() {
        val structured = """
            {
              "_comment": "demo",
              "meta": { "name": "Español (ES)", "code": "es", "author": "Tester", "base": "en" },
              "vstring": { "_note": "skip", "1504449": "Equipar", "1526899": "Bloqueo Perfecto" },
              "static_ui": { "15DC305A": "Equipar" },
              "builtin": { "confirm": "Confirmar" }
            }
        """.trimIndent()
        val p1 = PatchEngine.parseCustomPackJson(structured, "es-pack.json")
        assertEquals("ES", p1.meta.code)
        assertEquals(CustomBase.EN, p1.base)
        assertEquals(2, p1.meta.vstringCount)
        assertEquals(1, p1.meta.staticUiCount)
        assertEquals(1, p1.meta.builtinCount)

        // Flat dictionary drop-in (including all-digit 8-hex Static UI key!)
        val flat = """{ "_ignore": "x", "1504449": "Equipar", "15DC305A": "Equipar", "11369082": "Botón", "CB185163+1": "Confirmar" }"""
        val p2 = PatchEngine.parseCustomPackJson(flat, "dropin.json")
        assertEquals("dropin", p2.meta.name)
        assertEquals(1, p2.vstring.size)
        assertEquals(3, p2.staticUi.size)

        // JP base only maps the provided vstring IDs via RZV2 pcId -> (fnv1a64, jpLen)
        val jpOnly = """{ "meta": { "name": "Minimal", "code": "MIN", "base": "jp" }, "vstring": { "1504449": "Equipar" } }"""
        val p3 = PatchEngine.parseCustomPackJson(jpOnly, "min.json")
        val hashMap = PatchEngine.buildVStringHashTable(loader, PatchLang.EN, p3)
        assertEquals(1, hashMap.size)
    }

    @Test
    fun testUniversalRzv2TableCount() {
        val enMap = PatchEngine.buildVStringHashTable(loader, PatchLang.EN)
        val idMap = PatchEngine.buildVStringHashTable(loader, PatchLang.ID)
        assertEquals(80973, enMap.size)
        assertEquals(80973, idMap.size)
    }

    @Test
    fun testBitIdenticalCrossBuildAgainstRustEngineIfLocalBackupsPresent() {
        // 1. Android r3219596 backup -> MUST be 100% BIT-FOR-BIT IDENTICAL to Rust SHA-256!
        val la = System.getenv("LOCALAPPDATA")
        if (la != null) {
            val bakDir = File(la, "RuzaLang/AndroidBackups/emulator-5554")
            val vsOrigFile = File(bakDir, "1qnamndresrohzjhuvt2lw.r.original")
            val uiOrigFile = File(bakDir, "nibdvaxcnfh3en5bnvhtw.r.original")
            if (vsOrigFile.isFile && uiOrigFile.isFile) {
                val uiOrig = uiOrigFile.readBytes()
                val foundUi = CryptoLz4.findStaticUiSubBundle(uiOrig) ?: error("Static UI sub-bundle not discovered")
                assertEquals(4200075, foundUi.first)
                assertEquals(83151, foundUi.second)

                for ((lang, expVs, expUi) in listOf(
                    Triple(
                        PatchLang.EN,
                        "5E0E9B66A650A18BD65B252BF39B54A6971BC4791EF16B0FE16A6614A3B2B42D",
                        "C2EFD2F5540199301C881D71925568EFA798EEB619234098F889399C8A9CBA79",
                    ),
                    Triple(
                        PatchLang.ID,
                        "A0AE06E5BA16FB7ACA85AC5E598E5B40B287E7C857AE7C5919B3A50AA8A70633",
                        "93005371600DCD70662498EDC8F07443DFBEF1A6D884A69DE4FF34A160C812C0",
                    ),
                )) {
                    val vsBuf = vsOrigFile.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(74126, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))

                    val (uiOut, uiCnt) = PatchEngine.patchAndroidStaticUiBytes(uiOrig, foundUi.first, loader, lang) { _, _ -> }
                    assertEquals(3135, uiCnt)
                    assertEquals(uiOrig.size, uiOut.size)
                    assertEquals(expUi, CryptoLz4.sha256Bytes(uiOut))
                }

                // Custom Language Pack overlay
                val esJson = """
                    {
                      "meta": { "name": "Español Test", "code": "ES", "author": "Test", "base": "en" },
                      "vstring": { "1504449": "Equipar", "1526899": "Bloqueo Perfecto" },
                      "static_ui": { "15DC305A": "Equipar" }
                    }
                """.trimIndent()
                val esPack = PatchEngine.parseCustomPackJson(esJson, "es.json")
                val vsBuf = vsOrigFile.readBytes()
                val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, PatchLang.EN, { _, _ -> }, esPack) { _, _ -> }
                assertEquals(74126, vsCnt)
                assertNotEquals("5E0E9B66A650A18BD65B252BF39B54A6971BC4791EF16B0FE16A6614A3B2B42D", CryptoLz4.sha256Bytes(vsBuf))

                val (uiOut, uiCnt) = PatchEngine.patchAndroidStaticUiBytes(uiOrig, foundUi.first, loader, PatchLang.EN, esPack) { _, _ -> }
                assertEquals(3135, uiCnt)
                assertEquals(uiOrig.size, uiOut.size)
                assertNotEquals("C2EFD2F5540199301C881D71925568EFA798EEB619234098F889399C8A9CBA79", CryptoLz4.sha256Bytes(uiOut))
            }
        }

        // 2. Hotfix r3273853 backup -> MUST also be 100% BIT-FOR-BIT IDENTICAL to Rust SHA-256!
        val r3273Dir = listOf(File("../../../backups/r3273853"), File("../../backups/r3273853")).firstOrNull { it.isDirectory }
        if (r3273Dir != null) {
            val vs3273 = File(r3273Dir, "heqmts9lcjdvbupu0x2wpg.r.original")
            val ui3273 = File(r3273Dir, "h3y7ujukwn9qbhoqhzkkg.r.original")
            if (vs3273.isFile && ui3273.isFile) {
                assertEquals(1667303, PatchEngine.probeVStringFile(vs3273, loader.load("mmap_key_4096.bin")))
                val uiOrig = ui3273.readBytes()
                val foundUi = CryptoLz4.findStaticUiSubBundle(uiOrig) ?: error("r3273853 Static UI not discovered")
                assertEquals(420062, foundUi.first)
                assertEquals(83081, foundUi.second)

                for ((lang, expVs, expUi) in listOf(
                    Triple(
                        PatchLang.EN,
                        "4CFA959A9F88DCB50D9385B291881A86A351B3F550FEF61BB4C13B994069DB93",
                        "A2999595461FAB95DA08637D9E4BD061C887F3A1D60A824DD9ACA72288BF2680",
                    ),
                    Triple(
                        PatchLang.ID,
                        "B0EF5C679FF9F37B0153699B6F0E570978FFE8722DC3E1C6E2F58BDD4AD433E2",
                        "82FDDDDD6FED8A429A13FD378CEF36B5A0DF569261BF07C31E6274DD60BBD7F9",
                    ),
                )) {
                    val vsBuf = vs3273.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76246, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))

                    val (uiOut, uiCnt) = PatchEngine.patchAndroidStaticUiBytes(uiOrig, foundUi.first, loader, lang) { _, _ -> }
                    assertEquals(3135, uiCnt)
                    assertEquals(uiOrig.size, uiOut.size)
                    assertEquals(expUi, CryptoLz4.sha256Bytes(uiOut))
                }
            }
        }

        // 3. Hotfix r3283940 Static UI backup -> MUST also be 100% BIT-FOR-BIT IDENTICAL to Rust SHA-256!
        val r3283Dir = listOf(File("../../../backups/r3283940"), File("../../backups/r3283940")).firstOrNull { it.isDirectory }
        if (r3283Dir != null) {
            val ui3283 = File(r3283Dir, "l6id5lhgpsnucovamff5a.r.original")
            if (ui3283.isFile) {
                val uiOrig = ui3283.readBytes()
                val foundUi = CryptoLz4.findStaticUiSubBundle(uiOrig) ?: error("r3283940 Static UI not discovered")
                assertEquals(420062, foundUi.first)
                assertEquals(83081, foundUi.second)
                for ((lang, expUi) in listOf(
                    Pair(PatchLang.EN, "40277E1987723863F009776373ACF68F3A61DEAE165FD8B88CBF85F798EDA050"),
                    Pair(PatchLang.ID, "E969E4D9B3F35D40970AD37E1AA993235F15E556154D7DDCB7735F4C1F3EF1EC"),
                )) {
                    val (uiOut, uiCnt) = PatchEngine.patchAndroidStaticUiBytes(uiOrig, foundUi.first, loader, lang) { _, _ -> }
                    assertEquals(3135, uiCnt)
                    assertEquals(uiOrig.size, uiOut.size)
                    assertEquals(expUi, CryptoLz4.sha256Bytes(uiOut))
                }
            }
        }

        val r3299Dir = listOf(File("../../../backups/r3299062"), File("../../backups/r3299062")).firstOrNull { it.isDirectory }
        if (r3299Dir != null) {
            val vs3299 = File(r3299Dir, "2sgfgjqifruezn3teloqq.r.original")
            if (vs3299.isFile) {
                assertEquals(1667310, PatchEngine.probeVStringFile(vs3299, loader.load("mmap_key_4096.bin")))
                for ((lang, expVs) in listOf(
                    Pair(PatchLang.EN, "D4A7D6F2E5642243E26FC26921A597B898DA634858A436B7086DCCDE7FB8C024"),
                    Pair(PatchLang.ID, "8DAFE0E505F6C1431804E913A4EBDAAFBD1BD36562450DA4530E9D4088C6D378"),
                )) {
                    val vsBuf = vs3299.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76246, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))
                }
            }
        }

        val r3330Dir = listOf(File("../../../backups/r3330236"), File("../../backups/r3330236")).firstOrNull { it.isDirectory }
        if (r3330Dir != null) {
            val vs3330 = File(r3330Dir, "jyr8qxgmluy9lgtxnza8jw.r")
            val ui3330 = File(r3330Dir, "qdfevq5hs3qgubrgdwoyua.r")
            if (vs3330.isFile && ui3330.isFile) {
                assertEquals(1667468, PatchEngine.probeVStringFile(vs3330, loader.load("mmap_key_4096.bin")))
                val uiOrig = ui3330.readBytes()
                val foundUi = CryptoLz4.findStaticUiSubBundle(uiOrig) ?: error("r3330236 Static UI not discovered")
                assertEquals(420062, foundUi.first)
                assertEquals(83011, foundUi.second)
                for ((lang, expVs, expUi) in listOf(
                    Triple(
                        PatchLang.EN,
                        "7899C949E26636EEDBE0AD57DC13A7839E37ECDDC3CE2E0988AF526B632E83AA",
                        "E5E66458C170BCA4874F2100B1780A0F83121EA27D3AC2F27E23C451EF5AB486",
                    ),
                    Triple(
                        PatchLang.ID,
                        "09B0771B391EB05B8E0FAB5236F2DD46F84419E2BE62ABA2E6044D6ECBC3EAD8",
                        "80A09EB71F6239943F25081D64736344E7F54461402B7F42FA8B4334A382A9D8",
                    ),
                )) {
                    val vsBuf = vs3330.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76394, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))

                    val (uiOut, uiCnt) = PatchEngine.patchAndroidStaticUiBytes(uiOrig, foundUi.first, loader, lang) { _, _ -> }
                    assertEquals(3135, uiCnt)
                    assertEquals(uiOrig.size, uiOut.size)
                    assertEquals(expUi, CryptoLz4.sha256Bytes(uiOut))
                }
            }
        }

        val r3386Dir = listOf(File("../../../backups/r3386147"), File("../../backups/r3386147")).firstOrNull { it.isDirectory }
        if (r3386Dir != null) {
            val vs3386 = File(r3386Dir, "2ehfsggkj5zn2ax4j3za.r")
            if (vs3386.isFile) {
                assertEquals(1668079, PatchEngine.probeVStringFile(vs3386, loader.load("mmap_key_4096.bin")))
                for ((lang, expVs) in listOf(
                    Pair(PatchLang.EN, "280C31DC6D324E4DE14EB25E268B583C2B18569F8F8FACF28E275F7EFC194BEE"),
                    Pair(PatchLang.ID, "46466E7225874C16D5ED9B16778C6F25DD33C78C53FED5DC86A1FD86001EB1B3"),
                )) {
                    val vsBuf = vs3386.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76956, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))
                }
            }
        }

        val r3421Dir = listOf(File("../../../backups/r3421686"), File("../../backups/r3421686")).firstOrNull { it.isDirectory }
        if (r3421Dir != null) {
            val vs3421 = File(r3421Dir, "sz51p396fgnnjrwmhx9tyq.r")
            if (vs3421.isFile) {
                assertEquals(1668120, PatchEngine.probeVStringFile(vs3421, loader.load("mmap_key_4096.bin")))
                for ((lang, expVs) in listOf(
                    Pair(PatchLang.EN, "A6025BFEE10BDF97540C4600AA954C176DF156E0DB8D4453EF9CD3D086758A4F"),
                    Pair(PatchLang.ID, "4B4E605DBA6CF1D63979389477E4D39EE4ACC8312EA3621E1B58AF03519676B7"),
                )) {
                    val vsBuf = vs3421.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76972, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))
                }
            }
        }

        val r3510Dir = listOf(File("../../../backups/r3510740"), File("../../backups/r3510740")).firstOrNull { it.isDirectory }
        if (r3510Dir != null) {
            val vs3510 = File(r3510Dir, "ncyzlg8lnuikgnj4o9zwtw.r")
            if (vs3510.isFile) {
                assertEquals(1695777, PatchEngine.probeVStringFile(vs3510, loader.load("mmap_key_4096.bin")))
                for ((lang, expVs) in listOf(
                    Pair(PatchLang.EN, "0DB15DD835C6F96BB133944B94391439BA88E43F4F6DEF1318320876B553933C"),
                    Pair(PatchLang.ID, "74584EC3DB9445C5A884633F9C0DEBB76C3FDE3FB448EACF4F9B95E8A130A8B4"),
                )) {
                    val vsBuf = vs3510.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(80927, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))
                }
            }
        }

        val r3562Dir = listOf(File("../../../backups/r35620693"), File("../../backups/r35620693")).firstOrNull { it.isDirectory }
        if (r3562Dir != null) {
            val vs3562 = File(r3562Dir, "futodiwdymk1u5kszj6w.r")
            if (vs3562.isFile) {
                assertEquals(1695781, PatchEngine.probeVStringFile(vs3562, loader.load("mmap_key_4096.bin")))
                for ((lang, expVs) in listOf(
                    Pair(PatchLang.EN, "07A44CCC69E8FD84FF6652DAE2E472F9DABA6ECC0550EC9F7A4ECD7786E36941"),
                    Pair(PatchLang.ID, "2D0C350E31E302B0DE105D0AFE4380EFCAD57990AF4FBF8D9393D26BDBE0A3BE"),
                )) {
                    val vsBuf = vs3562.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(80927, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))
                }
            }
        }

        val r3607Dir = listOf(File("../../../backups/r36073714"), File("../../backups/r36073714")).firstOrNull { it.isDirectory }
        if (r3607Dir != null) {
            val vs3607 = File(r3607Dir, "vloposkmugjanwktsvtwa.r")
            val ui3607 = File(r3607Dir, "tn6gmjhd75nmmsa0ib5exa.r")
            if (vs3607.isFile && ui3607.isFile) {
                assertEquals(1695888, PatchEngine.probeVStringFile(vs3607, loader.load("mmap_key_4096.bin")))
                val uiOrig = ui3607.readBytes()
                val foundUi = CryptoLz4.findStaticUiSubBundle(uiOrig) ?: error("r36073714 Static UI not discovered")
                assertEquals(420062, foundUi.first)
                assertEquals(82990, foundUi.second)
                for ((lang, expVs, expUi) in listOf(
                    Triple(
                        PatchLang.EN,
                        "D0166AD4D38AC86159034139EC464F21AC5094F5C1970BAD339726350EBF9721",
                        "E5DE0AFF74A92A7C2205C63D0E0B9A85DAF671A60EA6FDC377146DDA312EC22E",
                    ),
                    Triple(
                        PatchLang.ID,
                        "C5A718FF2057EA668246ACCF92DF22C5A5363644EBED935E62E67A4343B6AFE0",
                        "E930ED3F7BB0C2C493FC95719D3E5D306FEE59053CEEF2C21E60454CA5CB66F4",
                    ),
                )) {
                    val vsBuf = vs3607.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(80962, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))

                    val (uiOut, uiCnt) = PatchEngine.patchAndroidStaticUiBytes(uiOrig, foundUi.first, loader, lang) { _, _ -> }
                    assertEquals(3135, uiCnt)
                    assertEquals(uiOrig.size, uiOut.size)
                    assertEquals(expUi, CryptoLz4.sha256Bytes(uiOut))
                }
            }
        }

        val r3634Dir = listOf(File("../../../backups/r36345835"), File("../../backups/r36345835")).firstOrNull { it.isDirectory }
        if (r3634Dir != null) {
            val vs3634 = File(r3634Dir, "c3rqbbhyn3opcm5hhykd0q.r")
            if (vs3634.isFile) {
                assertEquals(1695978, PatchEngine.probeVStringFile(vs3634, loader.load("mmap_key_4096.bin")))
                for ((lang, expVs) in listOf(
                    Pair(PatchLang.EN, "78A4EA168E38663D95C916CFB8CABDCF74B61D43786C36947930FD69635B4796"),
                    Pair(PatchLang.ID, "F872A75290A68F3765CA347C387DBB4B463B8BAF7A0D60D535B688B150D45ED0"),
                )) {
                    val vsBuf = vs3634.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(80969, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))
                }
            }
        }

        val r3694Dir = listOf(File("../../../backups/r36941668"), File("../../backups/r36941668")).firstOrNull { it.isDirectory }
        if (r3694Dir != null) {
            val vs3694 = File(r3694Dir, "x9b7yzhh5iiwkv5v6y2cpq.r")
            if (vs3694.isFile) {
                assertEquals(1696005, PatchEngine.probeVStringFile(vs3694, loader.load("mmap_key_4096.bin")))
                for ((lang, expVs) in listOf(
                    Pair(PatchLang.EN, "28DD9947FA09A9ED48C502E2E6F7D16C026262421108768C08B487577144E3BF"),
                    Pair(PatchLang.ID, "FE6DF30418233CC583114CD7B87A5A0FE6CBC005EE797BD6931FC4FE4090ACDC"),
                )) {
                    val vsBuf = vs3694.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(80973, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))
                }
            }
        }
    }
}
