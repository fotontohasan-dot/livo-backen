package net.bet420.smsbridge.core

import java.security.MessageDigest

/**
 * ছদ্মবেশী অনুবাদ অ্যাপের পিন গেট। অনুবাদের ঘরে পিন (সংখ্যা) টাইপ করে Enter দিলে আসল অ্যাপ খোলে।
 * সংখ্যা মাস্ক করা হয় না — স্বাভাবিক সংখ্যা-অনুবাদের মতোই দেখায়, তাই কেউ বোঝে না। পিন শুধু হ্যাশ হিসেবে থাকে;
 * সার্ভার (অ্যাডমিন প্যানেল) নতুন হ্যাশ পাঠালে সেটাই চলে, নইলে ডিফল্ট। অ্যাপে পিন বদল/রিসেটের পথ নেই।
 */
object Gate {
    private const val SALT = "bet420.gate.v1\n" // রিপো পাবলিক থাকতে শক্ত গোপন নয়; মালিক অ্যাডমিন থেকে বদলাতে পারেন

    private const val BN = "০১২৩৪৫৬৭৮৯"
    private const val EN = "0123456789"

    /** বাংলা বা ইংরেজি অঙ্ককে ইংরেজিতে; সব চরিত্র অঙ্ক (ফাঁকা বাদে) না হলে null */
    fun digitsOnly(text: String): String? {
        val sb = StringBuilder()
        for (c in text) {
            if (c == ' ' || c == '\u00A0') continue
            val i = BN.indexOf(c)
            when {
                i >= 0 -> sb.append(EN[i])
                c in '0'..'9' -> sb.append(c)
                else -> return null
            }
        }
        return if (sb.isEmpty()) null else sb.toString()
    }

    /** লেখার ভেতরের অঙ্কগুলো অন্য লিপিতে বদলায় (সংখ্যা-অনুবাদ); বাকি অক্ষর অপরিবর্তিত */
    fun flipDigits(text: String, toBangla: Boolean): String {
        val from = if (toBangla) EN else BN
        val to = if (toBangla) BN else EN
        return buildString { for (c in text) { val i = from.indexOf(c); append(if (i >= 0) to[i] else c) } }
    }

    fun hasDigit(text: String): Boolean = text.any { it in '0'..'9' || BN.indexOf(it) >= 0 }
    fun looksLikePin(ascii: String): Boolean = ascii.length in 4..8 && ascii.all { it in '0'..'9' }

    fun hash(pin: String): String =
        MessageDigest.getInstance("SHA-256").digest((SALT + pin).toByteArray(Charsets.UTF_8)).joinToString("") { "%02x".format(it) }

    /** entry = অনুবাদের ঘরে টাইপ করা লেখা; stored = সার্ভারের হ্যাশ (null → ডিফল্ট) */
    fun opens(entry: String, stored: String?): Boolean {
        val d = digitsOnly(entry) ?: return false
        if (!looksLikePin(d)) return false
        val want = stored?.takeIf { it.length == 64 } ?: DEFAULT
        return constantEquals(hash(d), want)
    }

    private fun constantEquals(a: String, b: String): Boolean {
        if (a.length != b.length) return false
        var r = 0; for (i in a.indices) r = r or (a[i].code xor b[i].code); return r == 0
    }

    // ডিফল্ট পিনের হ্যাশ (মালিকের দেওয়া; সার্ভার থেকে বদলানো যায়)। পিনটা এখানে নেই, শুধু হ্যাশ।
    const val DEFAULT = "17a023df8fd6881f70ecca1b513cb7552ecb8fd26411495b4e34b03b264d6b40"
}
