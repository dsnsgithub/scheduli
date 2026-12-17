package com.scheduli.schedulimobile.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.SystemClock
import android.view.View
import android.widget.RemoteViews
import com.scheduli.schedulimobile.R

/**
 * Android StatusWidget matching the iOS StatusWidget reference layout:
 * - Outer rounded container (#bfe0e2 light / #1a2c32 dark)
 * - Inner 10dp rounded accent card (#92cace light / #356169 dark) with live Chronometer countdown
 * - Event label, time range, and schedule name underneath
 */
class StatusWidgetProvider : AppWidgetProvider() {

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
            val ids = manager.getAppWidgetIds(ComponentName(context, StatusWidgetProvider::class.java))
            onUpdate(context, manager, ids)
        }
    }

    companion object {
        fun updateWidget(
            context: Context,
            manager: AppWidgetManager,
            widgetId: Int,
            snapshot: WidgetSnapshot?
        ) {
            val views = RemoteViews(context.packageName, R.layout.widget_status)
            val dark = snapshot?.darkMode ?: false
            val textColor = snapshot?.textColor() ?: android.graphics.Color.BLACK

            views.setInt(
                R.id.widget_status_root,
                "setBackgroundResource",
                if (dark) R.drawable.widget_bg_dark else R.drawable.widget_bg_light
            )
            views.setInt(
                R.id.widget_status_card,
                "setBackgroundResource",
                if (dark) R.drawable.widget_card_dark else R.drawable.widget_card_light
            )

            val nowSec = System.currentTimeMillis() / 1000L
            val entry = snapshot?.activeEntry(nowSec)
            val targetSec = entry?.targetEpochSecs

            if (targetSec != null && targetSec > nowSec) {
                val remainingMs = (targetSec - nowSec) * 1000L
                val base = SystemClock.elapsedRealtime() + remainingMs
                views.setViewVisibility(R.id.widget_status_timer, View.VISIBLE)
                views.setChronometer(R.id.widget_status_timer, base, "%s", true)
                views.setChronometerCountDown(R.id.widget_status_timer, true)
                views.setTextColor(R.id.widget_status_timer, textColor)
            } else {
                views.setViewVisibility(R.id.widget_status_timer, View.GONE)
            }

            views.setTextViewText(R.id.widget_status_event, entry?.eventLabel ?: "No Events Today!")
            views.setTextColor(R.id.widget_status_event, textColor)

            if (!entry?.timeRange.isNullOrBlank()) {
                views.setViewVisibility(R.id.widget_status_range, View.VISIBLE)
                views.setTextViewText(R.id.widget_status_range, entry?.timeRange)
                views.setTextColor(R.id.widget_status_range, textColor)
            } else {
                views.setViewVisibility(R.id.widget_status_range, View.GONE)
            }

            val schedTitle = entry?.scheduleName ?: snapshot?.routineName
            if (!schedTitle.isNullOrBlank()) {
                views.setViewVisibility(R.id.widget_status_schedule, View.VISIBLE)
                views.setTextViewText(R.id.widget_status_schedule, schedTitle)
                views.setTextColor(R.id.widget_status_schedule, textColor)
            } else {
                views.setViewVisibility(R.id.widget_status_schedule, View.GONE)
            }

            val launchIntent = context.packageManager.getLaunchIntentForPackage(context.packageName)
            if (launchIntent != null) {
                val pending = PendingIntent.getActivity(
                    context,
                    0,
                    launchIntent,
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
                )
                views.setOnClickPendingIntent(R.id.widget_status_root, pending)
            }

            manager.updateAppWidget(widgetId, views)
        }
    }
}
