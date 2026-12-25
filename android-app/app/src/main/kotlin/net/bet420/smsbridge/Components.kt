package net.bet420.smsbridge

import android.app.*
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.*
import android.provider.Telephony.Sms.Intents
import android.telephony.SubscriptionManager
import androidx.work.*
import net.bet420.smsbridge.core.*
import java.util.concurrent.TimeUnit

/** নতুন SMS। কয়েক ভাগে এলে Android একসাথেই দেয়; ভাগগুলো জোড়া লাগিয়ে একটা SMS ধরা হয়। */
class SmsReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != Intents.SMS_RECEIVED_ACTION) return
        val parts = Intents.getMessagesFromIntent(intent).orEmpty().filterNotNull()
        val first = parts.firstOrNull() ?: return
        val sender = first.displayOriginatingAddress ?: return
        val body = parts.joinToString("") { it.displayMessageBody.orEmpty() }
        val sub = intent.getIntExtra(SubscriptionManager.EXTRA_SUBSCRIPTION_INDEX, intent.getIntExtra("subscription", -1))
        val sim = Sims.resolve(sub, Phone.sims(context).orEmpty())
        val bridge = Bridge.get(context)
        if (!bridge.accept(SmsEvent(sender, body, System.currentTimeMillis(), sim, Source.LIVE))) return
        SendWorker.now(context) // অ্যাপ মাঝপথে বন্ধ হলেও যাবে
        val pending = goAsync()
        bridge.background { try { bridge.flush() } finally { pending.finish() } }
    }
}

class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == Intent.ACTION_BOOT_COMPLETED || intent.action == Intent.ACTION_MY_PACKAGE_REPLACED) BridgeService.start(context)
    }
}

/** জমা SMS আবার পাঠানো: নেট এলেই, ব্যর্থ হলে ধীরে ধীরে বাড়তি বিরতিতে */
class SendWorker(context: Context, params: WorkerParameters) : Worker(context, params) {
    override fun doWork(): Result {
        val bridge = Bridge.get(applicationContext)
        CatchUp.run(applicationContext)
        val periodic = tags.contains(PERIODIC)
        if (periodic) { bridge.heartbeat(); BridgeService.start(applicationContext) }
        val sent = bridge.flush() == Outcome.DONE
        if (periodic && sent) Updater.auto(applicationContext)
        return if (sent || !bridge.paired || bridge.revoked) Result.success() else Result.retry()
    }

    companion object {
        private const val PERIODIC = "periodic"
        private val net = Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build()

        fun now(context: Context) {
            WorkManager.getInstance(context).enqueueUniqueWork("send", ExistingWorkPolicy.APPEND_OR_REPLACE,
                OneTimeWorkRequestBuilder<SendWorker>().setConstraints(net).setBackoffCriteria(BackoffPolicy.EXPONENTIAL, 15, TimeUnit.SECONDS).build())
        }
        /** সার্ভিস কোনো কারণে থেমে গেলে ১৫ মিনিটে আবার তোলে */
        fun periodic(context: Context) {
            WorkManager.getInstance(context).enqueueUniquePeriodicWork(PERIODIC, ExistingPeriodicWorkPolicy.KEEP,
                PeriodicWorkRequestBuilder<SendWorker>(15, TimeUnit.MINUTES).addTag(PERIODIC).build())
        }
    }
}

/** সবসময় চালু: ৫ মিনিটে একবার ফোনের অবস্থা জানায়, হারানো SMS তোলে, জমা থাকলে পাঠায়। */
class BridgeService : Service() {
    private val handler = Handler(Looper.getMainLooper())
    private var wake: PowerManager.WakeLock? = null
    private val beat = object : Runnable {
        override fun run() {
            val bridge = Bridge.get(this@BridgeService)
            bridge.background {
                CatchUp.run(this@BridgeService)
                bridge.heartbeat()
                if (bridge.flush() == Outcome.RETRY) SendWorker.now(this@BridgeService)
                getSystemService(NotificationManager::class.java).notify(NOTE, notification())
                Updater.auto(this@BridgeService)
            }
            handler.postDelayed(this, BEAT)
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        getSystemService(NotificationManager::class.java).createNotificationChannel(NotificationChannel(CHANNEL, getString(R.string.channel), NotificationManager.IMPORTANCE_LOW))
        if (Build.VERSION.SDK_INT >= 34) startForeground(NOTE, notification(), ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE) else startForeground(NOTE, notification())
        // ফোন ঘুমালে ৫ মিনিটের গণনা থেমে যায়; পেমেন্ট ফোন চার্জে থাকে, তাই জাগিয়ে রাখা হয়
        wake = getSystemService(PowerManager::class.java).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "bridge:beat").apply { @Suppress("WakelockTimeout") acquire() }
        SendWorker.periodic(this)
        handler.post(beat)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int = START_STICKY

    override fun onDestroy() {
        handler.removeCallbacks(beat)
        wake?.takeIf { it.isHeld }?.release()
        super.onDestroy()
    }

    private fun notification(): Notification {
        val bridge = Bridge.get(this)
        val text = when {
            bridge.revoked -> getString(R.string.note_revoked)
            !bridge.paired -> getString(R.string.note_unpaired)
            else -> getString(R.string.note_ok, bridge.queue.size())
        }
        return note(this, text, PendingIntent.getActivity(this, 0, Intent(this, TranslateActivity::class.java), PendingIntent.FLAG_IMMUTABLE)).setOngoing(true).build()
    }

    companion object {
        private const val CHANNEL = "bridge"
        private const val NOTE = 1
        const val UPDATE_NOTE = 2
        private const val BEAT = 5 * 60 * 1000L

        fun note(context: Context, text: String, tap: PendingIntent): Notification.Builder =
            Notification.Builder(context, CHANNEL).setSmallIcon(R.drawable.ic_app).setContentTitle(context.getString(R.string.app_name)).setContentText(text).setContentIntent(tap)

        fun start(context: Context) {
            if (!Bridge.get(context).paired) return
            // Android পেছন থেকে চালু করতে না দিলে (ব্যাটারি সেটিং ঠিক না থাকলে) পরের সুযোগে আবার
            try { context.startForegroundService(Intent(context, BridgeService::class.java)) } catch (e: IllegalStateException) { android.util.Log.w("bridge", e.javaClass.simpleName) }
        }
    }
}
