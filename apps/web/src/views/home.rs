use gpui::prelude::FluentBuilder;
use crate::app::{Page, ScheduliApp};
use crate::presets::dvhs_schedule;
use crate::schedule_logic::{
    compute_countdown, filter_out_passing, find_correct_schedule, format_secs_12h,
    parse_routine_events,
};
use crate::theme::*;
use crate::types::ParsedEvent;
use crate::views::about::render_about_inner;
use chrono::Duration;
use gpui::*;

fn render_status_card(
    big_time: &str,
    subtitle: &str,
    time_range: &str,
    badge: Option<String>,
    progress: Option<f32>,
) -> Div {
    let mut card = div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded(px(14.))
        .bg(c(WEDGEWOOD_200))
        .border_2()
        .border_color(c(WEDGEWOOD_300))
        .shadow_lg()
        .px(px(40.))
        .py(px(52.));

    if let Some(badge_text) = badge {
        card = card.child(
            div()
                .mb(px(16.))
                .px(px(14.))
                .py(px(5.))
                .rounded_full()
                .bg(c(WEDGEWOOD_100))
                .border_1()
                .border_color(c(WEDGEWOOD_300))
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(WEDGEWOOD_800))
                .child(badge_text),
        );
    }

    if !big_time.is_empty() {
        card = card.child(
            div()
                .text_size(px(72.))
                .line_height(px(78.))
                .font_weight(FontWeight::BOLD)
                .text_color(c(WEDGEWOOD_950))
                .child(big_time.to_string()),
        );
    }

    card = card.child(
        div()
            .mt(px(14.))
            .text_size(px(26.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(c(WEDGEWOOD_950))
            .child(subtitle.to_string()),
    );

    if !time_range.is_empty() {
        card = card.child(
            div()
                .mt(px(10.))
                .text_size(px(16.))
                .text_color(c(WEDGEWOOD_800))
                .child(time_range.to_string()),
        );
    }

    if let Some(p) = progress {
        let clamped = p.clamp(0.0, 1.0);
        let fill_w = (360.0 * clamped).max(6.0);
        card = card.child(
            div()
                .mt(px(22.))
                .w(px(360.))
                .h(px(8.))
                .rounded_full()
                .bg(c(WEDGEWOOD_100))
                .border_1()
                .border_color(c(WEDGEWOOD_300))
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(px(fill_w))
                        .rounded_full()
                        .bg(c(WEDGEWOOD_500)),
                ),
        );
    }

    card
}

fn render_schedule_table(
    title: &str,
    events: &[ParsedEvent],
    active_raw_start: Option<i64>,
) -> Div {
    let mut table = div()
        .w_full()
        .max_w(px(560.))
        .rounded(px(12.))
        .border_2()
        .border_color(c(WEDGEWOOD_300))
        .bg(c(WEDGEWOOD_200))
        .overflow_hidden()
        .shadow_md()
        .flex()
        .flex_col();

    // Header
    table = table.child(
        div()
            .w_full()
            .bg(c(WEDGEWOOD_300))
            .flex()
            .items_center()
            .py(px(12.))
            .px(px(12.))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .justify_center()
                    .text_size(px(17.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(c(WEDGEWOOD_950))
                    .child("Event"),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .justify_center()
                    .text_size(px(17.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(c(WEDGEWOOD_950))
                    .child("Start Time"),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .justify_center()
                    .text_size(px(17.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(c(WEDGEWOOD_950))
                    .child("End Time"),
            ),
    );

    // Rows
    for ev in events {
        let is_active = active_raw_start == Some(ev.start_secs);
        table = table.child(
            div()
                .w_full()
                .flex()
                .items_center()
                .py(px(12.))
                .px(px(12.))
                .border_t_1()
                .border_color(c(WEDGEWOOD_300))
                .when(is_active, |d| d.bg(c(WEDGEWOOD_100)))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(8.))
                        .text_size(px(15.))
                        .font_weight(if is_active {
                            FontWeight::BOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(c(WEDGEWOOD_950))
                        .when(is_active, |d| {
                            d.child(
                                div()
                                    .w(px(8.))
                                    .h(px(8.))
                                    .rounded_full()
                                    .bg(c(WEDGEWOOD_500)),
                            )
                        })
                        .child(ev.period_name.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .justify_center()
                        .text_size(px(15.))
                        .font_weight(if is_active {
                            FontWeight::BOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(c(WEDGEWOOD_900))
                        .child(format_secs_12h(ev.start_secs)),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .justify_center()
                        .text_size(px(15.))
                        .font_weight(if is_active {
                            FontWeight::BOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(c(WEDGEWOOD_900))
                        .child(format_secs_12h(ev.end_secs)),
                ),
        );
    }

    div()
        .w_full()
        .mt(px(36.))
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .text_size(px(28.))
                .font_weight(FontWeight::BOLD)
                .text_color(c(WEDGEWOOD_950))
                .mb(px(14.))
                .child(title.to_string()),
        )
        .child(table)
}

pub fn render_home(app: &ScheduliApp, cx: &mut Context<ScheduliApp>) -> Div {
    let Some(ref sched) = app.schedule else {
        // Empty state: welcome banner + About section (exact match to index.tsx)
        return div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .px(px(24.))
            .child(
                div()
                    .w_full()
                    .max_w(px(1040.))
                    .mt(px(12.))
                    .mb(px(16.))
                    .p(px(18.))
                    .rounded(px(8.))
                    .bg(c(WEDGEWOOD_200))
                    .border_2()
                    .border_color(c(WEDGEWOOD_300))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .text_size(px(20.))
                            .text_color(c(WEDGEWOOD_950))
                            .child("Want to get started? Create a schedule"),
                    )
                    .child(
                        div()
                            .id("empty-create-link")
                            .cursor_pointer()
                            .text_size(px(20.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(c(BLUE_700))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_page(Page::Create, cx);
                            }))
                            .child("here"),
                    )
                    .child(
                        div()
                            .text_size(px(20.))
                            .text_color(c(WEDGEWOOD_950))
                            .child("or"),
                    )
                    .child(
                        div()
                            .id("empty-load-dvhs")
                            .cursor_pointer()
                            .px(px(12.))
                            .py(px(6.))
                            .rounded(px(6.))
                            .bg(c(WEDGEWOOD_400))
                            .hover(|s| s.bg(c(WEDGEWOOD_500)))
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(0xffffff))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.load_schedule_and_save(dvhs_schedule());
                                cx.notify();
                            }))
                            .child("Load DVHS Preset"),
                    ),
            )
            .child(render_about_inner());
    };

    let today = app.current_date();
    let now_time = app.current_time();
    let today_key = find_correct_schedule(sched, today);
    let tomorrow = today + Duration::days(1);
    let tomorrow_key = find_correct_schedule(sched, tomorrow);

    let date_label = today.format("%A, %b %-d, %Y").to_string();

    let mut container = div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .px(px(24.))
        .pt(px(18.));

    let mut inner = div().w_full().max_w(px(960.)).flex().flex_col().items_center();

    if let Some(ref key) = today_key {
        if let Some(routine) = sched.routines.get(key) {
            let parsed = parse_routine_events(routine, &app.period_names, &app.removed_periods);
            let countdown = compute_countdown(&parsed, now_time);
            let display_table_events = filter_out_passing(&parsed);
            let badge = format!(
                "{}  •  {}  •  {}",
                sched.about.name, routine.official_name, date_label
            );

            if countdown.is_over {
                if let Some(ref t_key) = tomorrow_key {
                    if let Some(t_routine) = sched.routines.get(t_key) {
                        let t_parsed = parse_routine_events(
                            t_routine,
                            &app.period_names,
                            &app.removed_periods,
                        );
                        let t_table = filter_out_passing(&t_parsed);
                        inner = inner
                            .child(render_status_card(
                                "",
                                "All events are over for today.",
                                "",
                                Some(badge),
                                None,
                            ))
                            .child(render_schedule_table("Tomorrow's Schedule:", &t_table, None));
                    }
                } else {
                    inner = inner
                        .child(render_status_card(
                            "",
                            "All events are over!",
                            "",
                            Some(badge),
                            None,
                        ))
                        .child(render_schedule_table(
                            "Today's Schedule:",
                            &display_table_events,
                            None,
                        ));
                }
            } else {
                let active_start = countdown
                    .active_event_index
                    .and_then(|i| parsed.get(i))
                    .map(|e| e.start_secs);
                inner = inner
                    .child(render_status_card(
                        &countdown.big_time,
                        &countdown.subtitle,
                        &countdown.time_range,
                        Some(badge),
                        countdown.progress,
                    ))
                    .child(render_schedule_table(
                        "Today's Schedule:",
                        &display_table_events,
                        active_start,
                    ));
            }
        }
    } else {
        let badge = format!("{}  •  {}", sched.about.name, date_label);
        inner = inner.child(render_status_card(
            "",
            "No events for today.",
            "",
            Some(badge),
            None,
        ));
        if let Some(ref t_key) = tomorrow_key {
            if let Some(t_routine) = sched.routines.get(t_key) {
                let t_parsed =
                    parse_routine_events(t_routine, &app.period_names, &app.removed_periods);
                let t_table = filter_out_passing(&t_parsed);
                inner =
                    inner.child(render_schedule_table("Tomorrow's Schedule:", &t_table, None));
            }
        }
    }

    container = container.child(inner);
    container
}
