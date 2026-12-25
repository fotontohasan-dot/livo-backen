package net.bet420.smsbridge

import android.content.Context
import android.text.SpannableString
import android.text.Spanned
import android.text.format.DateFormat
import android.text.format.DateUtils
import android.text.style.ForegroundColorSpan
import android.text.style.RelativeSizeSpan
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.widget.LinearLayout
import android.widget.ScrollView
import java.math.BigDecimal
import java.util.Locale

/** পাতা থেকে যা যা করা যায় (MainActivity করে) */
interface Actions {
    fun go(screen: Screen)
    fun back()
    fun connect()
    fun allow()
    fun battery()
    fun allowUpdates()
    fun unused()
    fun phoneSettings()
    fun openTx(tx: Tx)
    fun openAccount(id: Int)
    fun filter(filter: Filter)
    fun older()
    fun saveNumber()
    fun saveBalance(accountId: Int)
    fun test()
    fun update()
}

/** সব পাতার চেহারা। শুধু UiState পড়ে, নিজে কিছু আনে বা বদলায় না। */
class Screens(private val context: Context, private val s: UiState, private val draft: Draft, private val on: Actions) {
    private val ui = Ui(context)
    val scroll = ScrollView(context).apply { isFillViewport = true }

    private fun str(id: Int, vararg args: Any): String = context.getString(id, *args)

    fun view(): View {
        val (title, body) = when (s.screen) {
            Screen.CONNECT -> str(R.string.app_name) to connect()
            Screen.SETUP -> str(R.string.setup) to setup()
            Screen.HOME -> str(R.string.app_name) to home()
            Screen.HISTORY -> str(R.string.nav_history) to history()
            Screen.TX -> str(R.string.transaction) to transaction()
            Screen.NUMBERS -> str(R.string.nav_numbers) to numbers()
            Screen.ADD -> str(R.string.add_number) to addNumber()
            Screen.ACCOUNT -> (account()?.let { "${provider(it.provider)} ${it.number}" } ?: str(R.string.nav_numbers)) to accountPage()
            Screen.SETTINGS -> str(R.string.nav_settings) to settings()
        }
        body.isFocusableInTouchMode = true // খোলার সাথে সাথে কীবোর্ড আসে না
        body.setPadding(ui.dp(20), ui.dp(4), ui.dp(20), ui.dp(24))
        s.message?.let { body.addView(ui.wide(ui.text(it, 15f, if (s.bad) R.color.red else R.color.green, true), 4).apply { setPadding(0, 0, 0, ui.dp(12)) }, 0) }
        scroll.addView(body)
        return ui.column().apply {
            setBackgroundColor(ui.color(R.color.bg))
            fitsSystemWindows = true
            addView(header(title, s.screen in setOf(Screen.TX, Screen.ADD, Screen.ACCOUNT)))
            addView(scroll, LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f))
            if (s.screen in TABS.map { it.first }) addView(tabs())
        }
    }

    private fun header(title: String, back: Boolean) = ui.wide(ui.line()).apply {
        setPadding(ui.dp(if (back) 8 else 20), ui.dp(10), ui.dp(20), ui.dp(6))
        minimumHeight = ui.dp(56)
        if (back) addView(ui.icon(R.drawable.ic_back, R.color.ink, 48).apply {
            setPadding(ui.dp(13), ui.dp(13), ui.dp(13), ui.dp(13))
            contentDescription = str(R.string.back)
            setOnClickListener { on.back() }
        })
        addView(ui.text(title, 21f, bold = true))
    }

    private fun tabs() = ui.wide(ui.line()).apply {
        setBackgroundColor(ui.color(R.color.bar))
        for ((screen, icon, name) in TABS) {
            val color = if (screen == s.screen) R.color.green else R.color.dim
            addView(ui.grow(ui.column(ui.icon(icon, color), ui.text(str(name), 12.5f, color, true).apply { gravity = Gravity.CENTER })).apply {
                gravity = Gravity.CENTER
                setPadding(0, ui.dp(10), 0, ui.dp(12))
                isSelected = screen == s.screen
                contentDescription = str(name)
                setOnClickListener { on.go(screen) }
            })
        }
    }

    // ---- শুরু ----
    private fun connect() = ui.column(
        ui.wide(ui.text(str(R.string.connect_title), 26f, bold = true), 12),
        ui.wide(ui.text(str(R.string.connect_help), 15f, R.color.dim), 8),
        ui.label(str(R.string.code)),
        ui.input(draft.code, str(R.string.code_hint), Ui.TEXT_CODE, { on.connect() }) { draft.code = it },
        ui.button(str(R.string.connect), enabled = !s.busy) { on.connect() }
    )

    private fun setup(): LinearLayout = ui.column(
        ui.wide(ui.text(str(R.string.setup_title), 26f, bold = true), 12),
        ui.wide(ui.text(str(R.string.setup_help), 15f, R.color.dim), 8).apply { setPadding(0, 0, 0, ui.dp(16)) },
        ui.list(checks())
    ).apply {
        if (s.queued > 0) addView(ui.wide(ui.pair(str(R.string.sending_past), str(R.string.left, s.queued)), 18))
        if (s.checks.allowed && s.checks.battery) addView(ui.button(str(R.string.continue_btn)) { on.go(Screen.HOME) })
    }

    private fun check(title: Int, why: Int, ok: Boolean, button: Int, act: () -> Unit) =
        ui.row(ui.titled(str(title), str(why)), if (ok) ui.icon(R.drawable.ic_check, R.color.green) else ui.small(str(button), onClick = act))

    private fun checks(): List<View> = listOfNotNull(
        check(R.string.perm_sms, R.string.perm_sms_why, s.checks.sms, R.string.allow) { on.allow() },
        check(R.string.perm_phone, R.string.perm_phone_why, s.checks.phone, R.string.allow) { on.allow() },
        check(R.string.perm_note, R.string.perm_note_why, s.checks.notes, R.string.allow) { on.allow() },
        check(R.string.battery, R.string.battery_why, s.checks.battery, R.string.fix) { on.battery() },
        check(R.string.updates, R.string.updates_why, s.checks.updates, R.string.allow) { on.allowUpdates() },
        s.checks.unused?.let { check(R.string.unused, R.string.unused_why, it, R.string.fix) { on.unused() } },
        // এই সেটিংটা কোড থেকে পড়া যায় না, তাই সবসময় বোতাম
        if (s.checks.autostart) check(R.string.autostart, R.string.autostart_why, false, R.string.open) { on.phoneSettings() } else null
    )

    // ---- হোম ----
    private fun home() = ui.column(live()).apply {
        if (s.accounts.isEmpty()) {
            addView(ui.card(ui.text(str(R.string.no_numbers), 17f, bold = true), ui.text(str(R.string.no_numbers_help), 15f, R.color.dim)))
            addView(ui.button(str(R.string.add_number), R.drawable.ic_add) { on.go(Screen.ADD) })
            return@apply
        }
        s.accounts.forEachIndexed { i, a -> addView(balanceCard(a, if (i == 0) 0 else 10)) }
        fun total(pick: (Account) -> String) = s.accounts.fold(BigDecimal.ZERO) { sum, a -> sum + BigDecimal(pick(a)) }.toPlainString()
        fun box(label: Int, value: String, color: Int) = ui.grow(ui.card(ui.text(str(label), 13f, R.color.dim), ui.text(value, 17f, color, true)))
        addView(ui.wide(ui.line(
            box(R.string.in_today, "+" + money(total { it.inToday }), R.color.green),
            ui.gap(box(R.string.out_today, "−" + money(total { it.outToday }), R.color.ink), left = 10)
        ), 10))
        if (s.latest.isNotEmpty()) { addView(ui.heading(str(R.string.latest))); addView(ui.list(s.latest.map(::txRow))) }
    }

    private fun live(): View {
        val color = if (s.online) R.color.green else R.color.red
        val name = str(if (s.revoked) R.string.removed else if (s.online) R.string.connected else R.string.offline)
        return ui.line(ui.square(color), ui.gap(ui.grow(ui.text(name, 15f, color, true)), left = 9), ui.text(str(R.string.last_check, clock(s.lastOk)), 13f, R.color.dim)).apply { setPadding(0, ui.dp(4), 0, ui.dp(12)) }
    }

    private fun balanceCard(a: Account, top: Int) = ui.card(
        ui.line(ui.square(tint(a.provider)), ui.gap(ui.grow(ui.text(name(a), 15f, bold = true)), left = 9), ui.text(a.number, 13f, R.color.dim)),
        ui.wide(ui.text(if (a.balance == null) "—" else big(a.balance), 32f, bold = true), 3),
        when {
            a.balance == null -> ui.status(str(R.string.balance_unset), R.color.amber)
            a.mismatch -> ui.status(str(R.string.balance_bad), R.color.red, R.drawable.ic_warn)
            else -> ui.status(str(R.string.balance_ok), R.color.green, R.drawable.ic_check)
        },
        edge = if (a.mismatch) R.color.red_edge else null, top = top
    ).apply { setOnClickListener { on.openAccount(a.id) } }

    // ---- হিস্ট্রি ----
    private fun history() = ui.column().apply {
        val f = s.filter
        addView(ui.line(*listOf("all" to R.string.all, "in" to R.string.in_, "out" to R.string.out, "pending" to R.string.pending)
            .map { (key, name) -> ui.chip(str(name), f.show == key) { on.filter(f.copy(show = key)) } }.toTypedArray()))
        if (s.accounts.size > 1) {
            val names = listOf(str(R.string.all_numbers)) + s.accounts.map { "${name(it)} ${it.number}" }
            addView(ui.gap(ui.choose(names[1 + s.accounts.indexOfFirst { it.id == f.accountId }], str(R.string.all_numbers), names, 48) { i ->
                on.filter(f.copy(accountId = if (i == 0) null else s.accounts[i - 1].id))
            }, top = 12))
        }
        var trx = f.trx
        val search = { on.filter(f.copy(trx = trx.trim())) }
        addView(ui.wide(ui.line(
            ui.input(f.trx, str(R.string.trx_hint), Ui.TEXT_CODE, search) { trx = it }.apply { layoutParams = LinearLayout.LayoutParams(0, ui.dp(48), 1f) },
            ui.icon(R.drawable.ic_search, R.color.ink, 48).apply { setPadding(ui.dp(13), ui.dp(13), ui.dp(13), ui.dp(13)); contentDescription = str(R.string.search); setOnClickListener { search() } }
        ), 10))
        if (s.history.items.isEmpty()) {
            if (!s.busy) addView(ui.wide(ui.column(ui.text(str(R.string.history_empty), 17f, bold = true), ui.text(str(R.string.history_empty_help), 15f, R.color.dim)), 28))
            return@apply
        }
        for ((day, items) in s.history.items.groupBy { day(it.at) }) { addView(ui.heading(day)); addView(ui.list(items.map(::txRow))) }
        if (s.history.more) addView(ui.wide(ui.small(str(R.string.load_more), false) { on.older() }, 14, 48))
    }

    private fun txRow(t: Tx): View {
        val a = s.accounts.firstOrNull { it.id == t.accountId }
        val other = t.other?.let { " · " + str(if (t.incoming) R.string.from else R.string.to, it) }.orEmpty()
        val (state, color) = state(t)
        return ui.row(
            ui.gap(ui.square(tint(a?.provider)), top = 6, right = 10),
            ui.column(
                ui.line(ui.grow(ui.text(t.title, 15f, bold = true)), ui.text(signed(t), 15f, if (t.incoming) R.color.green else R.color.ink, true)),
                ui.text(clock(t.at) + other, 13f, R.color.dim),
                ui.line(ui.grow(ui.text(state, 13f, color, true)), ui.text(if (t.before != null && t.after != null) "${money(t.before)} → ${money(t.after)}" else "", 13f, R.color.dim))
            ).also { ui.grow(it) }
        ) { on.openTx(t) }.apply { gravity = Gravity.TOP }
    }

    private fun transaction() = ui.column().apply {
        val t = s.tx ?: return@apply
        val (state, color) = state(t)
        addView(ui.wide(ui.column(ui.text(t.title, 15f, R.color.dim), ui.text(signed(t, "৳ "), 34f, if (t.incoming) R.color.green else R.color.ink, true), ui.text(state, 14f, color, true))).apply {
            setPadding(0, ui.dp(8), 0, ui.dp(20))
        })
        val a = s.accounts.firstOrNull { it.id == t.accountId }
        addView(facts(
            t.trx?.let { ui.pair(str(R.string.trx), it) },
            t.other?.let { ui.pair(str(if (t.incoming) R.string.sender else R.string.receiver), it) },
            a?.let { ui.pair(str(R.string.number_here), "${provider(it.provider)} ${it.number}") },
            ui.pair(str(R.string.sms_time), "${day(t.at)}, ${clock(t.at)}")
        ))
        addView(ui.heading(str(R.string.balance)))
        addView(facts(
            t.before?.let { ui.pair(str(R.string.before), money(it)) },
            ui.pair(str(R.string.amount), signed(t), if (t.incoming) R.color.green else R.color.ink),
            t.fee?.takeIf { BigDecimal(it).signum() != 0 }?.let { ui.pair(str(R.string.fee), money(it)) },
            t.after?.let { ui.pair(str(R.string.after), money(it)) }
        ))
        if (t.deposit != null) {
            addView(ui.heading(str(R.string.website_deposit)))
            addView(facts(
                ui.pair(str(R.string.request), "#${t.deposit}"),
                when (t.state) { "approved_bot" -> R.string.bot; "approved_admin" -> R.string.admin; else -> null }?.let { ui.pair(str(R.string.approved_by), str(it)) }
            ))
        }
    }
    private fun facts(vararg rows: LinearLayout?) = ui.list(rows.filterNotNull().onEach { it.setPadding(ui.dp(16), ui.dp(11), ui.dp(16), ui.dp(11)) })

    // ---- নাম্বার ----
    private fun numbers() = ui.column().apply {
        for ((slot, all) in s.accounts.groupBy { it.slot }) {
            addView(ui.heading(if (slot == null) str(R.string.sim_unknown) else str(R.string.sim_n, slot + 1)))
            addView(ui.list(all.map { a ->
                val (mode, color) = mode(a)
                ui.row(ui.square(tint(a.provider)), ui.gap(ui.titled(a.number, name(a)), left = 12), if (a.mismatch) ui.status(str(R.string.balance_bad), R.color.red) else ui.status(mode, color), ui.gap(ui.icon(R.drawable.ic_next, size = 20), left = 8)) { on.openAccount(a.id) }
            }))
        }
        if (s.accounts.isEmpty()) addView(ui.wide(ui.column(ui.text(str(R.string.no_numbers), 17f, bold = true), ui.text(str(R.string.no_numbers_help), 15f, R.color.dim)), 12))
        else addView(ui.wide(ui.text(str(R.string.mode_help), 14f, R.color.dim), 14))
        addView(ui.button(str(R.string.add_number), R.drawable.ic_add) { on.go(Screen.ADD) })
    }

    private fun addNumber() = ui.column().apply {
        if (s.sims.isEmpty()) addView(ui.wide(ui.text(str(R.string.sim_none), 15f, R.color.amber)))
        val simNames = s.sims.map { "${str(R.string.sim_n, it.slot + 1)} · ${it.label}".trimEnd(' ', '·') }
        val sim = s.sims.indexOfFirst { it.id == draft.simId }.coerceAtLeast(0)
        if (s.sims.isNotEmpty()) {
            draft.simId = s.sims[sim].id
            addView(ui.label(str(R.string.sim_pick)))
            addView(ui.choose(simNames[sim], str(R.string.sim_pick), simNames) { draft.simId = s.sims[it].id; on.go(Screen.ADD) })
        }
        addView(ui.label(str(R.string.kind_pick)))
        val kinds = KINDS.map { "${provider(it.first)} ${type(it.second)}" }
        addView(ui.choose(kinds[draft.kind], str(R.string.kind_pick), kinds) { draft.kind = it; on.go(Screen.ADD) })
        addView(ui.label(str(R.string.number)))
        addView(ui.input(draft.number, str(R.string.number_hint), Ui.PHONE) { draft.number = it })
        addView(ui.label(str(R.string.balance_now)))
        addView(ui.input(draft.balance, str(R.string.balance_now_hint), Ui.MONEY) { draft.balance = it })
        addView(ui.wide(ui.text(str(R.string.balance_optional), 14f, R.color.dim), 8))
        addView(ui.button(str(R.string.save), enabled = !s.busy && s.sims.isNotEmpty()) { on.saveNumber() })
    }

    private fun account() = s.accounts.firstOrNull { it.id == s.accountId }
    private fun accountPage() = ui.column().apply {
        val a = account() ?: return@apply
        if (a.mismatch) {
            addView(ui.card(
                ui.status(str(R.string.balance_bad), R.color.red, R.drawable.ic_warn).apply { setPadding(0, 0, 0, ui.dp(8)) },
                ui.pair(str(R.string.expected), money(a.expected ?: "0")), ui.pair(str(R.string.actual), money(a.actual ?: "0")),
                ui.pair(str(R.string.diff), money(a.diff ?: "0", true), R.color.red), edge = R.color.red_edge
            ))
            addView(ui.wide(ui.text(str(R.string.mismatch_help), 15f, R.color.dim), 14))
        } else addView(balanceCard(a, 0).apply { isClickable = false })
        val (mode, color) = mode(a)
        addView(ui.wide(ui.pair(name(a), mode, color), 14))
        addView(ui.label(str(R.string.real_balance)))
        addView(ui.input(draft.realBalance, str(R.string.balance_now_hint), Ui.MONEY, { on.saveBalance(a.id) }) { draft.realBalance = it })
        addView(ui.button(str(R.string.set_balance), enabled = !s.busy) { on.saveBalance(a.id) })
    }

    // ---- সেটিং ----
    private fun settings() = ui.column(
        ui.heading(str(R.string.phone)),
        ui.list(listOf(
            ui.row(ui.titled(str(R.string.connection), "${str(if (s.revoked) R.string.removed else if (s.online) R.string.connected else R.string.offline)} · ${clock(s.lastOk)}"), ui.small(str(R.string.test), false) { on.test() }),
            ui.row(ui.titled(str(R.string.queue), str(R.string.queue_why)), ui.text(s.queued.toString(), 15f, bold = true)),
            ui.row(ui.titled(str(R.string.last_sms), null), ui.text(if (s.lastSms == 0L) str(R.string.never) else "${day(s.lastSms)}, ${clock(s.lastSms)}", 14f, R.color.dim))
        )),
        ui.heading(str(R.string.checks)),
        ui.list(checks()),
        ui.heading(str(R.string.app)),
        ui.list(listOf(ui.row(
            ui.titled(str(R.string.updates), when {
                s.newVersion == null -> str(R.string.version, s.version)
                s.updateError != 0 -> str(R.string.update_failed, s.newVersion, s.updateError)
                else -> str(R.string.update_ready, s.newVersion)
            }),
            if (s.newVersion == null) ui.icon(R.drawable.ic_check, R.color.green) else ui.small(str(R.string.update_btn)) { on.update() }
        )))
    ).apply { if (s.revoked) addView(ui.button(str(R.string.connect_title)) { on.go(Screen.CONNECT) }) }

    // ---- লেখা ----
    private fun provider(p: String?) = when (p) { "bkash" -> "bKash"; "nagad" -> "Nagad"; "rocket" -> "Rocket"; "upay" -> "Upay"; else -> "" }
    private fun type(t: String) = t.replaceFirstChar { it.uppercase() }
    private fun name(a: Account) = "${provider(a.provider)} ${type(a.type)}"
    private fun tint(p: String?) = when (p) { "bkash" -> R.color.bkash; "nagad" -> R.color.nagad; "rocket" -> R.color.rocket; "upay" -> R.color.upay; else -> R.color.dim }
    private fun mode(a: Account) = when (a.mode) { "on" -> str(R.string.mode_on) to R.color.green; "watch" -> str(R.string.mode_watch) to R.color.amber; else -> str(R.string.mode_off) to R.color.dim }
    private fun state(t: Tx): Pair<String, Int> = when (t.state) {
        "approved_bot", "approved_admin" -> str(R.string.st_approved) to R.color.green
        "reversed" -> str(R.string.st_reversed) to R.color.red
        "waiting" -> str(R.string.st_waiting) to R.color.amber
        "no_deposit" -> str(R.string.st_no_deposit) to R.color.amber
        "mismatch" -> str(R.string.st_mismatch) to R.color.red
        "review" -> str(R.string.st_review) to R.color.red
        else -> str(R.string.st_saved) to R.color.dim
    }
    private fun signed(t: Tx, mark: String = "") = (if (t.incoming) "+" else "−") + mark + money(t.amount)
    private fun money(v: String, sign: Boolean = false): String {
        val n = BigDecimal(v)
        val lead = if (n.signum() < 0) "−" else if (sign && n.signum() > 0) "+" else ""
        return lead + String.format(Locale.US, "%,.2f", n.abs())
    }
    private fun big(v: String): CharSequence {
        val text = "৳ " + money(v)
        val dot = text.lastIndexOf('.')
        return SpannableString(text).apply {
            setSpan(RelativeSizeSpan(0.7f), dot, text.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            setSpan(ForegroundColorSpan(ui.color(R.color.dim)), dot, text.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        }
    }
    private fun clock(at: Long): String = if (at == 0L) str(R.string.never) else DateFormat.format("hh:mm a", at).toString().uppercase(Locale.US)
    private fun day(at: Long): String = when {
        DateUtils.isToday(at) || sameDay(at, s.now) -> str(R.string.today)
        sameDay(at + DateUtils.DAY_IN_MILLIS, s.now) -> str(R.string.yesterday)
        else -> DateFormat.format("d MMM", at).toString()
    }
    private fun sameDay(a: Long, b: Long) = DateFormat.format("yyyyMMdd", a).toString() == DateFormat.format("yyyyMMdd", b).toString()

    companion object {
        private val TABS = listOf(
            Triple(Screen.HOME, R.drawable.ic_home, R.string.nav_home), Triple(Screen.HISTORY, R.drawable.ic_history, R.string.nav_history),
            Triple(Screen.NUMBERS, R.drawable.ic_sim, R.string.nav_numbers), Triple(Screen.SETTINGS, R.drawable.ic_settings, R.string.nav_settings)
        )
        /** Add number-এর তালিকা, এই ক্রমে */
        val KINDS: List<Pair<String, String>> = listOf("bkash", "nagad", "rocket", "upay").flatMap { p -> listOf("personal", "agent", "merchant").map { p to it } }
    }
}
