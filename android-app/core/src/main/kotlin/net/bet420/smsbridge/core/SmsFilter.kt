package net.bet420.smsbridge.core

/**
 * কোন SMS ফোন থেকে বেরোতে পারবে। তিনটাই সত্য হতে হবে: sender অফিসিয়াল তালিকায় হুবহু, লেখাটা লেনদেনের
 * (টাকার পরিমাণ, আর TrxID বা ব্যালেন্স আছে), আর OTP/PIN নয়। সার্ভারের services/smsDeposit/parser.js-এর looksSecret-এর একই নিয়ম।
 */
object SmsFilter {
    private val SECRET_VALUE = Regex(
        """\b(otp|pin|password|(?:verification|security|activation|login) code|code)\b\s*(?:is|:|-|=)?\s*\d{4,8}\b|\b\d{4,8}\b\s+is\s+(?:your|the)\b|\b(?:otp|pin|password|code)\b.{0,80}?\bis\s*:?\s*\d{4,8}\b""",
        RegexOption.IGNORE_CASE
    )
    private val SECRET_WORD = Regex("""\b(otp|one[- ]time|verification code|security code|activation code)\b|ওটিপি|যাচাই কোড""", RegexOption.IGNORE_CASE)
    // গ্রাহকের লেখা Ref অংশ দেখা হয় না, যদি তার আগে টাকা আর পরে লেনদেনের বাকি ঘরগুলো (Balance, TrxID, সময়) ঠিকঠাক থাকে
    private val REF_START = Regex("""\bTk\.? ?\d[^\n]*?[ .]Ref(?: |: ?|-)""")
    private val REF_TAIL = Regex("""^.{1,120}(?=(?:[.,]? (?:Fee:? ?Tk\.? ?[\d,.]+|(?:Your A/C )?Balance:? ?(?:Tk\.? ?)?[\d,.]+|T(?:rx|xn)I[Dd]:? ?[A-Z0-9]{8,14})){2,4}(?: at| Date:)? ?\d{1,2}[/-])""")
    private val TRX = Regex("""\b(TrxID|TxnID|Transaction ID)\b:?\s*[A-Z0-9]{8,14}\b""", RegexOption.IGNORE_CASE)
    private val BALANCE = Regex("""\bBalance:?\s*(?:Tk\.?\s?)?\d""", RegexOption.IGNORE_CASE) // কমিশনের মতো SMS-এ TrxID না-ও থাকতে পারে
    private val MONEY = Regex("""\bTk\.?\s?\d""", RegexOption.IGNORE_CASE)
    private val PHONE_LIKE = Regex("""^\+?\d{9,}$""")

    fun normalize(text: String): String = buildString {
        for (c in text) append(if (c in '০'..'৯') '0' + (c - '০') else c)
    }.replace(Regex("[\\u200b-\\u200f\\u2060\\ufeff]"), "").replace(Regex("[\\s\\u00a0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000]+"), " ").trim()

    /** সাধারণ ফোন নাম্বার কখনো অফিসিয়াল sender নয়, তালিকায় থাকলেও */
    fun isOfficial(sender: String?, senders: Set<String>): Boolean =
        sender != null && sender in senders && !PHONE_LIKE.matches(sender)

    fun mayLeavePhone(sender: String?, body: String?, senders: Set<String>): Boolean {
        if (body == null || body.length > 2000 || !isOfficial(sender, senders)) return false
        val text = normalize(body)
        return (TRX.containsMatchIn(text) || BALANCE.containsMatchIn(text)) && MONEY.containsMatchIn(text) && !looksSecret(text)
    }

    private fun dropRef(s: String): String {
        val m = (if (s.length <= 700) REF_START.find(s) else null) ?: return s
        val from = m.range.last + 1
        return s.substring(0, from) + s.substring(from).replaceFirst(REF_TAIL, "")
    }

    fun looksSecret(text: String): Boolean {
        val s = dropRef(normalize(text))
        return SECRET_VALUE.containsMatchIn(s) || SECRET_WORD.containsMatchIn(s)
    }
}
