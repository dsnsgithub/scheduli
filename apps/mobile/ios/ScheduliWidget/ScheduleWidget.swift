import SwiftUI
import WidgetKit

// MARK: - ScheduleWidget (Medium & Large — matches iOS StatusWidget aesthetic)

struct ScheduleWidgetEntry: TimelineEntry {
    let date: Date
    let darkMode: Bool
    let routineName: String
    let events: [WidgetEventDTO]
}

struct ScheduleWidgetProvider: TimelineProvider {
    func placeholder(in context: Context) -> ScheduleWidgetEntry {
        ScheduleWidgetEntry(
            date: Date(),
            darkMode: false,
            routineName: "Regular Schedule",
            events: [
                WidgetEventDTO(period_name: "1st period", start_epoch_secs: 0, end_epoch_secs: 0, time_range: "8:30 AM - 9:21 AM"),
                WidgetEventDTO(period_name: "2nd period", start_epoch_secs: 0, end_epoch_secs: 0, time_range: "9:27 AM - 10:18 AM"),
                WidgetEventDTO(period_name: "Break", start_epoch_secs: 0, end_epoch_secs: 0, time_range: "10:18 AM - 10:26 AM"),
                WidgetEventDTO(period_name: "3rd period", start_epoch_secs: 0, end_epoch_secs: 0, time_range: "10:32 AM - 11:23 AM"),
            ]
        )
    }

    func getSnapshot(in context: Context, completion: @escaping (ScheduleWidgetEntry) -> Void) {
        completion(loadEntry())
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<ScheduleWidgetEntry>) -> Void) {
        let nextMidnight = Calendar.current.startOfDay(
            for: Calendar.current.date(byAdding: .day, value: 1, to: Date())!
        )
        completion(Timeline(entries: [loadEntry()], policy: .after(nextMidnight)))
    }

    private func loadEntry() -> ScheduleWidgetEntry {
        guard let snap = ScheduliWidgetStore.loadSnapshot() else {
            return ScheduleWidgetEntry(date: Date(), darkMode: false, routineName: "Scheduli", events: [])
        }
        return ScheduleWidgetEntry(
            date: Date(),
            darkMode: snap.dark_mode,
            routineName: snap.routine_name ?? "No Events Today!",
            events: snap.events
        )
    }
}

struct ScheduleWidgetEntryView: View {
    var entry: ScheduleWidgetEntry
    @Environment(\.widgetFamily) var family

    var body: some View {
        let bg = ScheduliWidgetPalette.background(dark: entry.darkMode)
        let card = ScheduliWidgetPalette.card(dark: entry.darkMode)
        let fg = ScheduliWidgetPalette.text(dark: entry.darkMode)
        let maxRows = family == .systemLarge ? 8 : 4

        VStack(spacing: 6) {
            Text(entry.routineName)
                .font(.system(size: 14, weight: .bold))
                .foregroundColor(fg)
                .lineLimit(1)

            VStack(spacing: 4) {
                if entry.events.isEmpty {
                    Text("No Events Today!")
                        .font(.system(size: 16, weight: .bold))
                        .foregroundColor(fg)
                        .padding(.vertical, 12)
                } else {
                    ForEach(entry.events.prefix(maxRows)) { ev in
                        HStack(spacing: 6) {
                            Text("\(ev.period_name):")
                                .font(.system(size: 13, weight: .bold))
                                .foregroundColor(fg)
                                .lineLimit(1)
                            Spacer(minLength: 4)
                            Text(ev.time_range)
                                .font(.system(size: 12))
                                .foregroundColor(fg)
                                .lineLimit(1)
                        }
                    }
                }
            }
            .frame(maxWidth: .infinity)
            .padding(.vertical, 10)
            .padding(.horizontal, 12)
            .background(card)
            .cornerRadius(10)
        }
        .padding(8)
        .containerBackground(bg, for: .widget)
        .preferredColorScheme(entry.darkMode ? .dark : .light)
    }
}

struct ScheduleWidget: Widget {
    let kind = "ScheduleWidget"

    var body: some WidgetConfiguration {
        StaticConfiguration(kind: kind, provider: ScheduleWidgetProvider()) { entry in
            ScheduleWidgetEntryView(entry: entry)
        }
        .configurationDisplayName("Today's Schedule")
        .description("View today's periods and bell times at a glance.")
        .supportedFamilies([.systemMedium, .systemLarge])
    }
}
