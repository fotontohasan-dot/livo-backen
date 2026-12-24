package net.bet420.app

/** কোন ঠিকানা অ্যাপের ভেতরে খোলে, কোনটা ফোনের অন্য অ্যাপে */
object Links {
    const val HOME = "https://bet420.net/"
    // মেসেজ ও শেয়ারের লিংক: Telegram, WhatsApp, Facebook নিজের অ্যাপে খোলে
    private val OUTSIDE = setOf("t.me", "telegram.me", "wa.me", "whatsapp.com", "m.me", "messenger.com", "facebook.com", "play.google.com")

    fun inside(scheme: String?, host: String?): Boolean {
        val h = host.orEmpty().lowercase()
        return scheme.equals("https", true) && h.isNotEmpty() && OUTSIDE.none { h == it || h.endsWith(".$it") }
    }
}
