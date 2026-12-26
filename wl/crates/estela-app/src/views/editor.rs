use iced::{
    widget::{button, column, container, row, slider, text, toggler, tooltip, Column},
    Alignment, Element, Length,
};

use estela_engine::api::{
    Activation, AudioSource, Backdrop, CameraShape, Gradient, Recording, Visibility, ZoomTrigger,
};

use crate::{
    app::{App, EditorTab},
    message::{Edit, Message},
    theme::{self, tokens},
    widgets::icon::{self, Icon},
};

pub(crate) const PANEL_WIDTH: f32 = 280.0;
const PANEL_PADDING: u16 = 14;
const PANEL_RADIUS: f32 = 12.0;
const SECTION_SPACING: f32 = 14.0;
const ROW_SPACING: f32 = 8.0;
const LABEL_SIZE: f32 = 12.0;
const NOTE_SIZE: f32 = 11.0;
const TAB_ICON_SIZE: f32 = 16.0;
const SWATCHES_PER_ROW: usize = 4;
const SWATCH_HEIGHT: f32 = 40.0;
const MAX_PADDING: f64 = 0.25;
const MIN_CAMERA_SIZE: f64 = 0.1;
const MAX_CAMERA_SIZE: f64 = 0.6;
const SLIDER_STEP: f64 = 0.01;
const PERCENT: f64 = 100.0;

pub(crate) fn panel(app: &App) -> Element<'_, Message> {
    let Some(recording) = &app.recording else {
        return column![].into();
    };
    let content = match app.editor.tab {
        EditorTab::Background => background(app, recording),
        EditorTab::Camera => camera(app, recording),
        EditorTab::Zoom => zoom(app, recording),
        EditorTab::Audio => audio(app, recording),
    };
    container(column![tabs(app), content].spacing(SECTION_SPACING))
        .padding(PANEL_PADDING)
        .width(PANEL_WIDTH)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(tokens::SURFACE.into()),
            border: iced::Border {
                radius: PANEL_RADIUS.into(),
                width: 1.0,
                color: tokens::BORDER,
            },
            ..Default::default()
        })
        .into()
}

fn tabs(app: &App) -> Element<'_, Message> {
    let tab = |kind: EditorTab, glyph: Icon, label: &'static str| {
        let selected = app.editor.tab == kind;
        let color = if selected {
            tokens::ACCENT
        } else {
            tokens::SECONDARY
        };
        button(
            column![
                icon::view(glyph, color, TAB_ICON_SIZE),
                text(app.strings.get(label)).size(NOTE_SIZE)
            ]
            .spacing(4)
            .align_x(Alignment::Center),
        )
        .padding([6, 4])
        .width(Length::Fill)
        .on_press(Message::Edit(Edit::Tab(kind)))
        .style(theme::tab(selected))
    };
    row![
        tab(EditorTab::Background, Icon::Image, "tab-background"),
        tab(EditorTab::Camera, Icon::Camera, "tab-camera"),
        tab(EditorTab::Zoom, Icon::Zoom, "tab-zoom"),
        tab(EditorTab::Audio, Icon::Volume, "tab-audio"),
    ]
    .spacing(4)
    .into()
}

fn background<'a>(app: &'a App, recording: &'a Recording) -> Element<'a, Message> {
    let style = recording.edit.style;
    let original = button(text(app.strings.get("background-original")).size(LABEL_SIZE))
        .width(Length::Fill)
        .on_press(Message::Edit(Edit::Backdrop(Backdrop::Original)))
        .style(theme::source_item(style.backdrop == Backdrop::Original));
    let mut swatches = Column::new().spacing(ROW_SPACING);
    for chunk in Gradient::ALL.chunks(SWATCHES_PER_ROW) {
        let row = chunk
            .iter()
            .fold(row![].spacing(ROW_SPACING), |row, gradient| {
                row.push(swatch(app, *gradient, style.backdrop))
            });
        swatches = swatches.push(row);
    }
    let mut content = column![label(app, "background"), original, swatches];
    if style.backdrop != Backdrop::Original {
        content = content.push(valued_slider(
            app,
            "padding",
            0.0..=MAX_PADDING,
            style.padding,
            |value| Message::Edit(Edit::Padding(value)),
        ));
    }
    content.spacing(SECTION_SPACING).into()
}

fn swatch(app: &App, gradient: Gradient, selected: Backdrop) -> Element<'_, Message> {
    let is_selected = selected == Backdrop::Gradient(gradient);
    tooltip(
        button(text(""))
            .width(Length::Fill)
            .height(SWATCH_HEIGHT)
            .on_press(Message::Edit(Edit::Backdrop(Backdrop::Gradient(gradient))))
            .style(theme::swatch(gradient.stops(), is_selected)),
        text(app.strings.get(gradient.key())).size(LABEL_SIZE),
        tooltip::Position::Bottom,
    )
    .into()
}

fn camera<'a>(app: &'a App, recording: &'a Recording) -> Element<'a, Message> {
    if recording.camera.is_none() {
        return note(app, "no-camera-track");
    }
    let overlay = recording.edit.camera;
    let visible = overlay.visibility == Visibility::Visible;
    let shape = |kind: CameraShape, glyph: Icon, key: &'static str| {
        let selected = overlay.shape == kind;
        button(
            row![
                icon::view(glyph, tokens::TEXT, 14.0),
                text(app.strings.get(key)).size(LABEL_SIZE)
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .on_press(Message::Edit(Edit::CameraShape(kind)))
        .style(theme::source_item(selected))
    };
    let mut content = column![switch(app, "camera-visible", visible, |enabled| {
        Message::Edit(Edit::CameraVisible(enabled))
    })];
    if visible {
        content = content
            .push(label(app, "camera-shape"))
            .push(
                row![
                    shape(CameraShape::Circle, Icon::Circle, "shape-circle"),
                    shape(CameraShape::Rounded, Icon::Square, "shape-rounded"),
                ]
                .spacing(ROW_SPACING),
            )
            .push(valued_slider(
                app,
                "camera-size",
                MIN_CAMERA_SIZE..=MAX_CAMERA_SIZE,
                overlay.size,
                |value| Message::Edit(Edit::CameraSize(value)),
            ))
            .push(note(app, "camera-drag-hint"));
    }
    content.spacing(SECTION_SPACING).into()
}

fn zoom<'a>(app: &'a App, recording: &'a Recording) -> Element<'a, Message> {
    let enabled = recording.edit.autozoom == Activation::Enabled;
    let count = format!("{} {}", recording.zooms.len(), app.strings.get("zooms"));
    let mut content = column![
        switch(app, "autozoom", enabled, Message::AutoZoom),
        text(count).size(LABEL_SIZE).color(tokens::SECONDARY),
    ];
    let hint = match recording.zoom_trigger {
        ZoomTrigger::CursorDwell => Some("wayland-dwell"),
        ZoomTrigger::Unavailable => Some("wayland-zoom"),
        ZoomTrigger::Clicks => None,
    };
    if let Some(key) = hint {
        content = content.push(note(app, key));
    }
    content.spacing(SECTION_SPACING).into()
}

fn audio<'a>(app: &'a App, recording: &'a Recording) -> Element<'a, Message> {
    let edit = recording.edit;
    // Version 1 files store the microphone without listing it.
    let microphone =
        recording.audio.is_empty() || recording.audio.contains(&AudioSource::Microphone);
    let system = recording.audio.contains(&AudioSource::System);
    column![
        track(
            app,
            "microphone-track",
            microphone,
            edit.microphone == Activation::Enabled,
            |enabled| Message::Edit(Edit::Microphone(enabled)),
        ),
        track(
            app,
            "system-track",
            system,
            edit.system_audio == Activation::Enabled,
            |enabled| Message::Edit(Edit::SystemAudio(enabled)),
        ),
    ]
    .spacing(SECTION_SPACING)
    .into()
}

fn track<'a>(
    app: &'a App,
    key: &'static str,
    recorded: bool,
    enabled: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message> {
    if !recorded {
        return column![label(app, key), note(app, "track-missing")]
            .spacing(4)
            .into();
    }
    switch(app, key, enabled, on_toggle)
}

fn switch<'a>(
    app: &'a App,
    key: &'static str,
    enabled: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message> {
    row![
        container(text(app.strings.get(key)).size(LABEL_SIZE)).width(Length::Fill),
        toggler(enabled).on_toggle(on_toggle),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn valued_slider<'a>(
    app: &'a App,
    key: &'static str,
    range: std::ops::RangeInclusive<f64>,
    value: f64,
    on_change: impl Fn(f64) -> Message + 'a,
) -> Element<'a, Message> {
    column![
        row![
            container(label(app, key)).width(Length::Fill),
            text(format!("{:.0} %", value * PERCENT))
                .size(LABEL_SIZE)
                .font(iced::Font::MONOSPACE),
        ],
        slider(range, value, on_change)
            .step(SLIDER_STEP)
            .on_release(Message::Edit(Edit::Settle)),
    ]
    .spacing(6)
    .into()
}

fn label<'a>(app: &'a App, key: &'static str) -> Element<'a, Message> {
    text(app.strings.get(key)).size(LABEL_SIZE).into()
}

fn note<'a>(app: &'a App, key: &'static str) -> Element<'a, Message> {
    text(app.strings.get(key))
        .size(NOTE_SIZE)
        .color(tokens::SECONDARY)
        .into()
}
