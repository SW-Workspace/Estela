use iced::{
    mouse,
    widget::{column, container, image, mouse_area, responsive, row, slider, text},
    Alignment, Element, Length, Size,
};

use estela_engine::api;

use crate::{
    app::App,
    message::{Edit, Message},
    theme::tokens,
    views::{
        editor, export,
        recorder::{clock, error_view},
    },
    widgets::icon::Icon,
    windows::recording_bar::control,
};

const PAGE_PADDING: u16 = 16;
const SECTION_SPACING: f32 = 12.0;
const CONTROL_SPACING: f32 = 8.0;
const STAGE_PADDING: u16 = 16;
const STAGE_RADIUS: f32 = 12.0;
const TITLE_SIZE: f32 = 16.0;
const CLOCK_SIZE: f32 = 14.0;
const NANOS_PER_SECOND: f64 = 1e9;

pub(crate) fn view(app: &App) -> Element<'_, Message> {
    let player = column![
        stage(app),
        slider(0.0..=app.duration().max(0.001), app.position, Message::Seek)
            .step(0.001)
            .on_release(Message::SeekCommit),
        transport(app),
        trim(app),
    ]
    .spacing(SECTION_SPACING)
    .width(Length::Fill);
    let body = row![player, editor::panel(app)]
        .spacing(SECTION_SPACING)
        .height(Length::Fill);
    let mut content = column![header(app), body].spacing(SECTION_SPACING);
    if let Some(status) = export::status(app) {
        content = content.push(status);
    }
    if let Some(error) = &app.error {
        content = content.push(error_view(app, error));
    }
    container(content)
        .padding(PAGE_PADDING)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(tokens::BASE.into()),
            text_color: Some(tokens::TEXT),
            ..Default::default()
        })
        .into()
}

fn header(app: &App) -> Element<'_, Message> {
    let title = app
        .recording
        .as_ref()
        .map(|recording| recording.title.as_str())
        .unwrap_or_default();
    // A long title is clipped so it never pushes the actions out of view.
    let title = container(text(title).size(TITLE_SIZE).wrapping(text::Wrapping::None))
        .width(Length::Fill)
        .clip(true);
    row![
        title,
        export::button_view(app),
        control(app, Icon::Record, "new", Message::New),
        control(app, Icon::Folder, "open", Message::Open),
        control(app, Icon::Close, "close", Message::Close),
    ]
    .spacing(CONTROL_SPACING)
    .align_y(Alignment::Center)
    .into()
}

fn stage(app: &App) -> Element<'_, Message> {
    let canvas: Element<'_, Message> = match &app.image {
        Some(handle) => responsive(move |bounds| canvas(app, handle, bounds)).into(),
        None => text(app.strings.get("loading")).into(),
    };
    container(canvas)
        .padding(STAGE_PADDING)
        .center(Length::Fill)
        .style(|_| container::Style {
            background: Some(
                iced::gradient::Linear::new(iced::Radians(0.75))
                    .add_stop(0.0, iced::Color::from_rgb8(57, 39, 100))
                    .add_stop(1.0, iced::Color::from_rgb8(20, 37, 61))
                    .into(),
            ),
            border: iced::Border {
                radius: STAGE_RADIUS.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

fn transport(app: &App) -> Element<'_, Message> {
    let (play_icon, play_label) = if app.playing {
        (Icon::Pause, "play-pause")
    } else {
        (Icon::Play, "play")
    };
    let position = format!("{} / {}", clock(app.position), clock(app.duration()));
    // Wrapping keeps every control reachable when the window is narrow.
    row![
        control(app, Icon::Previous, "frame-back", Message::Step(-1)),
        control(app, play_icon, play_label, Message::Play),
        control(app, Icon::Next, "frame-next", Message::Step(1)),
        text(position).size(CLOCK_SIZE),
        control(app, Icon::Maximize, "fullscreen", Message::Fullscreen),
    ]
    .spacing(CONTROL_SPACING)
    .align_y(Alignment::Center)
    .wrap()
    .vertical_spacing(CONTROL_SPACING)
    .into()
}

/// Shows the frame at its fitted size so pointer positions map to the canvas.
fn canvas<'a>(app: &'a App, handle: &image::Handle, bounds: Size) -> Element<'a, Message> {
    let Some(recording) = &app.recording else {
        return column![].into();
    };
    let (width, height) = api::canvas((recording.width, recording.height), api::PREVIEW_BOUNDS);
    let scale = (bounds.width / width as f32).min(bounds.height / height as f32);
    let size = Size::new(width as f32 * scale, height as f32 * scale);
    let interaction = if app.editor.drag.is_some() {
        mouse::Interaction::Grabbing
    } else if app
        .editor
        .pointer
        .is_some_and(|point| app.over_camera(point))
    {
        mouse::Interaction::Grab
    } else {
        mouse::Interaction::default()
    };
    let frame = image(handle.clone())
        .border_radius(STAGE_RADIUS)
        .width(size.width)
        .height(size.height);
    let area = mouse_area(frame)
        .on_move(move |point| {
            Message::Edit(Edit::Pointer(iced::Point::new(
                point.x / size.width,
                point.y / size.height,
            )))
        })
        .on_press(Message::Edit(Edit::Press))
        .on_release(Message::Edit(Edit::Release))
        .on_exit(Message::Edit(Edit::Release))
        .interaction(interaction);
    container(area).center(Length::Fill).into()
}

fn trim(app: &App) -> Element<'_, Message> {
    let Some(recording) = &app.recording else {
        return column![].into();
    };
    let range = recording.edit.range(recording.duration);
    let seconds = |time: api::Time| time.0 as f64 / NANOS_PER_SECOND;
    let summary = format!(
        "{} {} – {}",
        app.strings.get("trim"),
        clock(seconds(range.start)),
        clock(seconds(range.end))
    );
    let mut controls = row![
        text(summary).size(CLOCK_SIZE).color(tokens::SECONDARY),
        control(
            app,
            Icon::Scissors,
            "trim-start",
            Message::Edit(Edit::TrimStart)
        ),
        control(
            app,
            Icon::Scissors,
            "trim-end",
            Message::Edit(Edit::TrimEnd)
        ),
    ]
    .spacing(CONTROL_SPACING)
    .align_y(Alignment::Center);
    if recording.edit.trim.is_some() {
        controls = controls.push(control(
            app,
            Icon::Undo,
            "trim-reset",
            Message::Edit(Edit::TrimReset),
        ));
    }
    controls.into()
}
