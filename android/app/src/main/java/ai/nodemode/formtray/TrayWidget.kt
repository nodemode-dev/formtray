package ai.nodemode.formtray

import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.view.View
import android.widget.RemoteViews

/** The Home screen widget: FormTray's pinned apps, one tap each, and FormTray itself. */
class TrayWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        Tray.refresh(context)
    }

    companion object {
        const val SLOTS = 4
        private val SLOT_VIEWS = listOf(
            Triple(R.id.slot_0, R.id.slot_0_icon, R.id.slot_0_name),
            Triple(R.id.slot_1, R.id.slot_1_icon, R.id.slot_1_name),
            Triple(R.id.slot_2, R.id.slot_2_icon, R.id.slot_2_name),
            Triple(R.id.slot_3, R.id.slot_3_icon, R.id.slot_3_name),
        )

        fun draw(context: Context, manager: AppWidgetManager, shown: List<FormApps.Shown>) {
            val ids = manager.getAppWidgetIds(ComponentName(context, TrayWidget::class.java))
            if (ids.isEmpty()) return
            val views = RemoteViews(context.packageName, R.layout.tray_widget)
            views.setOnClickPendingIntent(R.id.widget_home, Tray.window(context, null, 2))
            views.setViewVisibility(R.id.widget_empty, if (shown.isEmpty()) View.VISIBLE else View.GONE)
            val size = (48 * context.resources.displayMetrics.density).toInt()
            SLOT_VIEWS.forEachIndexed { i, (slot, icon, name) ->
                val app = shown.getOrNull(i)
                if (app == null) {
                    views.setViewVisibility(slot, View.GONE)
                    return@forEachIndexed
                }
                views.setViewVisibility(slot, View.VISIBLE)
                views.setTextViewText(name, app.name)
                FormApps.icon(context, app.pkg, size)?.let { views.setImageViewBitmap(icon, it) } ?: views.setImageViewResource(icon, R.drawable.ic_tray)
                views.setContentDescription(slot, context.getString(R.string.tray_open, app.name))
                views.setOnClickPendingIntent(slot, Tray.app(context, app.id, 20 + i))
            }
            manager.updateAppWidget(ids, views)
        }
    }
}
