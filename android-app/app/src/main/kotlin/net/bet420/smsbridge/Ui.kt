package net.bet420.smsbridge

import android.app.AlertDialog
import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.RippleDrawable
import android.text.Editable
import android.text.InputType
import android.text.TextUtils
import android.text.TextWatcher
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView

/** পাতার ছোট ছোট অংশ: লেখা, কার্ড, বোতাম, ঘর। রং theme.xml-এ। */
class Ui(val context: Context) {
    private val medium: Typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)

    fun dp(v: Int): Int = (v * context.resources.displayMetrics.density + 0.5f).toInt()
    fun color(id: Int): Int = context.getColor(id)
    fun shape(fill: Int?, radius: Int, edge: Int? = null) = GradientDrawable().apply {
        cornerRadius = dp(radius).toFloat()
        if (fill != null) setColor(color(fill))
        if (edge != null) setStroke(dp(1), color(edge))
    }
    private fun touch(view: View, base: GradientDrawable?, onClick: () -> Unit) {
        val mask = base ?: shape(R.color.ink, 0)
        view.background = RippleDrawable(ColorStateList.valueOf(0x22FFFFFF), base, mask)
        view.isClickable = true
        view.isFocusable = true
        view.setOnClickListener { onClick() }
    }

    fun text(value: CharSequence, size: Float = 15f, color: Int = R.color.ink, bold: Boolean = false) = TextView(context).apply {
        text = value
        textSize = size
        setTextColor(color(color))
        if (bold) typeface = medium
        setLineSpacing(0f, 1.12f)
    }
    fun icon(id: Int, color: Int = R.color.dim, size: Int = 22) = ImageView(context).apply {
        setImageResource(id)
        imageTintList = ColorStateList.valueOf(color(color))
        layoutParams = LinearLayout.LayoutParams(dp(size), dp(size))
    }

    fun column(vararg views: View): LinearLayout = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL; views.forEach { addView(it) } }
    fun line(vararg views: View): LinearLayout = LinearLayout(context).apply { gravity = Gravity.CENTER_VERTICAL; views.forEach { addView(it) } }
    /** বাকি জায়গাটা নেয় */
    fun <T : View> grow(view: T): T = view.apply { layoutParams = LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f) }
    fun <T : View> gap(view: T, left: Int = 0, top: Int = 0, right: Int = 0, bottom: Int = 0): T = view.apply {
        val p = layoutParams as? LinearLayout.LayoutParams ?: LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT)
        p.setMargins(dp(left), dp(top), dp(right), dp(bottom))
        layoutParams = p
    }
    fun <T : View> wide(view: T, top: Int = 0, height: Int? = null): T = view.apply {
        layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, height?.let(::dp) ?: WRAP_CONTENT).also { it.topMargin = dp(top) }
    }

    fun heading(value: String) = wide(text(value, 14f, R.color.dim, true), 20).apply { setPadding(0, 0, 0, dp(8)) }
    fun card(vararg views: View, edge: Int? = null, top: Int = 0): LinearLayout = wide(column(*views), top).apply {
        background = shape(R.color.card, 14, edge)
        setPadding(dp(16), dp(14), dp(16), dp(14))
    }
    /** একটার নিচে আরেকটা সারি, মাঝে দাগ */
    fun list(rows: List<View>): LinearLayout = wide(column()).apply {
        background = shape(R.color.card, 14)
        clipToOutline = true
        rows.forEachIndexed { i, row ->
            if (i > 0) addView(wide(View(context), height = 1).apply { setBackgroundColor(color(R.color.line)) })
            addView(wide(row))
        }
    }
    fun row(vararg views: View, onClick: (() -> Unit)? = null): LinearLayout = line(*views).apply {
        setPadding(dp(16), dp(12), dp(16), dp(12))
        minimumHeight = dp(56)
        if (onClick != null) touch(this, null, onClick)
    }
    fun titled(title: String, note: String?): LinearLayout = grow(column(text(title, 15f, bold = true))).apply { if (note != null) addView(text(note, 13f, R.color.dim)) }
    fun pair(label: String, value: String, valueColor: Int = R.color.ink): LinearLayout =
        line(grow(text(label, 15f, R.color.dim)), text(value, 15f, valueColor, true).apply { gravity = Gravity.END; setTextIsSelectable(true) }).apply { setPadding(0, dp(3), 0, dp(3)) }
    fun status(value: String, color: Int, icon: Int? = null): LinearLayout =
        line().apply { if (icon != null) addView(gap(icon(icon, color, 16), right = 5)); addView(text(value, 13f, color, true)) }
    fun square(color: Int) = View(context).apply { background = shape(color, 3); layoutParams = LinearLayout.LayoutParams(dp(10), dp(10)) }

    fun button(label: String, icon: Int? = null, enabled: Boolean = true, onClick: () -> Unit): LinearLayout = wide(line(), 22, 52).apply {
        gravity = Gravity.CENTER
        if (icon != null) addView(gap(icon(icon, R.color.on_green), right = 8))
        addView(text(label, 16f, R.color.on_green, true))
        touch(this, shape(R.color.green, 12), onClick)
        isEnabled = enabled
        alpha = if (enabled) 1f else 0.5f
        contentDescription = label
    }
    fun small(label: String, strong: Boolean = true, onClick: () -> Unit): TextView = text(label, 14f, if (strong) R.color.on_green else R.color.ink, true).apply {
        gravity = Gravity.CENTER
        minWidth = dp(64)
        minHeight = dp(40)
        setPadding(dp(14), 0, dp(14), 0)
        touch(this, shape(if (strong) R.color.green else R.color.soft, 9), onClick)
    }
    fun chip(label: String, on: Boolean, onClick: () -> Unit): TextView = gap(text(label, 14f, if (on) R.color.on_green else R.color.dim, true), right = 8).apply {
        gravity = Gravity.CENTER
        minHeight = dp(40)
        setPadding(dp(16), 0, dp(16), 0)
        touch(this, shape(if (on) R.color.green else R.color.card, 9), onClick)
        isSelected = on
    }

    fun label(value: String) = wide(text(value, 14f, R.color.dim), 16).apply { setPadding(0, 0, 0, dp(7)) }
    fun input(value: String, hint: String, type: Int, onDone: (() -> Unit)? = null, onChange: (String) -> Unit) = wide(EditText(context), height = 52).apply {
        inputType = type
        setText(value)
        setSelection(length())
        this.hint = hint
        textSize = 16f
        isSingleLine = true
        setTextColor(color(R.color.ink))
        setHintTextColor(color(R.color.dim))
        background = shape(null, 12, R.color.edge)
        setPadding(dp(14), 0, dp(14), 0)
        importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO
        imeOptions = EditorInfo.IME_ACTION_DONE
        if (onDone != null) setOnEditorActionListener { _, _, _ -> onDone(); true }
        addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(s: Editable?) = onChange(s?.toString().orEmpty())
        })
    }
    /** চাপলে তালিকা খোলে */
    fun choose(value: String, title: String, options: List<String>, height: Int = 52, onPick: (Int) -> Unit): LinearLayout =
        wide(line(grow(text(value, 16f).apply { maxLines = 1; ellipsize = TextUtils.TruncateAt.END }), icon(R.drawable.ic_down)), height = height).apply {
            setPadding(dp(14), 0, dp(12), 0)
            touch(this, shape(null, 12, R.color.edge)) {
                AlertDialog.Builder(context).setTitle(title).setItems(options.toTypedArray()) { _, i -> onPick(i) }.show()
            }
            contentDescription = "$title: $value"
        }

    companion object {
        const val TEXT_CODE = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        const val MONEY = InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL
        const val PHONE = InputType.TYPE_CLASS_PHONE
    }
}
