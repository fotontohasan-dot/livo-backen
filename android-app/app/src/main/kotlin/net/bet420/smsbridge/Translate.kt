package net.bet420.smsbridge

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import com.google.mlkit.common.model.DownloadConditions
import com.google.mlkit.nl.translate.TranslateLanguage
import com.google.mlkit.nl.translate.Translation
import com.google.mlkit.nl.translate.Translator
import com.google.mlkit.nl.translate.TranslatorOptions
import net.bet420.smsbridge.core.Gate

/**
 * লঞ্চারে এটাই খোলে — একটা সত্যিকারের অনুবাদ অ্যাপ (বাংলা↔English ও আরও ভাষা, ML Kit অন-ডিভাইস)।
 * অনুবাদের ঘরে পিন (সংখ্যা) টাইপ করে → চাপলে আসল অ্যাপ খোলে; সংখ্যা মাস্ক হয় না, স্বাভাবিক সংখ্যা-অনুবাদের মতো দেখায়।
 */
class TranslateActivity : Activity() {
    private data class Lang(val code: String, val name: String)
    private val langs = listOf(
        Lang(TranslateLanguage.BENGALI, "বাংলা"), Lang(TranslateLanguage.ENGLISH, "English"),
        Lang(TranslateLanguage.HINDI, "हिन्दी"), Lang(TranslateLanguage.ARABIC, "العربية"), Lang(TranslateLanguage.URDU, "اردو")
    )
    private var src = 0 // বাংলা
    private var tgt = 1 // English
    private lateinit var input: EditText
    private lateinit var out: TextView
    private lateinit var srcChip: TextView
    private lateinit var tgtChip: TextView
    private val handler = Handler(Looper.getMainLooper())
    private var pending: Runnable? = null
    private val cache = HashMap<String, Translator>()

    private fun dp(v: Int) = (v * resources.displayMetrics.density + 0.5f).toInt()
    private fun box(fill: Int, radius: Int, stroke: Int? = null) = GradientDrawable().apply {
        cornerRadius = dp(radius).toFloat(); setColor(fill); if (stroke != null) setStroke(dp(1), stroke)
    }

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        setContentView(build())
        onLangChanged()
    }

    private fun chip(fill: Int, pick: () -> Unit) = TextView(this).apply {
        textSize = 16f; setTextColor(C_INK); typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
        gravity = Gravity.CENTER; minHeight = dp(44); setPadding(dp(14), 0, dp(14), 0)
        background = box(fill, 10); isClickable = true; setOnClickListener { pick() }
        layoutParams = LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f)
    }

    private fun build(): View {
        srcChip = chip(C_CHIP) { choose(true) }
        tgtChip = chip(C_BG2) { choose(false) }
        val swap = TextView(this).apply {
            text = "⇄"; textSize = 20f; setTextColor(C_ACCENT); gravity = Gravity.CENTER
            val s = dp(44); layoutParams = LinearLayout.LayoutParams(s, s).apply { marginStart = dp(8); marginEnd = dp(8) }
            background = box(C_BG2, 22); isClickable = true; setOnClickListener { val t = src; src = tgt; tgt = t; onLangChanged() }
        }
        val langRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL
            background = box(C_BG2, 14); setPadding(dp(8), dp(8), dp(8), dp(8))
            addView(srcChip); addView(swap); addView(tgtChip)
            layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = dp(10) }
        }
        input = EditText(this).apply {
            setText(""); hint = "লিখুন…"; textSize = 20f; setTextColor(C_INK); setHintTextColor(C_DIM)
            background = null; gravity = Gravity.TOP; minLines = 3; setLineSpacing(0f, 1.3f)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
            importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO
            addTextChangedListener(object : TextWatcher {
                override fun beforeTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) = Unit
                override fun onTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) = Unit
                override fun afterTextChanged(s: Editable?) = schedule()
            })
        }
        val go = TextView(this).apply {
            text = "→"; textSize = 22f; setTextColor(0xFFFFFFFF.toInt()); gravity = Gravity.CENTER
            val s = dp(48); layoutParams = LinearLayout.LayoutParams(s, s)
            background = box(C_ACCENT, 24); isClickable = true; setOnClickListener { submit() }
        }
        val inCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; background = box(C_CARD, 16, C_EDGE); setPadding(dp(16), dp(14), dp(16), dp(14))
            addView(label("")); addView(input)
            addView(LinearLayout(this@TranslateActivity).apply {
                gravity = Gravity.END; layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = dp(10) }; addView(go)
            })
            layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = dp(14) }
        }
        out = TextView(this).apply { textSize = 20f; setTextColor(C_OUT); setLineSpacing(0f, 1.3f); minHeight = dp(66) }
        val outCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; background = box(C_OUTBG, 16, C_OUTEDGE); setPadding(dp(16), dp(14), dp(16), dp(14))
            addView(outLabel); addView(out)
            layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = dp(14) }
        }
        val title = TextView(this).apply { text = "Translate"; textSize = 22f; setTextColor(C_INK); typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL) }
        val col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; setPadding(dp(18), dp(14), dp(18), dp(24))
            addView(title); addView(langRow); addView(inCard); addView(outCard)
        }
        return ScrollView(this).apply { setBackgroundColor(C_BG); isFillViewport = true; fitsSystemWindows = true; addView(col) }
    }

    private val outLabel by lazy { label("") }
    private fun label(t: String) = TextView(this).apply { text = t; textSize = 13f; setTextColor(C_DIM); setPadding(0, 0, 0, dp(6)) }

    private fun choose(isSrc: Boolean) {
        AlertDialog.Builder(this).setItems(langs.map { it.name }.toTypedArray()) { _, i ->
            if (isSrc) src = i else tgt = i
            if (src == tgt) { if (isSrc) tgt = (i + 1) % langs.size else src = (i + 1) % langs.size }
            onLangChanged()
        }.show()
    }

    private fun onLangChanged() {
        srcChip.text = langs[src].name; tgtChip.text = langs[tgt].name
        (outLabel).text = langs[tgt].name
        submit()
    }

    private fun schedule() {
        pending?.let(handler::removeCallbacks)
        pending = Runnable { translate(input.text.toString()) }.also { handler.postDelayed(it, 400) }
    }

    /** → বা Enter: পিন হলে আসল অ্যাপ, নইলে অনুবাদ */
    private fun submit() {
        val text = input.text.toString()
        if (Gate.opens(text, Bridge.get(this).prefs.gatePinHash)) return unlock()
        pending?.let(handler::removeCallbacks)
        translate(text)
    }

    private fun translate(text: String) {
        val t = text.trim()
        if (t.isEmpty()) { out.text = ""; return }
        // শুধু সংখ্যা হলে লিপি বদলে দেখাই (অন-ডিভাইস, ইনস্ট্যান্ট) — পিন টাইপ করলেও স্বাভাবিক দেখায়
        if (Gate.digitsOnly(t) != null) { out.text = Gate.flipDigits(t, toBangla = langs[tgt].code == TranslateLanguage.BENGALI); return }
        val key = langs[src].code + ">" + langs[tgt].code
        val tr = cache.getOrPut(key) {
            Translation.getClient(TranslatorOptions.Builder().setSourceLanguage(langs[src].code).setTargetLanguage(langs[tgt].code).build())
        }
        tr.downloadModelIfNeeded(DownloadConditions.Builder().build())
            .addOnSuccessListener {
                if (isDestroyed) return@addOnSuccessListener
                tr.translate(Gate.flipDigits(t, toBangla = langs[tgt].code == TranslateLanguage.BENGALI))
                    .addOnSuccessListener { r -> if (!isDestroyed) out.text = r }
                    .addOnFailureListener { if (!isDestroyed) out.text = "" }
            }
            .addOnFailureListener { if (!isDestroyed) out.text = "" }
    }

    private fun unlock() {
        input.setText(""); out.text = ""
        Unlock.granted = true
        startActivity(Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP))
    }

    override fun onResume() { super.onResume(); BridgeService.start(this) }
    override fun onDestroy() { super.onDestroy(); cache.values.forEach { it.close() }; cache.clear() }

    private companion object {
        const val C_BG = 0xFF0F1420.toInt(); const val C_BG2 = 0xFF1D2740.toInt()
        const val C_CARD = 0xFF161D2C.toInt(); const val C_CHIP = 0xFF22304A.toInt()
        const val C_EDGE = 0xFF28344D.toInt(); const val C_INK = 0xFFEEF2FB.toInt(); const val C_DIM = 0xFF8893A6.toInt()
        const val C_ACCENT = 0xFF4F8CFF.toInt(); const val C_OUT = 0xFFBFE0FF.toInt()
        const val C_OUTBG = 0xFF13243A.toInt(); const val C_OUTEDGE = 0xFF294A6B.toInt()
    }
}

/** আসল অ্যাপ শুধু পিন দিয়ে খোলে; ব্যাকগ্রাউন্ডে গেলে আবার পিন লাগবে। */
object Unlock { @Volatile var granted = false }
