package ai.nodemode.formtray

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.drawable.Icon
import android.service.quicksettings.TileService
import java.util.concurrent.Executors

/**
 * Android has no tray, so FormTray's tray lives in three places: a notification that stays in the shade with the
 * pinned apps as actions, a Quick Settings tile, and a Home screen widget. All three read the same snapshot.
 */
object Tray {
    const val CHANNEL = "tray"
    const val NOTIFICATION = 1
    const val EXTRA_VIEW = "ai.nodemode.formtray.VIEW"
    const val EXTRA_APP = "ai.nodemode.formtray.APP"
    private const val ACTIONS = 2
    private val worker = Executors.newSingleThreadExecutor { task -> Thread(task, "formtray-tray").apply { isDaemon = true } }

    fun channel(context: Context) {
        val manager = context.getSystemService(NotificationManager::class.java)
        val channel = NotificationChannel(CHANNEL, context.getString(R.string.tray_channel), NotificationManager.IMPORTANCE_LOW).apply {
            description = context.getString(R.string.tray_channel_hint)
            setShowBadge(false)
        }
        manager.createNotificationChannel(channel)
    }

    fun window(context: Context, view: String?, code: Int): PendingIntent {
        val open = Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
        if (view != null) open.putExtra(EXTRA_VIEW, view)
        return PendingIntent.getActivity(context, code, open, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    }

    fun app(context: Context, id: String, code: Int): PendingIntent {
        val open = Intent(context, OpenActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK).putExtra(EXTRA_APP, id).setData(android.net.Uri.parse("formtray-open:$id"))
        return PendingIntent.getActivity(context, code, open, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    }

    fun refresh(context: Context) {
        val app = context.applicationContext
        worker.execute {
            val installed = runCatching { FormApps.installed(app) }.getOrDefault(emptyMap())
            val shown = runCatching { FormApps.shortlist(FormApps.snapshot(app), installed, TrayWidget.SLOTS) }.getOrDefault(emptyList())
            notify(app, shown, installed.size)
            TrayWidget.draw(app, AppWidgetManager.getInstance(app), shown)
            runCatching { TileService.requestListeningState(app, ComponentName(app, TrayTile::class.java)) }
        }
    }

    private fun notify(context: Context, shown: List<FormApps.Shown>, count: Int) {
        if (context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) return
        val text = if (count == 0) context.getString(R.string.tray_none) else context.resources.getQuantityString(R.plurals.tray_count, count, count)
        val builder = Notification.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.ic_tray)
            .setContentTitle(context.getString(R.string.app_name))
            .setContentText(text)
            .setContentIntent(window(context, null, 0))
            .setOngoing(true)
            .setShowWhen(false)
            .setOnlyAlertOnce(true)
            .setCategory(Notification.CATEGORY_STATUS)
        shown.take(ACTIONS).forEachIndexed { i, s ->
            val icon = Icon.createWithResource(context, R.drawable.ic_tray)
            builder.addAction(Notification.Action.Builder(icon, context.getString(R.string.tray_open, s.name), app(context, s.id, 10 + i)).build())
        }
        val switcher = Icon.createWithResource(context, R.drawable.ic_tray)
        builder.addAction(Notification.Action.Builder(switcher, context.getString(R.string.tray_switcher), window(context, "switcher", 1)).build())
        context.getSystemService(NotificationManager::class.java).notify(NOTIFICATION, builder.build())
    }
}
