use crate::app::{ActiveInput, ScheduliApp};
use crate::storage;
use crate::theme::*;
use gpui::*;

pub fn render_settings(app: &ScheduliApp, cx: &mut Context<ScheduliApp>) -> Div {
    let mut keys: Vec<String> = app.period_names.keys().cloned().collect();
    keys.sort();

    let mut card = div()
        .w_full()
        .max_w(px(900.))
        .rounded(px(14.))
        .bg(c(WEDGEWOOD_200))
        .border_2()
        .border_color(c(WEDGEWOOD_300))
        .shadow_lg()
        .p(px(32.))
        .flex()
        .flex_col()
        .gap(px(14.));

    // Header
    card = card.child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .mb(px(8.))
            .child(
                div()
                    .text_size(px(28.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(c(WEDGEWOOD_950))
                    .child("Bulk Customize Event Names"),
            )
            .child(
                div()
                    .id("btn-reset-settings")
                    .cursor_pointer()
                    .px(px(14.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .bg(c(WEDGEWOOD_300))
                    .border_2()
                    .border_color(c(WEDGEWOOD_400))
                    .hover(|s| s.bg(c(WEDGEWOOD_400)))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.reset_settings(cx);
                    }))
                    .child(
                        svg()
                            .path("icons/rotate-left.svg")
                            .size(px(15.))
                            .text_color(c(WEDGEWOOD_950)),
                    )
                    .child("Reset"),
            ),
    );

    // Rows
    for raw_name in keys {
        if app.removed_periods.contains(&raw_name) {
            continue;
        }
        let current_val = app
            .period_names
            .get(&raw_name)
            .and_then(|o| o.as_ref())
            .cloned()
            .unwrap_or_default();
        let rm_key = raw_name.clone();

        card = card.child(
            div()
                .w_full()
                .rounded(px(10.))
                .bg(c(WEDGEWOOD_300))
                .px(px(24.))
                .py(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(18.))
                .child(
                    div()
                        .w(px(120.))
                        .flex()
                        .justify_end()
                        .text_size(px(26.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(WEDGEWOOD_950))
                        .child(format!("{}:", raw_name)),
                )
                .child(div().w(px(300.)).child(app.render_input_box(
                    SharedString::from(format!("setting-period-{}", raw_name)),
                    ActiveInput::SettingPeriod(raw_name.clone()),
                    &current_val,
                    "Custom name (optional)",
                    WEDGEWOOD_200,
                    cx,
                )))
                .child(
                    div()
                        .id(SharedString::from(format!("rm-period-{}", raw_name)))
                        .cursor_pointer()
                        .p(px(8.))
                        .rounded(px(6.))
                        .hover(|s| s.bg(c(WEDGEWOOD_400)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.removed_periods.contains(&rm_key) {
                                this.removed_periods.push(rm_key.clone());
                                storage::save_removed_periods(&this.removed_periods);
                            }
                            cx.notify();
                        }))
                        .child(
                            svg()
                                .path("icons/xmark.svg")
                                .size(px(18.))
                                .text_color(c(WEDGEWOOD_950)),
                        ),
                ),
        );
    }

    // Restore hidden periods bar
    if !app.removed_periods.is_empty() {
        let mut chips = div().flex().flex_wrap().gap(px(8.));
        for hidden in app.removed_periods.clone() {
            let h_clone = hidden.clone();
            chips = chips.child(
                div()
                    .id(SharedString::from(format!("restore-period-{}", hidden)))
                    .cursor_pointer()
                    .px(px(12.))
                    .py(px(6.))
                    .rounded(px(6.))
                    .bg(c(WEDGEWOOD_300))
                    .hover(|s| s.bg(c(WEDGEWOOD_400)))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.removed_periods.retain(|p| p != &h_clone);
                        storage::save_removed_periods(&this.removed_periods);
                        cx.notify();
                    }))
                    .child(
                        svg()
                            .path("icons/plus.svg")
                            .size(px(12.))
                            .text_color(c(WEDGEWOOD_950)),
                    )
                    .child(format!("Restore {}", hidden)),
            );
        }

        card = card.child(
            div()
                .mt(px(12.))
                .p(px(16.))
                .rounded(px(10.))
                .bg(c(WEDGEWOOD_100))
                .border_1()
                .border_color(c(WEDGEWOOD_300))
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::BOLD)
                        .child("Hidden Periods (click to restore):"),
                )
                .child(chips),
        );
    }

    div()
        .w_full()
        .flex()
        .justify_center()
        .px(px(24.))
        .pt(px(18.))
        .child(card)
}
