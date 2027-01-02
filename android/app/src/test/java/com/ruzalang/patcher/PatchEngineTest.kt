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
                        "EB8FCF3F97648B3CC6050F12F5FFD74DBD6DC18D6EF321AE14B2F941892DDC2B",
                        "BE85B502979F71AB01903F482CC4BDC4A0AC8B463D938C3FD8E4FA1E0276C147",
                    ),
                    Triple(
                        PatchLang.ID,
                        "680984DAC4115FD51D3C89793E0208D43F243FCD5DFECDD187737D4188CC6441",
                        "2B06F066253DCBD29ED9D54FDD2C98183C3FEF82C879F11E3D5DEDBC51005F94",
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
                assertNotEquals("EB8FCF3F97648B3CC6050F12F5FFD74DBD6DC18D6EF321AE14B2F941892DDC2B", CryptoLz4.sha256Bytes(vsBuf))

                val (uiOut, uiCnt) = PatchEngine.patchAndroidStaticUiBytes(uiOrig, foundUi.first, loader, PatchLang.EN, esPack) { _, _ -> }
                assertEquals(3135, uiCnt)
                assertEquals(uiOrig.size, uiOut.size)
                assertNotEquals("BE85B502979F71AB01903F482CC4BDC4A0AC8B463D938C3FD8E4FA1E0276C147", CryptoLz4.sha256Bytes(uiOut))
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
                        "BCB28C4C3D581F1F2B286E3116FCFF3CC20901BBF0212035F9C1C0A33687A7C2",
                        "A7DD3E1F55D1A30BC89A2C3622EBDAADDADDD9380A41221BFB1E3DAEB3BCAAA6",
                    ),
                    Triple(
                        PatchLang.ID,
                        "A7DCD22CFCD3C21871B8C9534830B2F22816168E65B54A8AE22D3DAB2130648B",
                        "9A3CF99D6A7E71233D93D9101CA856FE6572C2F7DC51729622CB076C0D9182ED",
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
                    Pair(PatchLang.EN, "6A5A78390199B01D7EBCC77B779A9F00FCD1C169F0FCAD7A794E0E029365C219"),
                    Pair(PatchLang.ID, "6D9192632180B3EFE55DE6B84CBB8A986382EE75231B0917F9D80C91896281CE"),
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
                    Pair(PatchLang.EN, "DCCC898A85FE97B2FE9B8FFBFBECF54513BEFF4CF4B23234875B0068047BF8C4"),
                    Pair(PatchLang.ID, "7B6726F8019C02DE45DDED78E6FA2F158A90CFA45C1BF062C18926E560DAEDEC"),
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
                        "4249FA8168744E1BEF8B574C23EC852BA75373C165001ABB982367F60C9F072E",
                        "185E914C93A0C5B64C67B6DADB5DAD34C4054D7AE32C80F38FDC03687E5C87A8",
                    ),
                    Triple(
                        PatchLang.ID,
                        "8646D1FB314ADA0347B38C188F4CAC25890588227365744352BBBFF20A663889",
                        "EA164F338BC054C5B2B0D01EEDF6700C9746421D2AE4DD9200476B3C83CBEA61",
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
                    Pair(PatchLang.EN, "251C7A26F6F1E856DB1D29FB8E52525BE0BCE0609F14D99575902760E7565385"),
                    Pair(PatchLang.ID, "F8BBF9D36B52D6B09364B5CE1B75A3B870A41D111A368F3A75562D4FFC96E134"),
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
                    Pair(PatchLang.EN, "31D79DE59E2E46C26018268AA71468C79291ADCD5514A494720CAE26E3F4DDEA"),
                    Pair(PatchLang.ID, "8214AF185C46F64FACA6D3A1765CA7BC086035B74FE2971130134DE82352B04F"),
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
                    Pair(PatchLang.EN, "28D4AA5C2262B642BAAE55AA909AA7EF95922AE088D0D7127DCC1FD76FD07598"),
                    Pair(PatchLang.ID, "02067250AAAEF2088AE7AE78E5ECAF5978D33A2C138048A99E734AC240152492"),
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
                    Pair(PatchLang.EN, "DFC7BCF5F5E51FE725CDD67843B66CF036F6BB6F2C9CB0A97B9BE8B7A26FA182"),
                    Pair(PatchLang.ID, "FE3DA3FCE10E2C5A716B98069D5982E751D595151A8D893BDA8F4B94545892E4"),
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
                        "7A2665339EE9615F1063C3AA4C24243C2E55E0C438881A535411D1BC671C4A61",
                        "F59846D24169FEAF0CC7640AF8B04B72F350B9DF99A874E685FFA3104D778C1C",
                    ),
                    Triple(
                        PatchLang.ID,
                        "3AB0AA5C9B0470EF91D903346D46E0EAC4B8D08F66E3C62FC22B4507E2CB6507",
                        "24A4D3BC96E68E235119FFDFA7AAC7D79B3608076B42E5A4B8BE808234467A5B",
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
                    Pair(PatchLang.EN, "B4EC8B3ED47CF8E97B66A11CD89CDFBEA444E722CA6900D41881E48E712449A3"),
                    Pair(PatchLang.ID, "0D0822DCAF1206BBEB7CD208A76708AD18E203450C2E0450EC24631F87A648F7"),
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
                    Pair(PatchLang.EN, "06020EA2C48BA8872C35D99E7017AB09E2CA75D95A6687A06C407CBC8D84EFD5"),
                    Pair(PatchLang.ID, "F5D62AF0F20B58DB3BEDED444319C77E47287D47957341E77A79A1B103FBBDB5"),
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
