package net.bet420.smsbridge.core

/** code 0 = নেট নেই বা সংযোগ কেটে গেছে */
data class Reply(val code: Int, val serverTime: Long? = null)

enum class Outcome { DONE, RETRY, UNAUTHORIZED }

/**
 * জমা SMS একটা একটা করে, পুরনো আগে পাঠায়। সার্ভার 200 দিলে তবেই "পাঠানো হয়েছে"। নেট বা সার্ভারের সমস্যায় বাকিগুলো
 * জমাই থাকে, WorkManager আবার চেষ্টা করে। একই SMS দুবার গেলেও সার্ভার দ্বিতীয়বার কিছু করে না।
 */
class Uploader(private val queue: EventQueue, private val clock: Clock, private val post: (path: String, body: String) -> Reply) {
    /** সার্ভারের ঘড়ির সাথে ফোনের ঘড়ির ফারাক */
    interface Clock {
        var offset: Long
        fun now(): Long
    }

    @Synchronized
    fun flush(): Outcome {
        for (item in queue.pending()) {
            var reply = send(item)
            // ফোনের ঘড়ি ভুল থাকলে প্রথমবার 401; সার্ভারের সময় জেনে একবারই আবার
            if (reply.code == 401 && learnClock(reply)) reply = send(item)
            when {
                reply.code in 200..299 -> queue.finish(item)
                reply.code == 401 -> return Outcome.UNAUTHORIZED
                reply.code == 400 || reply.code == 413 -> queue.finish(item) // এই SMS কখনোই নেবে না; বাকিগুলো আটকানো যাবে না
                else -> return Outcome.RETRY
            }
        }
        return Outcome.DONE
    }

    private fun send(item: EventQueue.Item): Reply = post(Protocol.EVENT, item.event.json(clock.offset))

    /** @return ফারাক এক মিনিটের বেশি বদলালে true */
    fun learnClock(reply: Reply): Boolean {
        val server = reply.serverTime ?: return false
        val offset = server - clock.now()
        val changed = kotlin.math.abs(offset - clock.offset) > 60_000
        if (changed) clock.offset = offset
        return changed
    }
}
