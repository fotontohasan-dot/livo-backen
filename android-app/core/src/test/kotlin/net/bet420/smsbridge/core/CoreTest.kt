package net.bet420.smsbridge.core

import java.io.File
import java.nio.file.Files
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec
import kotlin.test.*

/** সব নাম্বার, TrxID ও SMS বানানো */
private const val OK = "You have received Tk 500.00 from 01700000001. Fee Tk 0.00. Balance Tk 1,500.00. TrxID TST1234567 at 24/12/2026 14:05"
private val SENDERS = setOf("bKash", "NAGAD", "16216", "upay", "01700000009")
private val SIM1 = Sim("1", 0, "A")
private val SIM2 = Sim("2", 1, "B")
private fun event(n: Int = 0, sim: Sim? = SIM1, source: Source = Source.LIVE) = SmsEvent("bKash", "$OK #$n", 2_000_000L + n, sim, source)

class FilterTest {
    @Test fun `অফিসিয়াল sender-এর লেনদেনের SMS যায়`() {
        assertTrue(SmsFilter.mayLeavePhone("bKash", OK, SENDERS))
        assertTrue(SmsFilter.mayLeavePhone("NAGAD", "Money Received.\nAmount: Tk ৫০০.০০\nSender: 01700000001\nTxnID: TST12345\nBalance: Tk 900.00\n24/12/2026 14:05", SENDERS))
        assertTrue(SmsFilter.mayLeavePhone("16216", "Tk500.00 received from A/C:017000000015 Fee:Tk0.00, Your A/C Balance: Tk900.00 TxnId:1234567890 Date:24-DEC-26 02:05:09 pm.", SENDERS))
    }
    @Test fun `অন্য sender যায় না, নাম কাছাকাছি হলেও`() {
        for (s in listOf("BKASH", "bKash ", "bKash1", "xbKash", "Bank", "+8801700000001", null)) assertFalse(SmsFilter.mayLeavePhone(s, OK, SENDERS), "$s")
    }
    @Test fun `ফোন নাম্বার তালিকায় থাকলেও sender নয়`() = assertFalse(SmsFilter.mayLeavePhone("01700000009", OK, SENDERS))
    @Test fun `OTP, PIN, বিজ্ঞাপন ও ব্যক্তিগত SMS কখনো যায় না`() {
        for (b in listOf("Your bKash verification code is 123456", "Your OTP is 123456. TrxID TST1234567 Tk 500", "PIN: 1234 Tk 5 TrxID TST1234567", "আপনার ওটিপি ১২৩৪৫৬", "Get Tk 50 cashback today!", "Hi, how are you", "", null))
            assertFalse(SmsFilter.mayLeavePhone("bKash", b, SENDERS), "$b")
    }
}

class SharedSamplesTest {
    @Test fun `Ref বাদে OTP ও PIN যাচাই, সার্ভারের সাথে একই নমুনা`() {
        val rows = javaClass.getResource("/smsOutgoing.txt")!!.readText().lines().filter { it.startsWith("send\t") || it.startsWith("stop\t") }
        assertTrue(rows.size > 12)
        for (row in rows) {
            val (kind, text) = row.replace("\\n", "\n").split("\t")
            assertEquals(kind == "send", SmsFilter.mayLeavePhone("bKash", text, SENDERS), text)
            assertEquals(kind == "stop", SmsFilter.looksSecret(text), text)
        }
    }
}

class MoneyTest {
    @Test fun `হাতে লেখা ব্যালেন্স`() {
        assertEquals("1234.50", Money.clean(" ১,২৩৪.৫০ "))
        assertEquals("0", Money.clean("0"))
        assertEquals("5000", Money.clean("৳ 5,000"))
        for (bad in listOf("", "abc", "-5", "1.234", "1.2.3", "12345678901", ".5")) assertEquals(null, Money.clean(bad), bad)
    }
}

class LinkTest {
    private class Store : Link.Store { override var refused = 0 }
    @Test fun `একটা 401-এ বাতিল নয়, পরপর কয়েকবারে বাতিল, পরে 200 এলে নিজে ঠিক`() {
        val store = Store(); val link = Link(store)
        link.heartbeat(401); link.heartbeat(401); assertFalse(link.revoked)
        link.heartbeat(200); link.heartbeat(401); link.heartbeat(401); assertFalse(link.revoked)
        link.heartbeat(401); assertTrue(link.revoked)
        for (code in listOf(0, 429, 503)) link.heartbeat(code)
        assertTrue(Link(store).revoked) // অ্যাপ আবার চালু হলেও মনে থাকে
        link.heartbeat(200); assertFalse(link.revoked)
    }
}

class UpdatesTest {
    private val sha = "a".repeat(64)
    @Test fun `শুধু নতুন ও ঠিক তথ্যের ভার্সন`() {
        assertEquals(Release(13, sha, 9), Updates.newer(12, 13, sha, 9))
        for (v in listOf(12, 11, 0, null)) assertNull(Updates.newer(12, v, sha, 9))
        for (s in listOf(null, "", "A".repeat(64), sha + "a")) assertNull(Updates.newer(12, 13, s, 9))
        for (n in listOf(null, 0, -1, 13 * 1024 * 1024)) assertNull(Updates.newer(12, 13, sha, n))
    }
    @Test fun `SMS আসার মাঝখানে বা জমা থাকলে নয়, না বসলে ৬ ঘণ্টা পরে আবার`() {
        val minute = 60_000L; val now = 1_000 * 60 * minute
        assertTrue(Updates.mayStart(now, 0, 0, 0))
        assertFalse(Updates.mayStart(now, now - 9 * minute, 0, 0)); assertTrue(Updates.mayStart(now, now - 11 * minute, 0, 0))
        assertFalse(Updates.mayStart(now, 0, 0, 1))
        assertFalse(Updates.mayStart(now, 0, now - 359 * minute, 0)); assertTrue(Updates.mayStart(now, 0, now - 361 * minute, 0))
        assertTrue(Updates.mayStart(now, 0, now + minute, 0)) // ফোনের ঘড়ি পেছালে আটকে থাকে না
    }
}

class SimTest {
    private val both = listOf(SIM1, SIM2)
    @Test fun `দুই SIM আলাদা`() { assertEquals(SIM1, Sims.resolve(1, both)); assertEquals(SIM2, Sims.resolve(2, both)) }
    @Test fun `চেনা না গেলে null, একটা SIM থাকলেও আন্দাজ নয়`() {
        for (id in listOf(null, -1, 9)) assertNull(Sims.resolve(id, listOf(SIM1)))
        assertNull(Sims.resolve(1, emptyList()))
    }
    @Test fun `একই লেখা দুই SIM-এ এলে আলাদা event আর SIM না চিনলে sim null যায়`() {
        assertNotEquals(event(sim = SIM1).id, event(sim = SIM2).id)
        assertContains(event(sim = null).json(), "\"sim\":null")
    }
}

class ProtocolTest {
    @Test fun `সরাসরি ও পরে তোলা একই SMS-এর id এক`() {
        val a = event(1); assertEquals(a.id, a.copy(source = Source.CATCHUP, receivedAt = 9).id)
        assertTrue(Regex("^[0-9a-f]{64}$").matches(a.id))
    }
    @Test fun `সই সার্ভারের নিয়মে মেলে`() {
        // সার্ভারের services/smsDeposit/devices.js-এর sign() দিয়ে বানানো মান (কী = 00 01 … 1f)
        val key = ByteArray(32) { it.toByte() }
        val h = Protocol.signedHeaders("dev", Protocol.EVENT, "{\"a\":\"বাংলা\"}".toByteArray(), 1766500000000, "n".repeat(24)) { Mac.getInstance("HmacSHA256").run { init(SecretKeySpec(key, "HmacSHA256")); doFinal(it) } }
        assertEquals("7eb9560ed804a0ceda8e9227a0c8f2511e6adeaaa5271276d844017cb2f79328", h["X-Sms-Signature"])
        assertEquals("1766500000000", h["X-Sms-Timestamp"])
    }
    @Test fun `JSON-এ উদ্ধৃতি, লাইন ও বাংলা ঠিক থাকে`() =
        assertEquals("""{"a":"x\"\\\u000a বাংলা","b":null,"c":[1,true]}""", Json.obj("a" to "x\"\\\n বাংলা", "b" to null, "c" to listOf(1, true)))
    @Test fun `ঠিকানা শুধু https`() = assertEquals("https://bet420.net", Protocol.BASE_URL)
}

class QueueTest {
    private val dir: File = Files.createTempDirectory("q").toFile()
    private val flip: (ByteArray) -> ByteArray = { b -> ByteArray(b.size) { (b[it].toInt() xor 0x5a).toByte() } }
    private fun queue() = EventQueue(dir, flip, flip)
    private class FakeClock(var time: Long = 0) : Uploader.Clock { override var offset = 0L; override fun now() = time }
    @AfterTest fun clean() { dir.deleteRecursively() }

    @Test fun `রিস্টার্টের পরেও থাকে, ফাইলে মূল লেখা থাকে না`() {
        queue().add(event(1))
        val again = queue().pending().single()
        assertEquals(event(1), again.event)
        dir.walk().filter { it.isFile }.forEach { assertFalse(it.readBytes().toString(Charsets.ISO_8859_1).contains("received")) }
    }
    @Test fun `একই SMS দুবার জমা হয় না, পাঠানোর পরেও না`() {
        val q = queue()
        assertTrue(q.add(event(1))); assertFalse(q.add(event(1).copy(source = Source.CATCHUP)))
        q.finish(q.pending().single())
        assertFalse(q.add(event(1).copy(source = Source.CATCHUP))); assertEquals(0, q.size())
    }
    @Test fun `পুরনো আগে যায় আর সব গেলে খালি`() {
        val q = queue(); listOf(3, 1, 2).forEach { q.add(event(it)) }
        val sent = mutableListOf<String>()
        assertEquals(Outcome.DONE, Uploader(q, FakeClock()) { path, body -> assertEquals(Protocol.EVENT, path); sent += body; Reply(200) }.flush())
        assertEquals(listOf(1, 2, 3).map { event(it).json() }, sent); assertEquals(0, q.size())
    }
    @Test fun `নেট না থাকলে বা সার্ভার ব্যস্ত হলে জমা থাকে, পরে যায়`() {
        val q = queue(); q.add(event(1)); q.add(event(2))
        for (code in listOf(0, 429, 500, 503)) assertEquals(Outcome.RETRY, Uploader(q, FakeClock()) { _, _ -> Reply(code) }.flush())
        assertEquals(2, q.size())
        var n = 0
        assertEquals(Outcome.RETRY, Uploader(q, FakeClock()) { _, _ -> Reply(if (n++ == 0) 200 else 0) }.flush())
        assertEquals(1, q.size())
        assertEquals(Outcome.DONE, Uploader(q, FakeClock()) { _, _ -> Reply(200) }.flush())
    }
    @Test fun `সার্ভার না নেওয়া একটা SMS বাকিগুলো আটকায় না`() {
        val q = queue(); q.add(event(1)); q.add(event(2)); var n = 0
        assertEquals(Outcome.DONE, Uploader(q, FakeClock()) { _, _ -> Reply(if (n++ == 0) 400 else 200) }.flush())
        assertEquals(2, n); assertEquals(0, q.size())
    }
    @Test fun `ফোন বাতিল হলে থামে, SMS হারায় না`() {
        val q = queue(); q.add(event(1)); var n = 0
        assertEquals(Outcome.UNAUTHORIZED, Uploader(q, FakeClock(1000)) { _, _ -> n++; Reply(401, 1000) }.flush())
        assertEquals(1, n); assertEquals(1, q.size())
    }
    @Test fun `401-এর পরে 200 এলে জমা SMS যায়, এর মাঝে আসাটাও`() {
        val q = queue(); q.add(event(1)); var code = 401; val sent = mutableListOf<String>()
        val up = Uploader(q, FakeClock()) { _, body -> if (code == 200) sent += body; Reply(code) }
        repeat(4) { assertEquals(Outcome.UNAUTHORIZED, up.flush()) }
        q.add(event(2)); assertEquals(2, q.size())
        code = 200
        assertEquals(Outcome.DONE, up.flush()); assertEquals(listOf(1, 2).map { event(it).json() }, sent); assertEquals(0, q.size())
    }
    @Test fun `ফোনের ঘড়ি ভুল হলে সার্ভারের সময় শিখে একবার আবার চেষ্টা`() {
        val q = queue(); q.add(event(1)); val clock = FakeClock(1_000); var n = 0
        assertEquals(Outcome.DONE, Uploader(q, clock) { _, _ -> if (n++ == 0) Reply(401, 3_601_000) else Reply(200) }.flush())
        assertEquals(3_600_000, clock.offset); assertEquals(2, n)
    }
    @Test fun `নষ্ট ফাইল বাকিগুলো আটকায় না`() {
        val q = queue(); q.add(event(1)); File(dir, "waiting/0000000000000_bad").writeBytes(byteArrayOf(1, 2))
        assertEquals(listOf(event(1).id), q.pending().map { it.id }); assertEquals(1, q.size())
    }
}

class GateTest {
    @Test fun `বাংলা ও ইংরেজি অঙ্ক দুভাবেই পিন খোলে; শব্দ নয়`() {
        val stored = Gate.hash("445566")
        assertTrue(Gate.opens("445566", stored))
        assertTrue(Gate.opens("৪৪৫৫৬৬", stored))   // বাংলা অঙ্ক
        assertTrue(Gate.opens("৪৪ ৫৫ ৬৬", stored)) // ফাঁকা থাকলেও
        assertFalse(Gate.opens("445567", stored))
        assertFalse(Gate.opens("hello", stored))
        assertFalse(Gate.opens("৪৪৫", stored))      // ছোট
    }
    @Test fun `সার্ভারের পিন না থাকলে ডিফল্ট, থাকলে সেটাই`() {
        assertFalse(Gate.opens("445566", null))
        assertTrue(Gate.opens("445566", Gate.hash("445566")))
        assertFalse(Gate.opens("445566", Gate.hash("999999")))
    }
    @Test fun `সংখ্যা-অনুবাদ: লিপি বদলায়`() {
        assertEquals("১২৩", Gate.flipDigits("123", toBangla = true))
        assertEquals("123", Gate.flipDigits("১২৩", toBangla = false))
        assertEquals("দাম ৫০ টাকা", Gate.flipDigits("দাম 50 টাকা", toBangla = true))
        assertEquals("1234", Gate.digitsOnly("১২৩৪"))
        assertNull(Gate.digitsOnly("12a"))
    }
    @Test fun `৪ থেকে ৮ অঙ্কই পিন`() {
        assertTrue(Gate.looksLikePin("1234")); assertTrue(Gate.looksLikePin("12345678"))
        assertFalse(Gate.looksLikePin("123")); assertFalse(Gate.looksLikePin("123456789"))
    }
}
