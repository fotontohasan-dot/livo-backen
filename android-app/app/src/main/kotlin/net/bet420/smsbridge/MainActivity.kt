package net.bet420.smsbridge

import android.Manifest.permission.POST_NOTIFICATIONS
import android.Manifest.permission.READ_PHONE_STATE
import android.annotation.SuppressLint
import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import net.bet420.smsbridge.core.Money
import net.bet420.smsbridge.core.Outcome

/** পাতা বদলানো ও কাজগুলো। চেহারা Screens.kt-তে, সার্ভারের সাথে কথা Bridge.kt-তে। */
class MainActivity : Activity(), Actions {
    private val bridge by lazy { Bridge.get(this) }
    private val draft = Draft()
    private var s = UiState()
    private var shown: Screens? = null
    /** কোন পাতা থেকে এসেছে; Back চাপলে সেখানে */
    private var from = Screen.HOME
    // পিন খোলার পর SETUP-এ অ্যাপ নিজে একে একে অনুমতি চায়; প্রতিটি একবারই, যাতে লুপ না হয়
    private var askedRuntime = false
    private var askedSettings = false
    private var askedBattery = false
    private var askedUpdates = false

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        if (!Unlock.granted) { startActivity(Intent(this, TranslateActivity::class.java)); finish(); return } // পিন ছাড়া ঢোকা যায় না
        s = s.copy(screen = if (!bridge.paired) Screen.CONNECT else if (needsSetup()) Screen.SETUP else Screen.HOME)
    }

    /** জরুরি অনুমতি (SMS/ফোন/নোটিফিকেশন) বা ব্যাটারি-ছাড় বাকি থাকলে SETUP লাগবে */
    private fun needsSetup(): Boolean = Phone.missing(this).isNotEmpty() || !Phone.batteryFree(this)

    override fun onStop() {
        super.onStop()
        if (!isChangingConfigurations) { Unlock.granted = false; finish() } // ব্যাকগ্রাউন্ডে গেলে আবার পিন লাগবে
    }

    override fun onResume() {
        super.onResume()
        if (isFinishing || !Unlock.granted) return
        BridgeService.start(this)
        render()
        refresh()
        autoSetup()
    }

    override fun onRequestPermissionsResult(code: Int, names: Array<out String>, results: IntArray) {
        readInbox()
        render()
        autoSetup() // পরের ধাপে (ব্যাটারি/আপডেট) নিজে এগোয়; দুবার না বললে সেটিং পাতা খোলে
    }

    /**
     * পিন খোলার পর অ্যাপ নিজে একটার পর একটা অনুমতি চায়। ক্রম: SMS/ফোন/নোটিফিকেশন → ব্যাটারি-ছাড় → আপডেট।
     * জরুরিগুলো (SMS/ফোন/নোটিফিকেশন ও ব্যাটারি) না পাওয়া পর্যন্ত HOME খোলে না। প্রতিটি ধাপ একবারই চায়,
     * তাই রাজি না হলেও বারবার পপ-আপ আসে না — বাকিটা SETUP পাতার বোতামে চাপলে।
     */
    private fun autoSetup() {
        if (s.screen != Screen.SETUP || s.busy || !Unlock.granted) return
        val missing = Phone.missing(this)
        if (missing.isNotEmpty()) {
            if (!askedRuntime) { askedRuntime = true; requestPermissions(missing.toTypedArray(), 1) }
            else if (!askedSettings && missing.any { !shouldShowRequestPermissionRationale(it) }) { askedSettings = true; phoneSettings() }
            return
        }
        if (!Phone.batteryFree(this)) { if (!askedBattery) { askedBattery = true; battery() }; return }
        if (!Updater.allowed(this) && !askedUpdates) { askedUpdates = true; allowUpdates(); return } // ঐচ্ছিক: একবার চেয়ে এগিয়ে যাই
        go(Screen.HOME)
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        if (s.screen in setOf(Screen.HOME, Screen.CONNECT, Screen.SETUP)) finish() else back()
    }

    // ---- আঁকা ----
    private fun render() {
        val prefs = bridge.prefs
        val missing = Phone.missing(this)
        val release = prefs.release
        s = s.copy(
            online = !prefs.lastFailed && prefs.lastOk > 0, revoked = bridge.revoked, lastOk = prefs.lastOk, lastSms = prefs.lastSms, queued = bridge.queue.size(),
            accounts = bridge.accounts, sims = Phone.sims(this).orEmpty(), version = BuildConfig.VERSION_NAME, newVersion = release?.version, updateError = prefs.updateError,
            now = System.currentTimeMillis(),
            checks = Checks(
                sms = missing.none { it != READ_PHONE_STATE && it != POST_NOTIFICATIONS }, phone = READ_PHONE_STATE !in missing, notes = POST_NOTIFICATIONS !in missing,
                battery = Phone.batteryFree(this), updates = Updater.allowed(this),
                // অনেকদিন কেউ অ্যাপ না খুললে Android নিজে SMS-এর অনুমতি তুলে নেয়
                unused = if (Build.VERSION.SDK_INT >= 30) packageManager.isAutoRevokeWhitelisted else null,
                autostart = Build.MANUFACTURER.lowercase() in AUTOSTART
            )
        )
        val y = shown?.scroll?.scrollY ?: 0
        val next = Screens(this, s, draft, this)
        setContentView(next.view())
        next.scroll.post { next.scroll.scrollTo(0, y) }
        shown = next
    }

    private fun show(screen: Screen) {
        if (screen != s.screen) shown = null
        s = s.copy(screen = screen, message = null, bad = false)
        render()
    }

    /** পেছনে কাজ, শেষে ফল। work ভুলের লেখা দেয়, ঠিক হলে null; done মূল thread-এ চলে। */
    private fun run(okText: Int?, done: () -> Unit = {}, work: () -> Int?) {
        s = s.copy(busy = true, bad = false, message = getString(R.string.working))
        render()
        bridge.background {
            val error = try { work() } catch (_: Exception) { R.string.no_net }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                s = s.copy(busy = false, bad = error != null, message = (error ?: okText)?.let(::getString))
                if (error == null) done()
                render()
            }
        }
    }

    /** খোলার সময় চুপচাপ নতুন তথ্য; লেখার পাতায় থাকলে পাতা আবার আঁকা হয় না, যাতে লেখা না আটকায় */
    private fun refresh() {
        if (!bridge.paired) return
        bridge.background {
            bridge.heartbeat()
            val latest = bridge.history(Filter(), null, 3)
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                if (latest != null) s = s.copy(latest = latest.items)
                if (s.screen !in setOf(Screen.CONNECT, Screen.ADD, Screen.ACCOUNT, Screen.HISTORY) && !s.busy) render()
            }
        }
    }

    /** অনুমতি পেলে বা জোড়া লাগলেই আগের SMS পাঠানো শুরু */
    private fun readInbox() {
        bridge.background { CatchUp.run(this); if (bridge.flush() == Outcome.RETRY) SendWorker.now(this) }
        refresh()
    }

    // ---- কাজ ----
    override fun go(screen: Screen) {
        if (screen == Screen.ADD && s.screen != Screen.ADD) from = s.screen
        show(screen)
        if (screen == Screen.HISTORY) load(s.filter) else if (screen == Screen.HOME) refresh()
    }

    override fun back() {
        val target = if (s.screen in setOf(Screen.TX, Screen.ACCOUNT, Screen.ADD)) from else Screen.HOME
        show(target)
    }

    override fun connect() {
        val code = draft.code
        run(null, { draft.code = ""; shown = null; s = s.copy(screen = Screen.SETUP); BridgeService.start(this); readInbox(); autoSetup() }) {
            when (bridge.pair(code)) { 200 -> { bridge.heartbeat(); null }; 0, in 500..599 -> R.string.no_net; 429 -> R.string.wait; else -> R.string.code_bad }
        }
    }

    override fun allow() {
        val missing = Phone.missing(this)
        if (missing.isNotEmpty()) requestPermissions(missing.toTypedArray(), 1)
    }

    // Play Store-এর জন্য নয়; মালিকের পেমেন্ট ফোনে সবসময় চালু থাকাই অ্যাপের কাজ
    @SuppressLint("BatteryLife")
    override fun battery() = open(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS)
    override fun allowUpdates() = open(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES)
    override fun unused() { if (Build.VERSION.SDK_INT >= 30) open(Intent.ACTION_AUTO_REVOKE_PERMISSIONS) }
    override fun phoneSettings() = open(Settings.ACTION_APPLICATION_DETAILS_SETTINGS)
    private fun open(action: String) = startActivity(Intent(action, Uri.parse("package:$packageName")))

    override fun openTx(tx: Tx) { from = s.screen; s = s.copy(tx = tx); show(Screen.TX) }
    override fun openAccount(id: Int) { from = s.screen; draft.realBalance = ""; s = s.copy(accountId = id); show(Screen.ACCOUNT) }

    override fun filter(filter: Filter) = load(filter)
    override fun older() = load(s.filter, s.history.items.lastOrNull()?.id)
    private fun load(filter: Filter, before: Int? = null) {
        s = s.copy(filter = filter)
        var page: Page? = null
        run(null, {
            // এর মধ্যে ছাঁকনি বদলে গেলে পুরনো উত্তর বাদ
            page?.takeIf { s.filter == filter }?.let { p -> s = s.copy(history = if (before == null) p else Page(s.history.items + p.items, p.more)) }
        }) { page = bridge.history(filter, before, 30); if (page == null) R.string.no_net else null }
    }

    override fun saveNumber() {
        val sim = draft.simId ?: return
        val (provider, type) = Screens.KINDS[draft.kind]
        val balance = draft.balance.takeIf { it.isNotBlank() }?.let { Money.clean(it) ?: return wrong(R.string.e_balance) }
        val number = draft.number
        if (number.count(Char::isDigit) < 11) return wrong(R.string.e_number)
        run(R.string.number_saved, { draft.number = ""; draft.balance = ""; shown = null; s = s.copy(screen = Screen.NUMBERS) }) { error(bridge.addNumber(sim, provider, type, number, balance)) }
    }

    override fun saveBalance(accountId: Int) {
        val value = Money.clean(draft.realBalance) ?: return wrong(R.string.e_balance)
        run(R.string.balance_saved, { draft.realBalance = "" }) { error(bridge.setBalance(accountId, value)) }
    }

    private fun wrong(text: Int) { s = s.copy(bad = true, message = getString(text)); render() }
    /** সার্ভারের ছোট কোড → লেখা; null = ঠিক আছে */
    private fun error(code: String?): Int? = when (code) {
        null -> null
        "INVALID_NUMBER" -> R.string.e_number
        "NUMBER_NOT_ON_SITE" -> R.string.e_site
        "NUMBER_ON_OTHER_PHONE" -> R.string.e_other
        "SIM_BUSY" -> R.string.e_busy
        "SIM_NOT_FOUND" -> R.string.e_sim
        "INVALID_BALANCE" -> R.string.e_balance
        "RATE_LIMITED" -> R.string.wait
        else -> R.string.no_net
    }

    override fun test() = run(R.string.test_ok, { BridgeService.start(this) }) {
        val ok = bridge.heartbeat()
        CatchUp.run(this)
        bridge.flush()
        if (ok) null else if (bridge.revoked) R.string.note_revoked else R.string.no_net
    }

    override fun update() {
        if (!Updater.allowed(this)) return allowUpdates()
        run(R.string.update_started) {
            when (Updater.install(this, true)) { Updater.Result.STARTED -> null; Updater.Result.NO_NET -> R.string.no_net; Updater.Result.BAD_FILE -> R.string.update_bad }
        }
    }

    private companion object { val AUTOSTART = setOf("xiaomi", "redmi", "poco", "vivo", "oppo", "realme", "infinix", "tecno", "itel", "huawei", "honor") }
}
