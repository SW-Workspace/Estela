use iced::{
    widget::{button, column, container, progress_bar, row, text},
    Alignment, Element, Length,
};

use crate::{
    app::App,
    message::{Edit, Message},
    theme::{self, tokens},
    views::recorder::clock,
    widgets::icon::{self, Icon},
};

const LABEL_SIZE: f32 = 13.0;
const BAR_HEIGHT: f32 = 6.0;
const PERCENT: f64 = 100.0;

pub(crate) fn button_view(app: &App) -> Element<'_, Message> {
    let busy = app.editor.export.is_some();
    button(
        row![
            icon::view(Icon::Export, tokens::TEXT, 15.0),
            text(app.strings.get("export")).size(LABEL_SIZE)
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([7, 12])
    .on_press_maybe((!busy).then_some(Message::Edit(Edit::Export)))
    .style(theme::primary)
    .into()
}

/// Progress while exporting, or the result of the last export.
pub(crate) fn status(app: &App) -> Option<Element<'_, Message>> {
    if let Some(progress) = &app.editor.export {
        let mut summary = format!("{:.0} %", progress.fraction * PERCENT);
        if let Some(remaining) = progress.remaining() {
            summary.push_str(" · ");
            summary.push_str(&clock(remaining.as_secs_f64()));
        }
        let content = row![
            column![
                row![
                    container(text(app.strings.get("exporting")).size(LABEL_SIZE))
                        .width(Length::Fill),
                    text(summary)
                        .size(LABEL_SIZE)
                        .font(iced::Font::MONOSPACE)
                        .color(tokens::SECONDARY),
                ],
                progress_bar(0.0..=1.0, progress.fraction as f32)
                    .girth(BAR_HEIGHT)
                    .style(theme::progress),
            ]
            .spacing(6)
            .width(Length::Fill),
            button(text(app.strings.get("cancel")).size(LABEL_SIZE))
                .on_press(Message::Edit(Edit::CancelExport))
                .style(theme::secondary),
        ]
        .spacing(12)
        .align_y(Alignment::Center);
        return Some(content.into());
    }
    let path = app.editor.exported.as_ref()?;
    let content = row![
        text(app.strings.get("exported")).size(LABEL_SIZE),
        container(
            text(path.display().to_string())
                .size(LABEL_SIZE)
                .color(tokens::SECONDARY)
                .wrapping(text::Wrapping::None)
        )
        .width(Length::Fill)
        .clip(true),
        button(text(app.strings.get("dismiss")).size(LABEL_SIZE))
            .on_press(Message::Edit(Edit::DismissExport))
            .style(theme::secondary),
    ]
    .spacing(10)
    .align_y(Alignment::Center);
    Some(content.into())
}
