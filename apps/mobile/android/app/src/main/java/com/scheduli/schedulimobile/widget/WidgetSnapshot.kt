package com.scheduli.schedulimobile.widget

import android.content.Context
import android.graphics.Color
import org.json.JSONObject
import java.io.File

data class WidgetEvent(
    val periodName: String,
    val startEpochSecs: Long,
    val endEpochSecs: Long,
    val timeRange: String
)

data class WidgetTimelineEntry(
    val atEpochSecs: Long,
    val targetEpochSecs: Long?,
    val eventLabel: String,
    val timeRange: String?,
    val scheduleName: String?
)

data class WidgetSnapshot(
    val darkMode: Boolean,
    val date: String,
    val routineName: String?,
    val events: List<WidgetEvent>,
    val timeline: List<WidgetTimelineEntry>
) {
    fun activeEntry(nowEpochSecs: Long = System.currentTimeMillis() / 1000L): WidgetTimelineEntry {
        return timeline.lastOrNull { it.atEpochSecs <= nowEpochSecs }
            ?: timeline.firstOrNull()
            ?: WidgetTimelineEntry(
                atEpochSecs = nowEpochSecs,
                targetEpochSecs = null,
                eventLabel = "No Events Today!",
                timeRange = null,
                scheduleName = routineName
            )
    }

    fun textColor(): Int = if (darkMode) Color.parseColor("#DDEFF0") else Color.BLACK

    companion object {
        const val ACTION_WIDGET_UPDATE = "com.scheduli.schedulimobile.ACTION_WIDGET_UPDATE"

        fun load(context: Context): WidgetSnapshot? {
            val candidates = listOf(
                File(context.filesDir, "scheduli-mobile/widget_snapshot.json"),
                File(context.filesDir, "widget_snapshot.json")
            )
            val file = candidates.firstOrNull { it.exists() } ?: return null
            return runCatching {
                val root = JSONObject(file.readText())
                val eventsJson = root.optJSONArray("events")
                val events = buildList {
                    if (eventsJson != null) {
                        for (i in 0 until eventsJson.length()) {
                            val obj = eventsJson.getJSONObject(i)
                            add(
                                WidgetEvent(
                                    periodName = obj.optString("period_name"),
                                    startEpochSecs = obj.optLong("start_epoch_secs"),
                                    endEpochSecs = obj.optLong("end_epoch_secs"),
                                    timeRange = obj.optString("time_range")
                                )
                            )
                        }
                    }
                }
                val timelineJson = root.optJSONArray("timeline")
                val timeline = buildList {
                    if (timelineJson != null) {
                        for (i in 0 until timelineJson.length()) {
                            val obj = timelineJson.getJSONObject(i)
                            add(
                                WidgetTimelineEntry(
                                    atEpochSecs = obj.optLong("at_epoch_secs"),
                                    targetEpochSecs = if (obj.isNull("target_epoch_secs")) null else obj.optLong("target_epoch_secs"),
                                    eventLabel = obj.optString("event_label", "No Events Today!"),
                                    timeRange = if (obj.isNull("time_range")) null else obj.optString("time_range"),
                                    scheduleName = if (obj.isNull("schedule_name")) null else obj.optString("schedule_name")
                                )
                            )
                        }
                    }
                }
                WidgetSnapshot(
                    darkMode = root.optBoolean("dark_mode", false),
                    date = root.optString("date", ""),
                    routineName = if (root.isNull("routine_name")) null else root.optString("routine_name"),
                    events = events,
                    timeline = timeline
                )
            }.getOrNull()
        }
    }
}
