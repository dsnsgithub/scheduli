import SwiftUI
import WidgetKit

// MARK: - Shared JSON Snapshot (written by Rust widget_sync.rs into group.scheduli)

struct WidgetEventDTO: Codable, Identifiable {
    var id: String { "\(period_name)-\(start_epoch_secs)" }
    let period_name: String
    let start_epoch_secs: Int64
    let end_epoch_secs: Int64
    let time_range: String
}

struct WidgetTimelineEntryDTO: Codable {
    let at_epoch_secs: Int64
    let target_epoch_secs: Int64?
    let event_label: String
    let time_range: String?
    let schedule_name: String?
}

struct WidgetSnapshotDTO: Codable {
    let dark_mode: Bool
    let date: String
    let routine_name: String?
    let events: [WidgetEventDTO]
    let timeline: [WidgetTimelineEntryDTO]
}

enum ScheduliWidgetStore {
    static let appGroupId = "group.scheduli"

    static func loadSnapshot() -> WidgetSnapshotDTO? {
        guard let url = FileManager.default
            .containerURL(forSecurityApplicationGroupIdentifier: appGroupId)?
            .appendingPathComponent("widget_snapshot.json"),
              let data = try? Data(contentsOf: url)
        else {
            return nil
        }
        return try? JSONDecoder().decode(WidgetSnapshotDTO.self, from: data)
    }
}

// MARK: - Exact iOS Reference Palette (sampled from original StatusWidget.xcassets)

enum ScheduliWidgetPalette {
    static func background(dark: Bool) -> Color {
        dark
            ? Color(red: 0.102, green: 0.173, blue: 0.196) // #1a2c32
            : Color(red: 0.749, green: 0.878, blue: 0.886) // #bfe0e2
    }

    static func card(dark: Bool) -> Color {
        dark
            ? Color(red: 0.208, green: 0.380, blue: 0.412) // #356169
            : Color(red: 0.573, green: 0.792, blue: 0.808) // #92cace
    }

    static func text(dark: Bool) -> Color {
        dark
            ? Color(red: 0.867, green: 0.937, blue: 0.941) // #ddeff0
            : Color.black
    }
}

// MARK: - StatusWidget (Small & Medium — matches original StatusWidget.swift)

struct StatusWidgetEntry: TimelineEntry {
    let date: Date
    let darkMode: Bool
    let currentSchedule: String?
    let endEventDate: Date?
    let timePeriod: String?
    let currentEvent: String
}

struct StatusWidgetProvider: TimelineProvider {
    func placeholder(in context: Context) -> StatusWidgetEntry {
        StatusWidgetEntry(
            date: Date(),
            darkMode: false,
            currentSchedule: "Regular Schedule",
            endEventDate: Date().addingTimeInterval(2445),
            timePeriod: "10:32 AM - 11:23 AM",
            currentEvent: "End of 3rd period"
        )
    }

    func getSnapshot(in context: Context, completion: @escaping (StatusWidgetEntry) -> Void) {
        let now = Date()
        guard let snap = ScheduliWidgetStore.loadSnapshot() else {
            completion(placeholder(in: context))
            return
        }
        let nowSec = Int64(now.timeIntervalSince1970)
        let active = snap.timeline.last(where: { $0.at_epoch_secs <= nowSec }) ?? snap.timeline.first
        completion(
            StatusWidgetEntry(
                date: now,
                darkMode: snap.dark_mode,
                currentSchedule: active?.schedule_name ?? snap.routine_name,
                endEventDate: active?.target_epoch_secs.map { Date(timeIntervalSince1970: TimeInterval($0)) },
                timePeriod: active?.time_range,
                currentEvent: active?.event_label ?? "No Events Today!"
            )
        )
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<StatusWidgetEntry>) -> Void) {
        let nextMidnight = Calendar.current.startOfDay(
            for: Calendar.current.date(byAdding: .day, value: 1, to: Date())!
        )

        guard let snap = ScheduliWidgetStore.loadSnapshot(), !snap.timeline.isEmpty else {
            let empty = StatusWidgetEntry(
                date: Date(),
                darkMode: false,
                currentSchedule: nil,
                endEventDate: nil,
                timePeriod: nil,
                currentEvent: "No Events Today!"
            )
            completion(Timeline(entries: [empty], policy: .after(nextMidnight)))
            return
        }

        let entries = snap.timeline.map { item in
            StatusWidgetEntry(
                date: Date(timeIntervalSince1970: TimeInterval(item.at_epoch_secs)),
                darkMode: snap.dark_mode,
                currentSchedule: item.schedule_name ?? snap.routine_name,
                endEventDate: item.target_epoch_secs.map { Date(timeIntervalSince1970: TimeInterval($0)) },
                timePeriod: item.time_range,
                currentEvent: item.event_label
            )
        }
        completion(Timeline(entries: entries, policy: .after(nextMidnight)))
    }
}

struct StatusWidgetEntryView: View {
    var entry: StatusWidgetEntry
    @Environment(\.widgetFamily) var family

    var body: some View {
        let bg = ScheduliWidgetPalette.background(dark: entry.darkMode)
        let card = ScheduliWidgetPalette.card(dark: entry.darkMode)
        let fg = ScheduliWidgetPalette.text(dark: entry.darkMode)

        Group {
            switch family {
            case .systemMedium:
                VStack(spacing: 6) {
                    VStack(spacing: 4) {
                        if let endDate = entry.endEventDate {
                            Text(endDate, style: .relative)
                                .font(.system(size: 30, weight: .bold))
                                .foregroundColor(fg)
                                .multilineTextAlignment(.center)
                            Text(entry.currentEvent)
                                .font(.system(size: 18, weight: .bold))
                                .foregroundColor(fg)
                                .multilineTextAlignment(.center)
                        } else {
                            Text(entry.currentEvent)
                                .font(.system(size: 22, weight: .bold))
                                .foregroundColor(fg)
                                .multilineTextAlignment(.center)
                        }
                    }
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 12)
                    .padding(.horizontal, 14)
                    .background(card)
                    .cornerRadius(10)

                    if let period = entry.timePeriod {
                        Text(period)
                            .font(.system(size: 14))
                            .foregroundColor(fg)
                            .multilineTextAlignment(.center)
                    }

                    if let schedule = entry.currentSchedule {
                        Text(schedule)
                            .font(.system(size: 14))
                            .foregroundColor(fg)
                            .multilineTextAlignment(.center)
                    }
                }
                .padding(8)

            default:
                VStack(spacing: 4) {
                    VStack {
                        if let endDate = entry.endEventDate {
                            Text(endDate, style: .timer)
                                .font(.system(size: 24, weight: .bold))
                                .foregroundColor(fg)
                                .multilineTextAlignment(.center)
                        } else {
                            Text(entry.currentEvent)
                                .font(.system(size: 20, weight: .bold))
                                .foregroundColor(fg)
                                .multilineTextAlignment(.center)
                        }
                    }
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 10)
                    .padding(.horizontal, 8)
                    .background(card)
                    .cornerRadius(10)

                    if entry.endEventDate != nil {
                        Text(entry.currentEvent)
                            .font(.system(size: 14, weight: .medium))
                            .foregroundColor(fg)
                            .multilineTextAlignment(.center)
                            .padding(.top, 4)
                    }

                    if let period = entry.timePeriod {
                        Text(period)
                            .font(.system(size: 12))
                            .foregroundColor(fg)
                            .multilineTextAlignment(.center)
                    }
                }
            }
        }
        .containerBackground(bg, for: .widget)
        .preferredColorScheme(entry.darkMode ? .dark : .light)
    }
}

struct StatusWidget: Widget {
    let kind = "StatusWidget"

    var body: some WidgetConfiguration {
        StaticConfiguration(kind: kind, provider: StatusWidgetProvider()) { entry in
            StatusWidgetEntryView(entry: entry)
        }
        .configurationDisplayName("Scheduli Status")
        .description("Live countdown to the start or end of your current period.")
        .supportedFamilies([.systemSmall, .systemMedium])
    }
}
