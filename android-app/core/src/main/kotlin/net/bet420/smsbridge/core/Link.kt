package net.bet420.smsbridge.core

/**
 * সার্ভার এই ফোনকে চেনে কি না। একটা 401 মাঝপথের কোনো সাময়িক সমস্যাও হতে পারে, তাই heartbeat-এ পরপর [LIMIT] বার 401 হলে তবেই
 * "বাতিল" দেখায়। তখনও SMS জমা হয় ও heartbeat চলে; একবার 200 এলেই নিজে ঠিক হয়, নতুন কোড লাগে না।
 */
class Link(private val store: Store) {
    interface Store { var refused: Int }

    val revoked: Boolean get() = store.refused >= LIMIT

    /** heartbeat-এর উত্তর। নেট না থাকা বা সার্ভারের সমস্যা (0, 429, 5xx) কিছু বদলায় না। */
    @Synchronized
    fun heartbeat(code: Int) {
        if (code == 200) store.refused = 0
        else if (code == 401 && store.refused < LIMIT) store.refused++
    }

    @Synchronized
    fun reset() { store.refused = 0 }

    companion object { const val LIMIT = 3 }
}
