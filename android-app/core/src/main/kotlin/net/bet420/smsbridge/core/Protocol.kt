package net.bet420.smsbridge.core

import java.security.MessageDigest

enum class Source(val wire: String) { LIVE("live"), CATCHUP("catchup") }

/** একটা SMS। receivedAt = ফোনে আসার সময়। */
data class SmsEvent(val sender: String, val body: String, val receivedAt: Long, val sim: Sim?, val source: Source) {
    /** সরাসরি এলে বা পরে ইনবক্স থেকে তুললে একই id। সময় ধরা হয় না: ইনবক্সের সময় সব ফোনে এক রকম নয়, আর লেখায় TrxID বা ব্যালেন্স ও সময় থাকেই। */
    val id: String = Protocol.sha256Hex(listOf(sim?.id ?: "-", sender, body).joinToString("\u0000").toByteArray())

    /** clockOffset = সার্ভারের ঘড়ি − ফোনের ঘড়ি */
    fun json(clockOffset: Long = 0): String = Json.obj(
        "event_id" to id, "sender" to sender, "body" to body, "received_at" to receivedAt + clockOffset, "source" to source.wire,
        "sim" to sim?.let { mapOf("id" to it.id, "slot" to it.slot, "label" to it.label) }
    )
}

data class Status(val battery: Int, val charging: Boolean, val version: String, val sims: List<Sim>?, val queued: Int, val permissionsOk: Boolean) {
    fun json(): String = Json.obj(
        "battery" to battery, "charging" to charging, "app_version" to version, "queue" to queued, "permissions_ok" to permissionsOk,
        "sims" to sims?.map { mapOf("id" to it.id, "slot" to it.slot, "label" to it.label) }
    )
}

object Protocol {
    const val BASE_URL = "https://bet420.net"
    const val PAIR = "/wallet-callback/sms/pair"
    const val EVENT = "/wallet-callback/sms/event"
    const val HEARTBEAT = "/wallet-callback/sms/heartbeat"
    const val BALANCE = "/wallet-callback/sms/balance"
    const val NUMBER = "/wallet-callback/sms/number"
    const val HISTORY = "/wallet-callback/sms/history"
    const val APP = "/wallet-callback/sms/app"

    fun hex(bytes: ByteArray): String = bytes.joinToString("") { "%02x".format(it) }
    fun sha256Hex(bytes: ByteArray): String = hex(MessageDigest.getInstance("SHA-256").digest(bytes))

    /** সই হয় পাঠানোর মুহূর্তে, তাই অফলাইনে জমা SMS পরে গেলেও সময় ঠিক থাকে */
    fun signedHeaders(deviceId: String, path: String, body: ByteArray, now: Long, nonce: String, mac: (ByteArray) -> ByteArray): Map<String, String> {
        val text = listOf("POST", path, now.toString(), nonce, sha256Hex(body)).joinToString("\n")
        return mapOf("X-Sms-Device" to deviceId, "X-Sms-Timestamp" to now.toString(), "X-Sms-Nonce" to nonce, "X-Sms-Signature" to hex(mac(text.toByteArray())))
    }
}

object Money {
    /** হাতে লেখা টাকা (বাংলা অঙ্ক, কমা, ৳ চলে) → "1234.50"; ঠিক না হলে null */
    fun clean(text: String): String? {
        val s = SmsFilter.normalize(text).replace(Regex("[,৳ ]"), "")
        return s.takeIf { Regex("[0-9]{1,10}(\\.[0-9]{1,2})?").matches(it) }
    }
}

/** শুধু লেখার জন্য ছোট JSON; কোনো লাইব্রেরি লাগে না */
object Json {
    fun obj(vararg pairs: Pair<String, Any?>): String = write(pairs.toMap())

    private fun write(v: Any?): String = when (v) {
        null -> "null"
        is String -> quote(v)
        is Number, is Boolean -> v.toString()
        is Map<*, *> -> v.entries.joinToString(",", "{", "}") { quote(it.key.toString()) + ":" + write(it.value) }
        is List<*> -> v.joinToString(",", "[", "]") { write(it) }
        else -> throw IllegalArgumentException("JSON: ${v::class}")
    }

    private fun quote(s: String): String = buildString {
        append('"')
        for (c in s) when {
            c == '"' || c == '\\' -> append('\\').append(c)
            c < ' ' || c.isSurrogate() || c == '\u2028' || c == '\u2029' -> append("\\u%04x".format(c.code))
            else -> append(c)
        }
        append('"')
    }
}
