import SwiftUI
import WidgetKit

@main
struct ScheduliWidgetBundle: WidgetBundle {
    var body: some Widget {
        StatusWidget()
        ScheduleWidget()
    }
}
