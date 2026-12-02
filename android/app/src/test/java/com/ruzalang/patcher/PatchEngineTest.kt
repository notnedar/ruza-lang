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
        assertEquals(76329, enMap.size)
        assertEquals(76329, idMap.size)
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
                        "D7C4AE04E783F8CFA2B0B107909C47156962AF0DD74EEBF49B6FFA09C08D8567",
                        "B4587626188FDE1B839F89FE411308EC9E71937609C5B8F0C34BDB13BAA8376B",
                    ),
                    Triple(
                        PatchLang.ID,
                        "F33894F409FF32A77B05E1FC63248BB062BD7DF9ED4E7F043EBEC3934105D6A2",
                        "05907CE278D5546221B821FEDC1757BFAC1BE07FBD2BACE8B28EB857B920AEA3",
                    ),
                )) {
                    val vsBuf = vsOrigFile.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(74059, vsCnt)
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
                assertEquals(74059, vsCnt)
                assertNotEquals("D7C4AE04E783F8CFA2B0B107909C47156962AF0DD74EEBF49B6FFA09C08D8567", CryptoLz4.sha256Bytes(vsBuf))

                val (uiOut, uiCnt) = PatchEngine.patchAndroidStaticUiBytes(uiOrig, foundUi.first, loader, PatchLang.EN, esPack) { _, _ -> }
                assertEquals(3135, uiCnt)
                assertEquals(uiOrig.size, uiOut.size)
                assertNotEquals("B4587626188FDE1B839F89FE411308EC9E71937609C5B8F0C34BDB13BAA8376B", CryptoLz4.sha256Bytes(uiOut))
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
                        "286CD48EB88CC50E342E2A33E3087827CDAC6F59ACE72599E53845F041B970D0",
                        "C78B1254D7F1765B344E5AF1D20EA309964CA92637F2B514A81FB53A4F4F5C30",
                    ),
                    Triple(
                        PatchLang.ID,
                        "29B3DE8301281F4955EB2A8FBDF1ECC56E954D93C1E7B07D3F636972C55664DE",
                        "F4F36748DD9522EFA2A08F34871B472A92690F6EE676929BCF59021CD0428C51",
                    ),
                )) {
                    val vsBuf = vs3273.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76181, vsCnt)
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
                    Pair(PatchLang.EN, "A2B280012B2B9D75E24332BD07116ECFECAF78A2DA3CD5D285C597BE9E27D927"),
                    Pair(PatchLang.ID, "B96BCCBCC7ED583EFECD463814B36D646DF19EFF79D93A070040B10664E3B988"),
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
                    Pair(PatchLang.EN, "6ED421D9EA74A6270350980745FA5C155AB8C3A221556CEDEA0565574D9DBA64"),
                    Pair(PatchLang.ID, "F711F01713664BF99E4F2243F49DEA55543B0AC2978772FF29D914D91B7BF6A0"),
                )) {
                    val vsBuf = vs3299.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76181, vsCnt)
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
                        "7430AEB9E76D1D709E2941B103622F877F5C19841CAFCB9D040D96747062ECB1",
                        "B27435AFF43E0400D18D3CD8C62E64113380CF4BE34BB8DB71CE3D191D0E42C6",
                    ),
                    Triple(
                        PatchLang.ID,
                        "E7A95291E0BB7F58059257A3C1AAAD41A9B5965F67E1F47E38B2F59857CF061D",
                        "758C903C0AB610699ACBC06E50CBD9F846C3DBF36C4CEAF2E11CCA9D8B8DB996",
                    ),
                )) {
                    val vsBuf = vs3330.readBytes()
                    val vsCnt = PatchEngine.patchAndroidVStringInPlace(vsBuf, loader, lang, { _, _ -> }) { _, _ -> }
                    assertEquals(76329, vsCnt)
                    assertEquals(expVs, CryptoLz4.sha256Bytes(vsBuf))

                    val (uiOut, uiCnt) = PatchEngine.patchAndroidStaticUiBytes(uiOrig, foundUi.first, loader, lang) { _, _ -> }
                    assertEquals(3135, uiCnt)
                    assertEquals(uiOrig.size, uiOut.size)
                    assertEquals(expUi, CryptoLz4.sha256Bytes(uiOut))
                }
            }
        }
    }
}
