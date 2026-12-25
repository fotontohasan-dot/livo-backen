package net.bet420.smsbridge

import android.Manifest.permission.*
import android.annotation.SuppressLint
import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.text.InputType
import android.text.format.DateFormat
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.WindowManager.LayoutParams.FLAG_SECURE
import android.widget.*
import net.bet420.smsbridge.core.Money

/** একটাই পাতা: সংযোগ, অনুমতি, ব্যাটারি, SIM, শেষ SMS, জমা কত, পরীক্ষা। */
class MainActivity : Activity() {
    private lateinit var page: LinearLayout
    private val bridge by lazy { Bridge.get(this) }
    private var message: String? = null

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        val pad = dp(20)
        page = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(pad, pad, pad, pad) }
        setContentView(ScrollView(this).apply { fitsSystemWindows = true; addView(page) })
    }

    override fun onResume() {
        super.onResume()
        BridgeService.start(this)
        draw()
        val shown = bridge.accounts
        bridge.background { if (bridge.heartbeat() && bridge.accounts != shown) runOnUiThread { draw() } }
    }

    override fun onRequestPermissionsResult(code: Int, names: Array<out String>, results: IntArray) {
        draw()
        readInbox()
    }

    /** অনুমতি পেলে বা জোড়া লাগলেই আগের SMS পাঠানো শুরু */
    private fun readInbox() = bridge.background { CatchUp.run(this); if (bridge.flush() == net.bet420.smsbridge.core.Outcome.RETRY) SendWorker.now(this) }

    private fun draw() {
        page.removeAllViews()
        val prefs = bridge.prefs
        val pairing = !bridge.paired || bridge.revoked
        window.setFlags(if (pairing) FLAG_SECURE else 0, FLAG_SECURE) // জোড়ার কোড স্ক্রিনশটে আসে না; বাকি পাতার স্ক্রিনশট নেওয়া যায়
        if (pairing) pairing()
        section(R.string.connection, when {
            bridge.revoked -> getString(R.string.conn_revoked)
            !bridge.paired -> getString(R.string.conn_none)
            prefs.lastFailed || prefs.lastOk == 0L -> getString(R.string.conn_bad, time(prefs.lastOk))
            else -> getString(R.string.conn_ok, time(prefs.lastOk))
        })
        if (bridge.paired) button(R.string.test_btn) { test() }
        message?.let { text(it, 16f) }
        if (bridge.paired) balances()
        updates()

        val missing = Phone.missing(this)
        val names = missing.map { getString(when (it) { READ_PHONE_STATE -> R.string.perm_phone; POST_NOTIFICATIONS -> R.string.perm_note; else -> R.string.perm_sms }) }.distinct()
        section(R.string.perms, if (missing.isEmpty()) getString(R.string.perms_ok) else getString(R.string.perms_bad, names.joinToString(", ")))
        if (missing.isNotEmpty()) {
            button(R.string.perms_btn) { requestPermissions(missing.toTypedArray(), 1) }
            button(R.string.settings_btn) { startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:$packageName"))) }
        }

        val free = Phone.batteryFree(this)
        section(R.string.battery, getString(if (free) R.string.battery_ok else R.string.battery_bad))
        if (!free) button(R.string.battery_btn) { askBattery() }
        // এই ফোনগুলো নিজের Autostart তালিকায় না থাকলে রিস্টার্টের পরে অ্যাপ চালু হতে দেয় না; সেটিংটা কোড থেকে পড়া যায় না
        if (Build.MANUFACTURER.lowercase() in AUTOSTART) text(getString(R.string.autostart), 15f)

        // অনেকদিন কেউ অ্যাপ না খুললে Android নিজে SMS-এর অনুমতি তুলে নেয়
        if (Build.VERSION.SDK_INT >= 30 && !packageManager.isAutoRevokeWhitelisted) {
            section(R.string.unused, getString(R.string.unused_bad))
            button(R.string.unused_btn) { startActivity(Intent(Intent.ACTION_AUTO_REVOKE_PERMISSIONS, Uri.parse("package:$packageName"))) }
        }

        section(R.string.sims, Phone.sims(this).orEmpty().joinToString("\n") { getString(R.string.sim_line, it.slot + 1, it.label) }.ifEmpty { getString(R.string.sim_none) })
        section(R.string.last_sms, time(prefs.lastSms))
        section(R.string.queued, bridge.queue.size().toString())
    }

    /** বটের হিসাবে প্রতিটা নাম্বারে কত আছে; না মিললে এখান থেকেই আসলটা বসানো যায় */
    private fun balances() {
        val all = bridge.accounts
        section(R.string.balances, getString(if (all.isEmpty()) R.string.balances_none else R.string.balances_help))
        for (a in all) {
            text(if (a.balance == null) getString(R.string.balance_unset, a.name) else getString(if (a.mismatch) R.string.balance_bad else R.string.balance_ok, a.name, a.balance), 18f)
            val input = EditText(this).apply {
                hint = getString(R.string.balance_hint)
                inputType = InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL
                importantForAutofill = android.view.View.IMPORTANT_FOR_AUTOFILL_NO
            }
            page.addView(input, MATCH_PARENT, WRAP_CONTENT)
            button(R.string.balance_btn) {
                val value = Money.clean(input.text.toString())
                if (value == null) { message = getString(R.string.balance_wrong); draw() } else run {
                    getString(when (bridge.setBalance(a.id, value)) { 200 -> R.string.balance_saved; 400 -> R.string.balance_wrong; 429 -> R.string.pair_wait; else -> R.string.no_net })
                }
            }
        }
    }

    private fun updates() {
        val new = bridge.prefs.release
        val error = bridge.prefs.updateError
        section(R.string.update, when {
            new == null -> getString(R.string.update_none, BuildConfig.VERSION_NAME)
            error != 0 -> getString(R.string.update_failed, new.version, error)
            else -> getString(R.string.update_ready, new.version)
        })
        if (!Updater.allowed(this)) {
            text(getString(R.string.update_off), 15f)
            button(R.string.update_allow) { startActivity(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:$packageName"))) }
        } else if (new != null) button(R.string.update_btn) {
            run {
                getString(when (Updater.install(this, true)) {
                    Updater.Result.STARTED -> R.string.update_started
                    Updater.Result.NO_NET -> R.string.no_net
                    Updater.Result.BAD_FILE -> R.string.update_bad
                })
            }
        }
    }

    private fun pairing() {
        text(getString(R.string.pair_title), 20f)
        text(getString(R.string.pair_help), 15f)
        val input = EditText(this).apply {
            hint = getString(R.string.pair_hint)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
            importantForAutofill = android.view.View.IMPORTANT_FOR_AUTOFILL_NO
        }
        page.addView(input, MATCH_PARENT, WRAP_CONTENT)
        button(R.string.pair_btn) {
            val code = input.text.toString()
            run {
                val result = bridge.pair(code)
                if (result == 200) { bridge.heartbeat(); readInbox() }
                getString(when (result) { 200 -> R.string.pair_ok; 0, in 500..599 -> R.string.no_net; 429 -> R.string.pair_wait; else -> R.string.pair_bad })
            }
        }
    }

    private fun test() = run {
        val ok = bridge.heartbeat()
        CatchUp.run(this)
        bridge.flush()
        getString(if (ok) R.string.test_ok else if (bridge.revoked) R.string.conn_revoked else R.string.no_net)
    }

    /** পেছনে কাজ, শেষে ফল দেখানো */
    private fun run(work: () -> String) {
        message = getString(R.string.working)
        draw()
        bridge.background {
            val result = try { work() } catch (_: Exception) { getString(R.string.no_net) }
            runOnUiThread { message = result; BridgeService.start(this); draw() }
        }
    }

    // Play Store-এর জন্য নয়; মালিকের পেমেন্ট ফোনে সবসময় চালু থাকাই অ্যাপের কাজ
    @SuppressLint("BatteryLife")
    private fun askBattery() = startActivity(Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:$packageName")))

    private fun time(at: Long): String = if (at == 0L) getString(R.string.never) else DateFormat.format("dd/MM hh:mm a", at).toString()
    private fun dp(v: Int) = (v * resources.displayMetrics.density).toInt()
    private fun text(value: String, size: Float) = page.addView(TextView(this).apply { text = value; textSize = size; setPadding(0, dp(4), 0, dp(4)) })
    private fun section(title: Int, value: String) {
        page.addView(TextView(this).apply { setText(title); textSize = 14f; alpha = 0.7f; setPadding(0, dp(18), 0, 0) })
        text(value, 18f)
    }
    private fun button(label: Int, action: () -> Unit) = page.addView(Button(this).apply { setText(label); minHeight = dp(52); setOnClickListener { action() } }, MATCH_PARENT, WRAP_CONTENT)

    private companion object { val AUTOSTART = setOf("xiaomi", "redmi", "poco", "vivo", "oppo", "realme", "infinix", "tecno", "itel", "huawei", "honor") }
}
