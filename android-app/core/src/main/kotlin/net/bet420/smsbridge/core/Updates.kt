package net.bet420.smsbridge.core

/** সার্ভারে থাকা অ্যাপের ভার্সন (heartbeat-এর উত্তরে আসে) */
data class Release(val version: Int, val sha256: String, val size: Int)

object Updates {
    private const val MAX_BYTES = 12 * 1024 * 1024
    private const val QUIET = 10 * 60 * 1000L
    private const val AGAIN = 6 * 3600 * 1000L

    /** শুধু এখনকারটার চেয়ে নতুন ভার্সন; তথ্যে গরমিল থাকলে null */
    fun newer(current: Int, version: Int?, sha256: String?, size: Int?): Release? =
        if (version == null || sha256 == null || size == null || version <= current || size !in 1..MAX_BYTES || !Regex("[0-9a-f]{64}").matches(sha256)) null
        else Release(version, sha256, size)

    /** বসানোর কয়েক সেকেন্ড অ্যাপ বন্ধ থাকে, তাই SMS আসার মাঝখানে নয়; না বসলে ৬ ঘণ্টা পরে আবার */
    fun mayStart(now: Long, lastSms: Long, lastTry: Long, queued: Int): Boolean = queued == 0 && now - lastSms > QUIET && (now - lastTry > AGAIN || lastTry > now)
}
