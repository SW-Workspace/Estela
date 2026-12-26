use iced::{
    mouse,
    widget::{column, container, image, mouse_area, responsive, row, stack, text},
    Alignment, Element, Length, Size,
};

use estela_engine::api;

use crate::{
    app::App,
    message::{Edit, Message, TimelineEdit},
    theme::tokens,
    views::{
        editor, export,
        recorder::{clock, error_view},
    },
    widgets::{camera_frame, icon::Icon, timeline},
    windows::recording_bar::control,
};

const PAGE_PADDING: u16 = 16;
const SECTION_SPACING: f32 = 12.0;
const CONTROL_SPACING: f32 = 8.0;
const STAGE_PADDING: u16 = 16;
const STAGE_RADIUS: f32 = 12.0;
const TITLE_SIZE: f32 = 16.0;
const CLOCK_SIZE: f32 = 14.0;
/// Touchpads report pixels; this many count as one wheel notch.
const PIXELS_PER_NOTCH: f32 = 40.0;

pub(crate) fn view(app: &App) -> Element<'_, Message> {
    let player = column![stage(app), transport(app),]
        .spacing(SECTION_SPACING)
        .width(Length::Fill);
    let body = row![player, editor::panel(app)]
        .spacing(SECTION_SPACING)
        .height(Length::Fill);
    let mut content = column![header(app), body, timeline::view(app)].spacing(SECTION_SPACING);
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
    let timeline = |edit| Message::Edit(Edit::Timeline(edit));
    let mut controls = row![
        control(app, Icon::Previous, "frame-back", Message::Step(-1)),
        control(app, play_icon, play_label, Message::Play),
        control(app, Icon::Next, "frame-next", Message::Step(1)),
        text(position).size(CLOCK_SIZE),
        control(app, Icon::Maximize, "fullscreen", Message::Fullscreen),
        control(app, Icon::Undo, "undo", timeline(TimelineEdit::Undo)),
        control(app, Icon::Redo, "redo", timeline(TimelineEdit::Redo)),
    ]
    .spacing(CONTROL_SPACING)
    .align_y(Alignment::Center);
    if app.editor.selected_zoom.is_some() {
        let remove = timeline(TimelineEdit::RemoveZoom);
        controls = controls.push(control(app, Icon::Trash, "remove-zoom", remove));
    }
    controls.wrap().vertical_spacing(CONTROL_SPACING).into()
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
    let layers = stack![frame, camera_frame::view(app, size)];
    let area = mouse_area(layers)
        .on_move(move |point| {
            Message::Edit(Edit::Pointer(iced::Point::new(
                point.x / size.width,
                point.y / size.height,
            )))
        })
        .on_press(Message::Edit(Edit::Press))
        .on_release(Message::Edit(Edit::Release))
        .on_exit(Message::Edit(Edit::Leave))
        .on_scroll(|delta| Message::Edit(Edit::Scroll(notches(delta))))
        .interaction(interaction);
    container(area).center(Length::Fill).into()
}

fn notches(delta: mouse::ScrollDelta) -> f32 {
    match delta {
        mouse::ScrollDelta::Lines { y, .. } => y,
        mouse::ScrollDelta::Pixels { y, .. } => y / PIXELS_PER_NOTCH,
    }
}
