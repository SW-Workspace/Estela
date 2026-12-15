use iced::{
    widget::{button, container, mouse_area, row, space, text, tooltip},
    Alignment, Element, Length,
};

use estela_engine::api::SourceKind;

use crate::{
    app::{App, Popover, State},
    message::Message,
    theme::{self, tokens},
    widgets::icon::{self, Icon},
};

pub const HEIGHT: f32 = 56.0;
pub const HINT_WIDTH: u32 = 220;
pub const HINT_HEIGHT: u32 = 30;
const HINT_TEXT_SIZE: f32 = 12.0;
const SOURCE_NAME_LIMIT: usize = 14;

pub(crate) fn view(app: &App) -> Element<'_, Message> {
    let controls = if matches!(app.state, State::Recording | State::Paused) {
        active(app)
    } else {
        ready(app)
    };
    mouse_area(
        container(container(controls).center_y(Length::Fill))
            .padding([8, 12])
            .width(Length::Fill)
            .height(HEIGHT)
            .style(theme::pill),
    )
    .on_press(Message::Drag)
    .into()
}

fn ready(app: &App) -> Element<'_, Message> {
    let strings = &app.strings;
    let kind = if app.kind == SourceKind::Display {
        Icon::Screen
    } else {
        Icon::Window
    };
    let fallback = strings.get(if app.kind == SourceKind::Display {
        "display"
    } else {
        "window"
    });
    let name = app
        .selected
        .as_ref()
        .filter(|source| !source.name.is_empty())
        .map_or(fallback, |source| source.name.as_str());
    let label = if name.chars().count() > SOURCE_NAME_LIMIT {
        format!(
            "{}…",
            name.chars().take(SOURCE_NAME_LIMIT).collect::<String>()
        )
    } else {
        name.to_owned()
    };
    let source = button(
        row![
            icon::view(kind, tokens::SECONDARY, 16.0),
            text(label).size(13).width(Length::Fill),
            icon::view(Icon::Chevron, tokens::SECONDARY, 10.0)
        ]
        .spacing(7)
        .align_y(Alignment::Center),
    )
    .on_press(Message::TogglePopover(Popover::Source))
    .padding([9, 12])
    .width(148)
    .style(theme::chip);
    let record = button(
        row![
            icon::view(Icon::Record, tokens::TEXT, 14.0),
            text(strings.get("record")).size(13)
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .on_press_maybe(app.selected.is_some().then_some(Message::Record))
    .padding([9, 14])
    .style(theme::record);
    row![
        grip(),
        source,
        microphone(app),
        camera(app),
        system_audio(app),
        space::horizontal(),
        record,
        bar_control(Icon::More, "more", Message::TogglePopover(Popover::Menu)),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

fn active(app: &App) -> Element<'_, Message> {
    let paused = app.state == State::Paused;
    let color = if paused {
        tokens::WARNING
    } else {
        tokens::RECORD
    };
    let mut status = row![
        icon::view(Icon::Record, color, 14.0),
        text(elapsed(app.elapsed)).size(14)
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    if paused {
        status = status.push(text(app.strings.get("paused")).size(11).color(color));
    }
    let timer = container(status)
        .padding([9, 10])
        .style(move |_| container::Style {
            background: Some(color.scale_alpha(0.13).into()),
            border: iced::Border {
                radius: 18.0.into(),
                ..Default::default()
            },
            ..Default::default()
        });
    let pause = button(icon::view(
        if paused { Icon::Play } else { Icon::Pause },
        tokens::TEXT,
        16.0,
    ))
    .padding(10)
    .on_press(Message::Pause)
    .style(if paused { theme::resume } else { theme::chip });
    let pause = hinted(pause, if paused { "resume" } else { "pause" });
    let stop = button(
        row![
            icon::view(Icon::Stop, tokens::RECORD, 13.0),
            text(app.strings.get("stop")).size(13)
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .on_press(Message::Stop)
    .padding([9, 12])
    .style(theme::stop);
    row![
        grip(),
        timer,
        microphone(app),
        camera(app),
        system_audio(app),
        space::horizontal(),
        pause,
        stop,
        bar_control(Icon::Restart, "restart", Message::Restart),
        bar_control(Icon::More, "more", Message::TogglePopover(Popover::Menu)),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

fn grip<'a>() -> Element<'a, Message> {
    mouse_area(container(icon::view(Icon::Grip, tokens::SECONDARY, 16.0)).padding(7))
        .on_press(Message::Drag)
        .on_enter(Message::Hint(Some("drag")))
        .on_exit(Message::Hint(None))
        .interaction(iced::mouse::Interaction::Grab)
        .into()
}

// Windows clips the bar window, so tooltips use a hint area the app knows.
fn hinted<'a>(content: impl Into<Element<'a, Message>>, key: &'static str) -> Element<'a, Message> {
    mouse_area(content)
        .on_enter(Message::Hint(Some(key)))
        .on_exit(Message::Hint(None))
        .into()
}

fn bar_control<'a>(kind: Icon, key: &'static str, message: Message) -> Element<'a, Message> {
    let button = button(icon::view(kind, tokens::SECONDARY, 16.0))
        .padding(7)
        .on_press(message)
        .style(theme::quiet);
    hinted(button, key)
}

pub(crate) fn hint<'a>(app: &'a App, key: &'a str) -> Element<'a, Message> {
    container(text(app.strings.get(key)).size(HINT_TEXT_SIZE))
        .center_x(HINT_WIDTH as f32)
        .center_y(HINT_HEIGHT as f32)
        .style(theme::pill)
        .into()
}

fn microphone(app: &App) -> Element<'_, Message> {
    let (kind, color, label) = if app.preferences.microphone_enabled {
        (Icon::Mic, tokens::SECONDARY, "microphone")
    } else {
        (Icon::MicOff, tokens::WARNING, "no-audio")
    };
    let content = row![
        icon::view(kind, color, 15.0),
        text(app.strings.get(label)).size(12)
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    button(content)
        .on_press(Message::TogglePopover(Popover::Microphone))
        .padding([9, 9])
        .style(theme::muted)
        .into()
}

fn camera(app: &App) -> Element<'_, Message> {
    let (kind, color, key) = if app.preferences.camera_id.is_some() {
        (Icon::Camera, tokens::SECONDARY, "camera-on")
    } else {
        (Icon::CameraOff, tokens::WARNING, "camera-off")
    };
    let button = button(icon::view(kind, color, 16.0))
        .padding(9)
        .on_press(Message::TogglePopover(Popover::Camera))
        .style(theme::muted);
    hinted(button, key)
}

fn system_audio(app: &App) -> Element<'_, Message> {
    let (kind, color, key) = if app.preferences.system_audio {
        (Icon::Volume, tokens::SECONDARY, "system-audio-on")
    } else {
        (Icon::VolumeOff, tokens::WARNING, "system-audio-off")
    };
    let button = button(icon::view(kind, color, 16.0))
        .padding(9)
        .on_press_maybe((app.state == State::Ready).then_some(Message::ToggleSystemAudio))
        .style(theme::muted);
    hinted(button, key)
}

pub(crate) fn control<'a>(
    app: &'a App,
    kind: Icon,
    label: &'a str,
    message: Message,
) -> Element<'a, Message> {
    tooltip(
        button(icon::view(kind, tokens::SECONDARY, 16.0))
            .padding(7)
            .on_press(message)
            .style(theme::quiet),
        text(app.strings.get(label)).size(12),
        tooltip::Position::Bottom,
    )
    .into()
}

fn elapsed(seconds: f64) -> String {
    let seconds = seconds.max(0.0) as u64;
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}
