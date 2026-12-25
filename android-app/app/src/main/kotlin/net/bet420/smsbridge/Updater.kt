package net.bet420.smsbridge

import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.content.pm.PackageInstaller.SessionParams
import android.os.Build
import net.bet420.smsbridge.core.Updates
import java.io.File

/**
 * অ্যাপের নতুন ভার্সন নিজের সার্ভার থেকে নামিয়ে বসানো। সেটিং ও জোড়া থেকে যায়। Android নিজে দেখে একই key-তে সই করা কি না।
 * Android 12 বা নতুন ফোনে কাউকে কিছু চাপতে হয় না; পুরনো ফোনে একবার Update চাপতে হয়।
 */
object Updater {
    enum class Result { STARTED, NO_NET, BAD_FILE }
    const val BY_HAND = "by_hand"

    fun allowed(context: Context): Boolean = context.packageManager.canRequestPackageInstalls()

    /** heartbeat-এর পরে: নতুন ভার্সন থাকলে ও ফোন চুপচাপ থাকলে */
    fun auto(context: Context) {
        val bridge = Bridge.get(context)
        val prefs = bridge.prefs
        if (prefs.release == null || !Updates.mayStart(System.currentTimeMillis(), prefs.lastSms, prefs.lastUpdateTry, bridge.queue.size())) return
        prefs.lastUpdateTry = System.currentTimeMillis()
        if (allowed(context)) install(context, false) else notify(context, Intent(context, TranslateActivity::class.java))
    }

    @Synchronized
    fun install(context: Context, byHand: Boolean): Result {
        val bridge = Bridge.get(context)
        val release = bridge.prefs.release ?: return Result.BAD_FILE
        val apk = File(context.cacheDir, "update.apk")
        try {
            if (!bridge.download(release, apk)) return Result.NO_NET
            @Suppress("DEPRECATION")
            val info = context.packageManager.getPackageArchiveInfo(apk.path, 0)
            @Suppress("DEPRECATION")
            if (info?.packageName != context.packageName || info.versionCode != release.version) return Result.BAD_FILE
            val installer = context.packageManager.packageInstaller
            for (old in installer.mySessions) try { installer.abandonSession(old.sessionId) } catch (_: SecurityException) { }
            val params = SessionParams(SessionParams.MODE_FULL_INSTALL).apply {
                setAppPackageName(context.packageName)
                setSize(apk.length())
                if (Build.VERSION.SDK_INT >= 31) setRequireUserAction(SessionParams.USER_ACTION_NOT_REQUIRED)
            }
            installer.openSession(installer.createSession(params)).use { session ->
                session.openWrite("app", 0, apk.length()).use { out -> apk.inputStream().use { it.copyTo(out) }; session.fsync(out) }
                // Android ফলটা এই intent-এ লিখে দেয়, তাই mutable; ঠিকানা নিজের অ্যাপেরই
                val flags = PendingIntent.FLAG_UPDATE_CURRENT or if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0
                session.commit(PendingIntent.getBroadcast(context, 2, Intent(context, InstallReceiver::class.java).putExtra(BY_HAND, byHand), flags).intentSender)
            }
            return Result.STARTED
        } finally {
            apk.delete()
        }
    }

    fun notify(context: Context, open: Intent) {
        val tap = PendingIntent.getActivity(context, 3, open, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        context.getSystemService(NotificationManager::class.java).notify(BridgeService.UPDATE_NOTE, BridgeService.note(context, context.getString(R.string.update_tap), tap).setAutoCancel(true).build())
    }
}

/** বসানোর ফল। সফল হলে অ্যাপ নতুন ভার্সনে আবার চালু হয় (BootReceiver)। */
class InstallReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (val status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
            PackageInstaller.STATUS_SUCCESS -> Unit
            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                @Suppress("DEPRECATION")
                val confirm = intent.getParcelableExtra<Intent>(Intent.EXTRA_INTENT)?.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK) ?: return
                // পেছন থেকে পাতা খোলা যায় না, তাই নোটিফিকেশন; হাতে চাপলে সাথে সাথে
                if (intent.getBooleanExtra(Updater.BY_HAND, false)) context.startActivity(confirm) else Updater.notify(context, confirm)
            }
            else -> Bridge.get(context).prefs.updateError = status
        }
    }
}
