package net.bet420.smsbridge

import android.app.Activity
import android.graphics.Bitmap
import android.graphics.Canvas
import android.view.View
import android.view.View.MeasureSpec.EXACTLY
import android.view.View.MeasureSpec.makeMeasureSpec
import android.view.ViewGroup
import android.widget.EditText
import android.widget.TextView
import net.bet420.smsbridge.core.Sim
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.io.File
import java.lang.reflect.Proxy

/** প্রতিটা পাতা বানানো তথ্য দিয়ে আঁকে, ছবি রাখে app/build/screens/-এ, আর বোতাম ঠিক কাজ ডাকে কি না দেখে। */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [34], qualifiers = "w392dp-h800dp-xhdpi", application = android.app.Application::class)
class ScreensTest {
    private val activity: Activity = Robolectric.buildActivity(Activity::class.java).get().apply { setTheme(R.style.App) }
    private val called = mutableListOf<String>()
    private val actions = Proxy.newProxyInstance(javaClass.classLoader, arrayOf(Actions::class.java)) { _, m, args -> called.add(m.name + (args?.joinToString(",", "(", ")") ?: "")); null } as Actions
    private val now = System.currentTimeMillis()
    private fun ago(min: Int) = now - min * 60_000L

    private val bkash = Account(1, "bkash", "personal", "01700000021", 0, "on", "630.42", null, null, null, "630.00", "370.00")
    private val nagad = Account(2, "nagad", "agent", "01700000034", 1, "watch", "12480.00", null, null, null, "480.00", "0.00")
    private val broken = bkash.copy(expected = "1130.42", actual = "830.42", diff = "-300.00")
    private val list = listOf(
        Tx(6, 1, "Received", true, "100.00", "0.00", "530.42", "630.42", ago(1), "01700000001", "TST7K2M9QA", "approved_bot", 1042),
        Tx(5, 1, "Sent", false, "170.00", "0.00", "700.42", "530.42", ago(17), "01700000009", "TST2B8XW4E", "saved", null),
        Tx(4, 1, "Bill paid", false, "200.00", "0.00", "900.42", "700.42", ago(34), null, "TST5C1RT7U", "saved", null),
        Tx(3, 1, "Received", true, "500.00", "0.00", "400.42", "900.42", ago(52), "01700000004", "TST9D3PL6K", "approved_admin", 1041),
        Tx(2, 2, "Cash Out from customer", true, "480.00", null, "12000.00", "12480.00", ago(70), "017****0054", "TST0MM97", "no_deposit", null),
        Tx(1, 1, "Commission", true, "30.00", null, "370.42", "400.42", ago(80), null, null, "saved", null)
    )
    private val state = UiState(
        online = true, lastOk = now, lastSms = ago(1), now = now, accounts = listOf(bkash, nagad), sims = listOf(Sim("1", 0, "Robi"), Sim("2", 1, "Banglalink")), version = "1.0.28",
        latest = list.take(2), history = Page(list, true), tx = list[0], accountId = 1, checks = Checks(unused = true, autostart = true)
    )

    private fun draw(name: String, s: UiState, draft: Draft = Draft()): View {
        val view = Screens(activity, s, draft, actions).view()
        val (w, h) = 784 to 1600
        view.measure(makeMeasureSpec(w, EXACTLY), makeMeasureSpec(h, EXACTLY))
        view.layout(0, 0, w, h)
        val bitmap = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
        view.draw(Canvas(bitmap))
        File("build/screens").apply { mkdirs() }.resolve("$name.png").outputStream().use { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) }
        for (t in all(view).filterIsInstance<TextView>()) assertTrue("ইংরেজি নয়: ${t.text}", t.text.none { it in '\u0980'..'\u09E5' || it in '\u0A00'..'\u0DFF' })
        return view
    }
    private fun all(v: View): List<View> = listOf(v) + if (v is ViewGroup) (0 until v.childCount).flatMap { all(v.getChildAt(it)) } else emptyList()
    private fun texts(v: View) = all(v).filterIsInstance<TextView>().map { it.text.toString() }
    private fun tap(v: View, label: String) {
        var t: View? = all(v).first { (it is TextView && it.text.toString() == label) || it.contentDescription == label }
        while (t != null && !t.hasOnClickListeners()) t = t.parent as? View
        t!!.performClick()
    }

    @Test fun connect() {
        val draft = Draft()
        val v = draw("1-connect", UiState(screen = Screen.CONNECT), draft)
        all(v).filterIsInstance<EditText>().single().setText("ABCDEFGHJKLM")
        assertEquals("ABCDEFGHJKLM", draft.code)
        tap(v, "Connect")
        assertEquals(listOf("connect"), called)
    }
    @Test fun setup() {
        val v = draw("2-permissions", state.copy(screen = Screen.SETUP, queued = 86, checks = Checks(battery = false, updates = false)))
        assertTrue("86 left" in texts(v))
        assertTrue("Continue" !in texts(v)) // ব্যাটারি-ছাড় বাকি থাকলে এগোনো বন্ধ
        tap(v, "Fix"); tap(v, "Allow")
        assertEquals(listOf("battery", "allowUpdates"), called)
        // জরুরি সব (SMS/ফোন/নোটিফিকেশন + ব্যাটারি) ঠিক হলেই Continue আসে
        val ok = draw("2-permissions-ok", state.copy(screen = Screen.SETUP, checks = Checks(updates = false)))
        tap(ok, "Continue")
        assertEquals(listOf("battery", "allowUpdates", "go(HOME)"), called)
        assertTrue("Continue" !in texts(draw("2-permissions-none", state.copy(screen = Screen.SETUP, checks = Checks(sms = false, phone = false)))))
    }
    @Test fun home() {
        val v = draw("3-home", state)
        assertTrue(texts(v).containsAll(listOf("৳ 630.42", "৳ 12,480.00", "+1,110.00", "−370.00", "Deposit approved")))
        tap(v, "History"); tap(v, "৳ 630.42")
        assertEquals(listOf("go(HISTORY)", "openAccount(1)"), called)
        draw("3-home-empty", state.copy(accounts = emptyList(), latest = emptyList(), online = false))
    }
    @Test fun history() {
        val v = draw("4-history", state.copy(screen = Screen.HISTORY))
        assertTrue("530.42 → 630.42" in texts(v))
        tap(v, "Out"); tap(v, "Bill paid"); tap(v, "Show older")
        assertEquals("filter(Filter(show=out, accountId=null, trx=))", called[0])
        assertTrue(called[1].startsWith("openTx(Tx(id=4"))
        assertEquals("older", called[2])
        draw("4-history-empty", state.copy(screen = Screen.HISTORY, history = Page(emptyList(), false)))
    }
    @Test fun transaction() {
        val v = draw("5-transaction", state.copy(screen = Screen.TX))
        assertTrue(texts(v).containsAll(listOf("+৳ 100.00", "TST7K2M9QA", "#1042", "Bot")))
        tap(v, "Back")
        assertEquals(listOf("back"), called)
    }
    @Test fun numbers() {
        val v = draw("6-numbers", state.copy(screen = Screen.NUMBERS))
        assertTrue(texts(v).containsAll(listOf("SIM 1", "SIM 2", "Auto on", "Watch only")))
        tap(v, "Add number")
        assertEquals(listOf("go(ADD)"), called)
    }
    @Test fun addNumber() {
        val draft = Draft()
        val v = draw("7-add-number", state.copy(screen = Screen.ADD), draft)
        assertEquals("1", draft.simId)
        tap(v, "Save")
        assertEquals(listOf("saveNumber"), called)
        draw("7-add-number-error", state.copy(screen = Screen.ADD, bad = true, message = activity.getString(R.string.e_site)), draft)
    }
    @Test fun account() {
        val v = draw("8-mismatch", state.copy(screen = Screen.ACCOUNT, accounts = listOf(broken, nagad)))
        assertTrue(texts(v).containsAll(listOf("1,130.42", "830.42", "−300.00")))
        tap(v, "Set balance")
        assertEquals(listOf("saveBalance(1)"), called)
        draw("8-balance", state.copy(screen = Screen.ACCOUNT))
    }
    @Test fun settings() {
        val v = draw("9-settings", state.copy(screen = Screen.SETTINGS, newVersion = 29))
        tap(v, "Test"); tap(v, "Update"); tap(v, "Open")
        assertEquals(listOf("test", "update", "phoneSettings"), called)
    }
}
