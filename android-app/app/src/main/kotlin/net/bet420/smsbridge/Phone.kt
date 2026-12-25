package net.bet420.smsbridge

import android.Manifest.permission.*
import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager.PERMISSION_GRANTED
import android.os.Build
import android.os.PowerManager
import android.provider.Telephony.Sms
import android.telephony.SubscriptionManager
import net.bet420.smsbridge.core.*

object Phone {
    val required: List<String> = listOf(RECEIVE_SMS, READ_SMS, READ_PHONE_STATE) + if (Build.VERSION.SDK_INT >= 33) listOf(POST_NOTIFICATIONS) else emptyList()
    fun missing(context: Context): List<String> = required.filter { context.checkSelfPermission(it) != PERMISSION_GRANTED }

    /** অনুমতি না থাকলে বা চেনা না গেলে null: সার্ভার তখন অটো বন্ধ রাখে */
    @SuppressLint("MissingPermission")
    fun sims(context: Context): List<Sim>? {
        if (context.checkSelfPermission(READ_PHONE_STATE) != PERMISSION_GRANTED) return null
        return try {
            context.getSystemService(SubscriptionManager::class.java).activeSubscriptionInfoList.orEmpty()
                .map { Sim(it.subscriptionId.toString(), it.simSlotIndex, it.carrierName?.toString().orEmpty().take(40)) }
        } catch (_: SecurityException) { null }
    }

    fun batteryFree(context: Context): Boolean =
        context.getSystemService(PowerManager::class.java).isIgnoringBatteryOptimizations(context.packageName)
}

/** জোড়ার আগের ৭ দিনের ও অ্যাপ বন্ধ থাকার সময় আসা SMS ইনবক্স থেকে তোলে: শুধু অফিসিয়াল sender-এর, source = catchup (অটো-অ্যাপ্রুভে লাগে না)। */
object CatchUp {
    private const val DAY = 24 * 3600 * 1000L
    // সরাসরি আসা SMS আগে নিজের পথে যাক; তাই এইমাত্র আসাগুলো এখানে ধরা হয় না
    private const val SETTLE = 2 * 60 * 1000L

    fun run(context: Context) {
        val bridge = Bridge.get(context)
        val senders = bridge.prefs.senders.toList()
        if (!bridge.paired || senders.isEmpty() || context.checkSelfPermission(READ_SMS) != PERMISSION_GRANTED) return
        val now = System.currentTimeMillis()
        val from = now - 7 * DAY // জোড়ার আগেরগুলোও: শেষ ব্যালেন্স থেকে হিসাব নিজে শুরু হয়
        val sims = Phone.sims(context).orEmpty()
        context.contentResolver.query(
            Sms.Inbox.CONTENT_URI, arrayOf(Sms.ADDRESS, Sms.BODY, Sms.DATE, Sms.SUBSCRIPTION_ID),
            "${Sms.ADDRESS} IN (${senders.joinToString(",") { "?" }}) AND ${Sms.DATE} BETWEEN ? AND ?",
            (senders + from.toString() + (now - SETTLE).toString()).toTypedArray(), "${Sms.DATE} ASC"
        )?.use { c ->
            while (c.moveToNext()) {
                val sender = c.getString(0) ?: continue
                val body = c.getString(1) ?: continue
                bridge.accept(SmsEvent(sender, body, c.getLong(2), Sims.resolve(c.getInt(3), sims), Source.CATCHUP))
            }
        }
        bridge.queue.forgetDoneBefore(now - 7 * DAY)
    }
}
