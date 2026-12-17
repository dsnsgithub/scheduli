package com.scheduli.schedulimobile.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.view.View
import android.widget.RemoteViews
import com.scheduli.schedulimobile.R

/**
 * Android ScheduleWidget matching the iOS widget reference design.
 */
class ScheduleWidgetProvider : AppWidgetProvider() {

    override fun onUpdate(
        context: Context,
        appWidgetManager: AppWidgetManager,
        appWidgetIds: IntArray
    ) {
        val snapshot = WidgetSnapshot.load(context)
        for (id in appWidgetIds) {
            updateWidget(context, appWidgetManager, id, snapshot)
        }
    }

    override fun onReceive(context: Context, intent: Intent) {
        super.onReceive(context, intent)
        if (intent.action == WidgetSnapshot.ACTION_WIDGET_UPDATE) {
            val manager = AppWidgetManager.getInstance(context)
            val ids = manager.getAppWidgetIds(ComponentName(context, ScheduleWidgetProvider::class.java))
            onUpdate(context, manager, ids)
        }
    }

    companion object {
        private val ROW_IDS = intArrayOf(
            R.id.widget_sched_row_1,
            R.id.widget_sched_row_2,
            R.id.widget_sched_row_3,
            R.id.widget_sched_row_4,
            R.id.widget_sched_row_5
        )

        fun updateWidget(
            context: Context,
            manager: AppWidgetManager,
            widgetId: Int,
            snapshot: WidgetSnapshot?
        ) {
            val views = RemoteViews(context.packageName, R.layout.widget_schedule)
            val dark = snapshot?.darkMode ?: false
            val textColor = snapshot?.textColor() ?: android.graphics.Color.BLACK

            views.setInt(
                R.id.widget_schedule_root,
                "setBackgroundResource",
                if (dark) R.drawable.widget_bg_dark else R.drawable.widget_bg_light
            )
            views.setInt(
                R.id.widget_schedule_card,
                "setBackgroundResource",
                if (dark) R.drawable.widget_card_dark else R.drawable.widget_card_light
            )

            views.setTextViewText(
                R.id.widget_schedule_title,
                snapshot?.routineName ?: "No Events Today!"
            )
            views.setTextColor(R.id.widget_schedule_title, textColor)

            val events = snapshot?.events.orEmpty()
            for (i in ROW_IDS.indices) {
                val viewId = ROW_IDS[i]
                if (i < events.size) {
                    val ev = events[i]
                    views.setViewVisibility(viewId, View.VISIBLE)
                    views.setTextViewText(viewId, "${ev.periodName}: ${ev.timeRange}")
                    views.setTextColor(viewId, textColor)
                } else if (i == 0 && events.isEmpty()) {
                    views.setViewVisibility(viewId, View.VISIBLE)
                    views.setTextViewText(viewId, "No Events Today!")
                    views.setTextColor(viewId, textColor)
                } else {
                    views.setViewVisibility(viewId, View.GONE)
                }
            }

            val launchIntent = context.packageManager.getLaunchIntentForPackage(context.packageName)
            if (launchIntent != null) {
                val pending = PendingIntent.getActivity(
                    context,
                    1,
                    launchIntent,
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
                )
                views.setOnClickPendingIntent(R.id.widget_schedule_root, pending)
            }

            manager.updateAppWidget(widgetId, views)
        }
    }
}
