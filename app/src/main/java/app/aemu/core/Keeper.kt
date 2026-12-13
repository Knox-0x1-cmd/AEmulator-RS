package app.aemu.core

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.os.IBinder
import android.os.PowerManager
import app.aemu.R
import app.aemu.ui.VmActivity

/**
 * Служба переднего плана процесса :vm. Пока она жива, Android не выгружает процесс
 * с прошивкой при сворачивании и не режет ему процессор.
 */
class Keeper : Service() {
    private var wake: PowerManager.WakeLock? = null

    override fun onBind(i: Intent?): IBinder? = null

    override fun onStartCommand(i: Intent?, flags: Int, id: Int): Int {
        val title = i?.getStringExtra("title") ?: "Android"
        runCatching { startForeground(ID, note(this, title)) }
            .onFailure { lastError = "the foreground service was refused: $it" }
        // The guest keeps its own timers, sockets and watchdog: with the CPU asleep they stall, and a
        // vendor task cleaner reads the silence as an idle app and removes it.
        if (wake == null) runCatching {
            wake = (getSystemService(Context.POWER_SERVICE) as PowerManager)
                .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "aemu:vm")
                .apply { setReferenceCounted(false); acquire() }
        }.onFailure { lastError = "wake lock: $it" }
        if (i?.action == STOP) {
            runCatching { stopForeground(STOP_FOREGROUND_REMOVE) }
            stopSelf()
        }
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        runCatching { wake?.release() }
        wake = null
        super.onDestroy()
    }

    companion object {
        private const val CH = "vm"
        private const val ID = 1
        const val STOP = "app.aemu.KEEPER_STOP"

        /** Why the last [hold] could not protect the process; shown in the boot log. */
        @Volatile var lastError: String? = null

        @JvmStatic
        fun ensureChannel(ctx: Context) {
            runCatching {
                ctx.getSystemService(NotificationManager::class.java)
                    .createNotificationChannel(NotificationChannel(CH, ctx.getString(R.string.channel_vm), NotificationManager.IMPORTANCE_LOW))
            }
        }

        @JvmStatic
        fun note(ctx: Context, title: String): Notification {
            ensureChannel(ctx)
            val open = PendingIntent.getActivity(ctx, 0, Intent(ctx, VmActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
            return Notification.Builder(ctx, CH)
                .setContentTitle(ctx.getString(R.string.vm_running, title))
                .setContentText(ctx.getString(R.string.vm_running_hint))
                .setSmallIcon(R.drawable.ic_stat_vm)
                .setContentIntent(open)
                .setOngoing(true)
                .build()
        }

        /** @return false when Android refused to promote the process; [lastError] says why. */
        fun hold(ctx: Context, title: String): Boolean {
            lastError = null
            return runCatching {
                ctx.startForegroundService(Intent(ctx, Keeper::class.java).putExtra("title", title))
                true
            }.onFailure { lastError = "cannot start the foreground service: $it" }.getOrDefault(false)
        }

        fun release(ctx: Context) {
            runCatching { ctx.stopService(Intent(ctx, Keeper::class.java)) }
        }
    }
}
