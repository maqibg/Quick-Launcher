use super::label;
use crate::theme::Colors;
use cpui::{Style, Ui};

pub(super) fn slider_row(
    ui: &mut Ui<'_>,
    colors: Colors,
    text: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    suffix: &str,
) {
    ui.column().w_fill().gap(6).children(|ui| {
        label(ui, colors, text);
        ui.slider(value, range).w_fill();
        ui.text(format!("{}{suffix}", *value))
            .text_color(colors.text.alpha(0.75))
            .text_size(12.0);
    });
}

pub(super) fn slider_reset_row(
    ui: &mut Ui<'_>,
    colors: Colors,
    text: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    suffix: &str,
    default: u32,
    reset_label: &str,
) {
    ui.column().w_fill().gap(6).children(|ui| {
        label(ui, colors, text);
        ui.row().w_fill().gap(8).items_center().children(|ui| {
            ui.slider(value, range).w_fill();
            ui.container(
                Style::row()
                    .w(92)
                    .h(34)
                    .px(10)
                    .items_center()
                    .justify_end()
                    .rounded(10)
                    .border(1, colors.border)
                    .bg(colors.input),
            )
            .children(|ui| {
                ui.text(format!("{}{suffix}", *value))
                    .text_color(colors.text)
                    .text_size(13.0);
            });
            if ui.button(reset_label).outline().clicked() {
                *value = default;
            }
        });
        ui.text(format!("{}{suffix}", *value))
            .text_color(colors.text.alpha(0.75))
            .text_size(12.0);
    });
}

pub(super) fn section_card(
    ui: &mut Ui<'_>,
    colors: Colors,
    title: &str,
    add: impl FnOnce(&mut Ui<'_>),
) {
    // The original panel lays its settings out directly on the dark surface: a bold
    // label on top and the control below, with no surrounding card.
    ui.column().w_fill().gap(6).children(|ui| {
        if !title.is_empty() {
            ui.text(title)
                .text_color(colors.text.alpha(0.88))
                .text_size(12.0)
                .font_medium();
        }
        add(ui);
    });
}

pub(super) fn two_buttons(
    ui: &mut Ui<'_>,
    colors: Colors,
    first: &str,
    second: &str,
) -> (bool, bool) {
    let mut a = false;
    let mut b = false;
    ui.row().w_fill().gap(8).children(|ui| {
        if ui.button(first).outline().w_fill().clicked() {
            a = true;
        }
        if ui.button(second).outline().w_fill().clicked() {
            b = true;
        }
    });
    let _ = colors;
    (a, b)
}
