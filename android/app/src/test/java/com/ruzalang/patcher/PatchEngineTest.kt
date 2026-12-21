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
        assertEquals(80927, enMap.size)
        assertEquals(80927, idMap.size)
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
                        "1CC6E46001BCE958C5B0724222D8C9108767DFF76E2A7BC20B768B9EB45906A1",
                        "4A4E85671D441EC3B5E14CB00E884D262AA3CA82521BF0683733598901DF0F2D",
                    ),
                    Triple(
                        PatchLang.ID,
                        "AA948ECB6AE3058AF4F82318400B1F7264EC6F91D764AF541177103810C07CEB",
                        "2943C08C937AA39E0AD7B563EF57EA9475583A6EF205E75A2D29AA1301CC801A",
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
                assertNotEquals("1CC6E46001BCE958C5B0724222D8C9108767DFF76E2A7BC20B768B9EB45906A1", CryptoLz4.sha256Bytes(vsBuf))

                val (uiOut, uiCnt) = PatchEngine.patchAndroidStaticUiBytes(uiOrig, foundUi.first, loader, PatchLang.EN, esPack) { _, _ -> }
                assertEquals(3135, uiCnt)
                assertEquals(uiOrig.size, uiOut.size)
                assertNotEquals("4A4E85671D441EC3B5E14CB00E884D262AA3CA82521BF0683733598901DF0F2D", CryptoLz4.sha256Bytes(uiOut))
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
                        "FF5E39A23B0D5AA4CCB913BC21C722BD003515D0E4E4B1DE38185D75D71B3588",
                        "5E2ED0820B94F957ECF3E36D00C2533AB909198E9C71FFE987EEC45B9569B038",
                    ),
                    Triple(
                        PatchLang.ID,
                        "12D759B9B77CC314259E8DFFD1D28CBE275D08205F2BBC09E42A33E40EE210DF",
                        "32E0BF10D3B9F60752D7F4845E8704CE8436DFA74F0B95E2A8A32E49C169C962",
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
                    Pair(PatchLang.EN, "EACD769E511B78C62349DF4207F367F14CC5CC8EFB46D4C3E0B0E4676B36F9C9"),
                    Pair(PatchLang.ID, "8236B45C0359C35A73B16ED3E21FE8462F9096C5D919EA208620EBC6D5769EEB"),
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
                    Pair(PatchLang.EN, "B2A07BE86FA73CEEF8B6E07EEB2170652BA0548EBF38D1D361CAED68AFC461B5"),
                    Pair(PatchLang.ID, "F63B7CEE62F144A8460A5EB35A889E77F7C9B86539A1E218C435548EB3F060D9"),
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
                        "51A68E357C1D81EC64561FCAA47DBD7DD90D724A865B72A88CE5D5C0F939AB89",
                        "F1612CD29A413069873CE27345B6392963DFF67F5D732DEB419C972AD19C14AB",
                    ),
                    Triple(
                        PatchLang.ID,
                        "5282041AB5FE2806327BD4CCF3CFB591EED6E81AF08BD09F8A3990EB5F65D106",
                        "9317DF5E66D17C79D8AE9D2C53BFB416FFC1E8AD89B0981D3D4C21A4AE18D1F7",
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
                    Pair(PatchLang.EN, "D91CC43F51B715E84D7F50B659E5FB3886224D7A0F6F9A8B914A5DDBCC556925"),
                    Pair(PatchLang.ID, "EB137808601AB888B1FD9BEDE30B97F2EB3E4D294027133BAF02854D7ADDB216"),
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
                    Pair(PatchLang.EN, "1C9C368178E5AC5C7A92FB1010928B7644FEA45001F77682404E890FCE254203"),
                    Pair(PatchLang.ID, "EC480D3B73786DD4E31D372787E072CDAF9CA4D5C2F3531A605E1066ED7E8739"),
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
                    Pair(PatchLang.EN, "6F26535FAF3FBA8687F084AE21F2CB93274C71B6845CC59A8983A2925E20546C"),
                    Pair(PatchLang.ID, "D9AA1316DEC06E12AC666C5FC1D2E186EA9B7672C2A4855C141EC00CAD0A31E0"),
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
                    Pair(PatchLang.EN, "1478B3E09184BEB1C56AB56A706C0252B6A0B543E4F50E3A9E925AAC3904AC76"),
                    Pair(PatchLang.ID, "F994D27C5D2C6AE83BB78960BE89CF233F3FD2E5EFBB3E5557C8160D8193A706"),
                )) {
                    val vsBuf = vs3562.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(80927, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))
                }
            }
        }
    }
}
