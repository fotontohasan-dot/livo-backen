package net.bet420.smsbridge

import android.content.Context
import android.os.BatteryManager
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.security.keystore.KeyProtection
import net.bet420.smsbridge.core.*
import org.json.JSONObject
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.security.KeyStore
import java.security.SecureRandom
import java.util.concurrent.Executors
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.Mac
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.SecretKeySpec

/** দুটো কী-ই Android Keystore-এ: সইয়ের কী একবার ঢোকানোর পরে অ্যাপ নিজেও আর পড়তে পারে না। */
private object Keys {
    private const val SIGN = "bridge-sign"
    private const val STORE = "bridge-store"
    private val ks: KeyStore get() = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }

    fun saveSigningKey(raw: ByteArray) {
        ks.setEntry(SIGN, KeyStore.SecretKeyEntry(SecretKeySpec(raw, "HmacSHA256")), KeyProtection.Builder(KeyProperties.PURPOSE_SIGN).build())
        raw.fill(0)
    }
    fun forgetSigningKey() = ks.deleteEntry(SIGN)
    fun mac(data: ByteArray): ByteArray = Mac.getInstance("HmacSHA256").run { init(ks.getKey(SIGN, null)); doFinal(data) }

    @Synchronized
    private fun storeKey(): SecretKey = ks.getKey(STORE, null) as SecretKey? ?: KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").run {
        init(KeyGenParameterSpec.Builder(STORE, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).setKeySize(256).build())
        generateKey()
    }
    fun seal(plain: ByteArray): ByteArray = Cipher.getInstance("AES/GCM/NoPadding").run { init(Cipher.ENCRYPT_MODE, storeKey()); iv + doFinal(plain) }
    fun open(sealed: ByteArray): ByteArray = Cipher.getInstance("AES/GCM/NoPadding").run {
        init(Cipher.DECRYPT_MODE, storeKey(), GCMParameterSpec(128, sealed, 0, 12)); doFinal(sealed, 12, sealed.size - 12)
    }
}

/** ফোনের সেটিং: কোনো গোপন কিছু এখানে থাকে না */
class Prefs(context: Context) : Uploader.Clock, Link.Store {
    private val p = context.getSharedPreferences("bridge", Context.MODE_PRIVATE)
    var deviceId: String?
        get() = p.getString("device", null)
        set(v) = p.edit().putString("device", v).apply()
    var senders: Set<String>
        get() = p.getStringSet("senders", emptySet()).orEmpty().toSet()
        set(v) = p.edit().putStringSet("senders", v).apply()
    override var refused: Int
        get() = p.getInt("refused", 0)
        set(v) = p.edit().putInt("refused", v).apply()
    var lastOk: Long
        get() = p.getLong("lastOk", 0)
        set(v) = p.edit().putLong("lastOk", v).apply()
    var lastFailed: Boolean
        get() = p.getBoolean("lastFailed", false)
        set(v) = p.edit().putBoolean("lastFailed", v).apply()
    var lastSms: Long
        get() = p.getLong("lastSms", 0)
        set(v) = p.edit().putLong("lastSms", v).apply()
    var pairedAt: Long
        get() = p.getLong("pairedAt", 0)
        set(v) = p.edit().putLong("pairedAt", v).apply()
    /** ছদ্মবেশী অনুবাদ অ্যাপের গেট পিনের হ্যাশ; অ্যাডমিন থেকে বদলালে পরের heartbeat-এ নতুন হয়। null = ডিফল্ট। */
    var gatePinHash: String?
        get() = p.getString("gatePin", null)
        set(v) = p.edit().putString("gatePin", v).apply()
    /** সার্ভারে থাকা নতুন ভার্সন; এই অ্যাপটাই সবশেষ হলে null */
    var release: Release?
        get() = Updates.newer(BuildConfig.VERSION_CODE, p.getInt("newVersion", 0), p.getString("newSha256", null), p.getInt("newSize", 0))
        set(v) = p.edit().putInt("newVersion", v?.version ?: 0).putString("newSha256", v?.sha256).putInt("newSize", v?.size ?: 0).apply()
    var lastUpdateTry: Long
        get() = p.getLong("lastUpdateTry", 0)
        set(v) = p.edit().putLong("lastUpdateTry", v).apply()
    /** বসেনি এমন হলে Android-এর কোড, নইলে 0 */
    var updateError: Int
        get() = p.getInt("updateError", 0)
        set(v) = p.edit().putInt("updateError", v).apply()
    override var offset: Long
        get() = p.getLong("offset", 0)
        set(v) = p.edit().putLong("offset", v).apply()
    override fun now(): Long = System.currentTimeMillis()
}

/** অ্যাপের সব অংশ (SMS, সার্ভিস, WorkManager, পাতা) এর মাধ্যমেই কাজ করে */
class Bridge private constructor(private val app: Context) {
    val prefs = Prefs(app)
    val queue = EventQueue(File(app.noBackupFilesDir, "queue"), Keys::seal, Keys::open)
    private val uploader = Uploader(queue, prefs) { path, body -> post(path, body).reply }
    private val link = Link(prefs)
    private val worker = Executors.newSingleThreadExecutor()

    val paired: Boolean get() = prefs.deviceId != null
    /** সার্ভার পরপর কয়েকবার চেনেনি। তখনও SMS জমা হয় ও heartbeat চলে, তাই ভুল হলে নিজে ঠিক হয়। */
    val revoked: Boolean get() = link.revoked
    /** শুধু মেমরিতে; প্রতি heartbeat-এ সার্ভার থেকে আসে */
    @Volatile var accounts: List<Account> = emptyList()
        private set
    private class Response(val reply: Reply, val json: JSONObject?)

    fun background(block: () -> Unit) = worker.execute {
        try { block() } catch (e: Exception) { android.util.Log.w("bridge", e.javaClass.simpleName) } // SMS-এর লেখা কখনো লগে নয়
    }

    /** সরাসরি আসা বা পরে তোলা SMS; ফিল্টার পার না হলে কোথাও জমা হয় না */
    fun accept(event: SmsEvent): Boolean {
        if (!paired || !SmsFilter.mayLeavePhone(event.sender, event.body, prefs.senders)) return false
        val added = queue.add(event)
        if (added && event.receivedAt > prefs.lastSms) prefs.lastSms = event.receivedAt
        return added
    }

    /** জমা SMS পাঠানো। বাকি থাকলে WorkManager আবার চেষ্টা করে; সার্ভার না চিনলে পরের heartbeat-এর সাথে। */
    fun flush(): Outcome = if (paired) uploader.flush() else Outcome.UNAUTHORIZED

    fun heartbeat(): Boolean {
        if (!paired) return false
        val battery = app.getSystemService(BatteryManager::class.java)
        val status = Status(
            battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY).coerceIn(0, 100), battery.isCharging, BuildConfig.VERSION_NAME,
            Phone.sims(app), queue.size(), Phone.missing(app).isEmpty()
        ).json()
        var r = post(Protocol.HEARTBEAT, status)
        if (r.reply.code == 401 && uploader.learnClock(r.reply)) r = post(Protocol.HEARTBEAT, status)
        link.heartbeat(r.reply.code)
        val ok = r.reply.code == 200
        prefs.lastFailed = !ok
        if (ok) {
            prefs.lastOk = System.currentTimeMillis()
            uploader.learnClock(r.reply)
            saveSenders(r.json)
            r.json?.optString("gate_pin")?.takeIf { it.length == 64 }?.let { prefs.gatePinHash = it }
            r.json?.optJSONArray("accounts")?.let { accounts = Wire.accounts(it) }
            val offer = r.json?.optJSONObject("app")
            val found = Updates.newer(BuildConfig.VERSION_CODE, offer?.optInt("version"), offer?.optString("sha256"), offer?.optInt("size"))
            if (found != prefs.release) { prefs.release = found; prefs.updateError = 0; prefs.lastUpdateTry = 0 }
        }
        return ok
    }

    /** জমা SMS আগে যায়, তারপর ব্যালেন্স: এর আগের SMS আর হিসাবে লাগে না। @return null = বসেছে, নইলে সার্ভারের ছোট কোড */
    fun setBalance(account: Int, balance: String): String? =
        if (flush() != Outcome.DONE) NO_NET else change(Protocol.BALANCE, Json.obj("account_id" to account, "balance" to balance))

    /** SIM-এ নাম্বার জোড়া; সার্ভার যেন এখনকার SIM চেনে, তাই আগে heartbeat। @return null = জোড়া লেগেছে, নইলে সার্ভারের ছোট কোড */
    fun addNumber(sim: String, provider: String, type: String, number: String, balance: String?): String? {
        if (!heartbeat()) return NO_NET
        flush()
        return change(Protocol.NUMBER, Json.obj("sim_id" to sim, "provider" to provider, "type" to type, "number" to number, "balance" to balance))
    }

    private fun change(path: String, body: String): String? {
        val r = post(path, body)
        if (r.reply.code == 200) { heartbeat(); return null }
        return r.json?.optString("error")?.takeIf { it.isNotEmpty() } ?: NO_NET
    }

    /** সার্ভারে জমা লেনদেন, নতুন আগে; before = শেষ দেখা সারির id। না আনা গেলে null */
    fun history(filter: Filter, before: Int?, limit: Int): Page? {
        val r = post(Protocol.HISTORY, Json.obj("show" to filter.show, "account_id" to filter.accountId, "trx" to filter.trx, "before" to before, "limit" to limit))
        return if (r.reply.code == 200 && r.json != null) Wire.page(r.json) else null
    }

    /** নতুন ভার্সনের ফাইল; পুরোটা এসেছে ও ছাপ মিলেছে তবেই true */
    fun download(release: Release, target: File): Boolean {
        var c: HttpURLConnection? = null
        return try {
            val body = "{}".toByteArray()
            c = open(Protocol.APP, body, signed(Protocol.APP, body) ?: return false)
            c.readTimeout = 60_000
            if (c.responseCode != 200) return false
            val digest = java.security.MessageDigest.getInstance("SHA-256")
            var total = 0L
            c.inputStream.use { input ->
                target.outputStream().use { out ->
                    val buffer = ByteArray(64 * 1024)
                    while (total <= release.size) {
                        val n = input.read(buffer)
                        if (n < 0) break
                        total += n
                        digest.update(buffer, 0, n)
                        out.write(buffer, 0, n)
                    }
                }
            }
            total == release.size.toLong() && Protocol.hex(digest.digest()) == release.sha256
        } catch (_: java.io.IOException) {
            false
        } finally {
            c?.disconnect()
        }
    }

    /** @return HTTP কোড; 200 = জোড়া লেগেছে */
    fun pair(code: String): Int {
        val r = request(Protocol.PAIR, Json.obj("code" to code, "app_version" to BuildConfig.VERSION_NAME).toByteArray(), emptyMap())
        val j = r.json
        if (r.reply.code != 200 || j == null) return if (r.reply.code == 200) 0 else r.reply.code
        val key = j.getString("key")
        Keys.saveSigningKey(ByteArray(key.length / 2) { key.substring(it * 2, it * 2 + 2).toInt(16).toByte() })
        queue.clear()
        prefs.deviceId = j.getString("device_id")
        link.reset()
        prefs.pairedAt = System.currentTimeMillis()
        uploader.learnClock(r.reply)
        saveSenders(j)
        j.optString("gate_pin").takeIf { it.length == 64 }?.let { prefs.gatePinHash = it }
        return 200
    }

    private fun saveSenders(j: JSONObject?) {
        val all = j?.optJSONObject("senders") ?: return
        prefs.senders = all.keys().asSequence().flatMap { k -> all.getJSONArray(k).let { a -> (0 until a.length()).map(a::getString) } }.toSet()
    }

    private fun post(path: String, body: String): Response {
        val bytes = body.toByteArray()
        return request(path, bytes, signed(path, bytes) ?: return Response(Reply(401), null))
    }

    private fun signed(path: String, body: ByteArray): Map<String, String>? {
        val device = prefs.deviceId ?: return null
        val nonce = Protocol.hex(ByteArray(16).also(SecureRandom()::nextBytes))
        return Protocol.signedHeaders(device, path, body, prefs.now() + prefs.offset, nonce, Keys::mac)
    }

    private fun open(path: String, body: ByteArray, headers: Map<String, String>): HttpURLConnection {
        val c = URL(Protocol.BASE_URL + path).openConnection() as HttpURLConnection
        c.requestMethod = "POST"
        c.connectTimeout = 10_000
        c.readTimeout = 20_000
        c.instanceFollowRedirects = false // সই করা তথ্য অন্য ঠিকানায় যাবে না
        c.useCaches = false
        c.doOutput = true
        c.setRequestProperty("Content-Type", "application/json")
        headers.forEach(c::setRequestProperty)
        c.setFixedLengthStreamingMode(body.size)
        c.outputStream.use { it.write(body) }
        return c
    }

    private fun request(path: String, body: ByteArray, headers: Map<String, String>): Response {
        var c: HttpURLConnection? = null
        return try {
            c = open(path, body, headers)
            val code = c.responseCode
            val text = (if (code < 400) c.inputStream else c.errorStream)?.use { it.readBytes().take(200_000).toByteArray().toString(Charsets.UTF_8) }
            val json = try { JSONObject(text.orEmpty()) } catch (_: Exception) { null }
            // আমাদের সার্ভারের উত্তর JSON; মাঝখানের কোনো পাতা (ওয়াইফাই লগইন ইত্যাদি) সফল ধরা হয় না
            Response(Reply(if (json == null || code in 300..399) 0 else code, json?.optLong("serverTime")?.takeIf { it > 0 }), json)
        } catch (_: java.io.IOException) {
            Response(Reply(0), null)
        } finally {
            c?.disconnect()
        }
    }

    companion object {
        private const val NO_NET = "NO_NET"
        @Volatile private var instance: Bridge? = null
        fun get(context: Context): Bridge = instance ?: synchronized(this) { instance ?: Bridge(context.applicationContext).also { instance = it } }
    }
}
