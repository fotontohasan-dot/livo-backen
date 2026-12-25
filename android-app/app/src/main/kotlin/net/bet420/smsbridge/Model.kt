package net.bet420.smsbridge

import net.bet420.smsbridge.core.Sim
import org.json.JSONArray
import org.json.JSONObject

/** এই ফোনে জোড়া একটা নাম্বার। balance = বটের হিসাবে এখন কত (null = এখনো জানা নেই); expected, actual, diff শুধু না মিললে। */
data class Account(
    val id: Int, val provider: String, val type: String, val number: String, val slot: Int?, val mode: String, val balance: String?,
    val expected: String?, val actual: String?, val diff: String?, val inToday: String, val outToday: String
) {
    val mismatch: Boolean get() = diff != null
}

data class Tx(
    val id: Int, val accountId: Int, val title: String, val incoming: Boolean, val amount: String, val fee: String?, val before: String?, val after: String?,
    val at: Long, val other: String?, val trx: String?, val state: String, val deposit: Int?
)

/** History পাতায় কী দেখানো হবে */
data class Filter(val show: String = "all", val accountId: Int? = null, val trx: String = "")
data class Page(val items: List<Tx>, val more: Boolean)

/** অনুমতি ও ফোনের সেটিং ঠিক আছে কি না; null = এই ফোনে লাগে না */
data class Checks(
    val sms: Boolean = true, val phone: Boolean = true, val notes: Boolean = true, val battery: Boolean = true, val updates: Boolean = true,
    val unused: Boolean? = null, val autostart: Boolean = false
) {
    val allowed: Boolean get() = sms && phone && notes
}

enum class Screen { CONNECT, SETUP, HOME, HISTORY, TX, NUMBERS, ADD, ACCOUNT, SETTINGS }

/** পাতায় যা দেখা যায় তার সব; Screens শুধু এটা পড়ে */
data class UiState(
    val screen: Screen = Screen.HOME, val online: Boolean = false, val revoked: Boolean = false, val lastOk: Long = 0, val lastSms: Long = 0, val queued: Int = 0,
    val accounts: List<Account> = emptyList(), val sims: List<Sim> = emptyList(), val latest: List<Tx> = emptyList(),
    val history: Page = Page(emptyList(), false), val filter: Filter = Filter(), val tx: Tx? = null, val accountId: Int? = null,
    val checks: Checks = Checks(), val version: String = "", val newVersion: Int? = null, val updateError: Int = 0,
    val message: String? = null, val bad: Boolean = false, val busy: Boolean = false, val now: Long = 0
)

/** লেখার ঘরগুলো; পাতা আবার আঁকলেও হারায় না */
class Draft {
    var code = ""
    var simId: String? = null
    var kind = 0
    var number = ""
    var balance = ""
    var realBalance = ""
}

internal object Wire {
    private fun JSONObject.text(key: String): String? = if (isNull(key)) null else getString(key)
    private fun JSONObject.int(key: String): Int? = if (isNull(key)) null else getInt(key)
    private fun <T> JSONArray.each(read: (JSONObject) -> T): List<T> = (0 until length()).map { read(getJSONObject(it)) }

    fun accounts(all: JSONArray): List<Account> = all.each {
        Account(
            it.getInt("id"), it.getString("provider"), it.getString("type"), it.getString("number"), it.int("slot"), it.getString("mode"), it.text("balance"),
            it.text("expected"), it.text("actual"), it.text("diff"), it.getString("inToday"), it.getString("outToday")
        )
    }

    fun page(json: JSONObject): Page = Page(json.getJSONArray("items").each {
        Tx(
            it.getInt("id"), it.getInt("account_id"), it.getString("title"), it.getBoolean("incoming"), it.text("amount") ?: "0", it.text("fee"), it.text("before"), it.text("after"),
            it.getLong("at"), it.text("other"), it.text("trx"), it.getString("state"), it.int("deposit")
        )
    }, json.getBoolean("more"))
}
