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
        assertEquals(76928, enMap.size)
        assertEquals(76928, idMap.size)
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
                        "4809DA593BBFAD31E12A64E5C3C71BE99E80969711EE360BF6EAFDF25D03E333",
                        "4A4E85671D441EC3B5E14CB00E884D262AA3CA82521BF0683733598901DF0F2D",
                    ),
                    Triple(
                        PatchLang.ID,
                        "7E503A86784511DCB01C010BF49EE9E92E27F37A3D377F408C6EF68E6D5B47B1",
                        "2943C08C937AA39E0AD7B563EF57EA9475583A6EF205E75A2D29AA1301CC801A",
                    ),
                )) {
                    val vsBuf = vsOrigFile.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(74080, vsCnt)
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
                assertEquals(74080, vsCnt)
                assertNotEquals("4809DA593BBFAD31E12A64E5C3C71BE99E80969711EE360BF6EAFDF25D03E333", CryptoLz4.sha256Bytes(vsBuf))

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
                        "DC1356E56D45DC5BF56DF1843F8636898A53C94F2A26CB157D340FBCF391CEE9",
                        "5E2ED0820B94F957ECF3E36D00C2533AB909198E9C71FFE987EEC45B9569B038",
                    ),
                    Triple(
                        PatchLang.ID,
                        "FF00FE0DB4CFBBE72BB32434ADE402E2C965C1D7A1DA79D94256133B5BF883F1",
                        "32E0BF10D3B9F60752D7F4845E8704CE8436DFA74F0B95E2A8A32E49C169C962",
                    ),
                )) {
                    val vsBuf = vs3273.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76202, vsCnt)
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
                    Pair(PatchLang.EN, "944CED2DCCDE336083D48FA3B48FE94F8ADF92E86080E82C2BF3B10761516257"),
                    Pair(PatchLang.ID, "944BF7EDDCDC10BDB92CA4617C61DF87629DE5ABF66F584C9F613A317773F0F5"),
                )) {
                    val vsBuf = vs3299.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76202, vsCnt)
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
                        "0FA92FD695EAF4EF46CE9FF0B033B1485656FE7B70CE649520181E420E1426EC",
                        "F1612CD29A413069873CE27345B6392963DFF67F5D732DEB419C972AD19C14AB",
                    ),
                    Triple(
                        PatchLang.ID,
                        "062E7DCC10003C91746DC655E4CCD382B8076A99ED518A8DCF1C767C581BB146",
                        "9317DF5E66D17C79D8AE9D2C53BFB416FFC1E8AD89B0981D3D4C21A4AE18D1F7",
                    ),
                )) {
                    val vsBuf = vs3330.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76350, vsCnt)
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
                    Pair(PatchLang.EN, "0D47DEB30289C4717063E2E69D8FB0C7997ABC0F4645392B710D85FE1BCBE081"),
                    Pair(PatchLang.ID, "B7B21F8A181DC35BE4AE827430B8225B89F5BE9CBCA4E79862B7F94773F3F5A3"),
                )) {
                    val vsBuf = vs3386.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76912, vsCnt)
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
                    Pair(PatchLang.EN, "273A8243E8D56DAF834445135D6210294E6808251977C026224CB56BD07D8F26"),
                    Pair(PatchLang.ID, "5F994608D7FE249DDA7CFEFA3657E9CA9B5AD98B22BDF7F93C2FD169DFCEDCFD"),
                )) {
                    val vsBuf = vs3421.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76928, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))
                }
            }
        }
    }
}
