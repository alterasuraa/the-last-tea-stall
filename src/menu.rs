// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::{
    app::AppExit,
    asset::RenderAssetUsages,
    audio::{AudioSink, AudioSinkPlayback, SpatialAudioSink},
    ecs::{hierarchy::ChildSpawnerCommands, system::NonSendMarker},
    image::{CompressedImageFormats, ImageSampler, ImageType},
    picking::hover::Hovered,
    prelude::*,
    ui::GlobalZIndex,
    ui_widgets::{Activate, Button},
    window::{MonitorSelection, PrimaryWindow, WindowMode},
    winit::WINIT_WINDOWS,
};

#[derive(Component, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Screen {
    #[default]
    Title,
    Riding,
    Paused,
}

#[derive(Clone, Copy)]
enum Action {
    Ride,
    Resume,
    Title,
    Quit,
}

#[derive(Resource, Default)]
pub(super) struct Menu {
    screen: Screen,
    pending: Option<Action>,
    pub(super) restart: bool,
}

pub(super) fn window_mode() -> WindowMode {
    if cfg!(debug_assertions) {
        WindowMode::Windowed
    } else {
        WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
    }
}

pub(super) fn set_window_icon(
    windows: Query<Entity, With<PrimaryWindow>>,
    mut done: Local<bool>,
    mut kept_icon: Local<Option<winit::window::Icon>>,
    _non_send_marker: NonSendMarker,
) {
    if *done {
        return;
    }
    let Ok(primary) = windows.single() else {
        return;
    };
    let image = match Image::from_buffer(
        include_bytes!("../assets/icon.png"),
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::default(),
    ) {
        Ok(image) => image,
        Err(err) => {
            warn!("Failed to decode embedded window icon PNG: {err}");
            *done = true;
            return;
        }
    };
    let (width, height) = (image.width(), image.height());
    let format = image.texture_descriptor.format;
    let Some(rgba) = image.data else {
        warn!("Decoded window icon has no pixel data ({width}x{height}, {format:?})");
        *done = true;
        return;
    };
    info!(
        "Decoded embedded window icon: {width}x{height}, {format:?}, {} bytes",
        rgba.len()
    );
    let icon = match winit::window::Icon::from_rgba(rgba, width, height) {
        Ok(icon) => icon,
        Err(err) => {
            warn!("Failed to build winit Icon from RGBA ({width}x{height}): {err}");
            *done = true;
            return;
        }
    };
    WINIT_WINDOWS.with_borrow(|winit_windows| {
        let Some(window) = winit_windows.get_window(primary) else {
            info!("Waiting for native winit window before applying icon");
            return;
        };
        window.set_window_icon(Some(icon.clone()));
        info!("Applied small window icon via winit::window::Window::set_window_icon");
        #[cfg(target_os = "windows")]
        {
            use winit::platform::windows::WindowExtWindows;
            window.set_taskbar_icon(Some(icon.clone()));
            info!("Applied Windows taskbar icon via WindowExtWindows::set_taskbar_icon");
        }
        // Keep the Icon alive so winit's RaiiIcon does not call DestroyIcon on the HICON
        // while Windows still references it for WM_SETICON.
        *kept_icon = Some(icon);
        *done = true;
    });
}

pub(super) fn riding(menu: Res<Menu>) -> bool {
    menu.screen == Screen::Riding
}

pub(super) fn setup(mut commands: Commands) {
    for (screen, title, shade, actions) in [
        (
            Screen::Title,
            "Last Tea Stall",
            0.92,
            &[
                ("Ride", Action::Ride),
                ("Quit", Action::Quit),
            ][..],
        ),
        (
            Screen::Paused,
            "Paused",
            0.70,
            &[
                ("Resume", Action::Resume),
                ("Replay", Action::Ride),
                ("Main Menu", Action::Title),
                ("Quit", Action::Quit),
            ][..],
        ),
    ] {
        commands
            .spawn((
                screen,
                GlobalZIndex(10),
                BackgroundColor(Color::srgba(0.025, 0.022, 0.027, shade)),
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: px(12),
                    display: if screen == Screen::Title {
                        Display::Flex
                    } else {
                        Display::None
                    },
                    ..default()
                },
            ))
            .with_children(|root| {
                root.spawn((
                    Text::new(title),
                    TextFont {
                        font_size: FontSize::Px(46.0),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.81, 0.53)),
                ));

                if screen == Screen::Title {
                    root.spawn((
                        Text::new("I  Ignition    Enter  Start engine    W  Throttle    S  Rear brake    Space  Front brake    S+Space  Combined\nA / D  Steer    Q / E  Indicators    H  High/low beam    F  Fog lights    B  Horn    C  Camera    Esc  Pause"),
                        TextColor(Color::srgb(0.81, 0.76, 0.69)),
                    ));
                }

                for &(label, action) in actions {
                    spawn_button(root, label, action);
                }
            });
    }
}

fn spawn_button(root: &mut ChildSpawnerCommands, label: &str, action: Action) {
    root.spawn((
        Button,
        Hovered::default(),
        Node {
            width: px(230),
            height: px(46),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.22, 0.09, 0.11)),
    ))
    .with_children(|button| {
        button.spawn((
            Text::new(label),
            TextColor(Color::srgb(1.0, 0.92, 0.79)),
        ));
    })
    .observe(move |_: On<Activate>, mut menu: ResMut<Menu>| {
        menu.pending = Some(action);
    });
}

pub(super) fn update(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<Menu>,
    mut overlays: Query<(&Screen, &mut Node)>,
    mut buttons: Query<(&Hovered, &mut BackgroundColor), With<Button>>,
    sinks: Query<AnyOf<(&AudioSink, &SpatialAudioSink)>>,
    mut exit: MessageWriter<AppExit>,
) {
    menu.restart = false;

    if keys.just_pressed(KeyCode::Escape) {
        menu.screen = match menu.screen {
            Screen::Riding => Screen::Paused,
            Screen::Paused => Screen::Riding,
            Screen::Title => Screen::Title,
        };
    }

    if let Some(action) = menu.pending.take() {
        match action {
            Action::Ride => {
                menu.screen = Screen::Riding;
                menu.restart = true;
            }
            Action::Resume => menu.screen = Screen::Riding,
            Action::Title => menu.screen = Screen::Title,
            Action::Quit => {
                exit.write(AppExit::Success);
            }
        }
    }

    for (screen, mut node) in &mut overlays {
        let display = if *screen == menu.screen {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }

    for (hovered, mut color) in &mut buttons {
        color.0 = if hovered.get() {
            Color::srgb(0.39, 0.17, 0.16)
        } else {
            Color::srgb(0.22, 0.09, 0.11)
        };
    }

    let paused = menu.screen != Screen::Riding;
    for (sink, spatial_sink) in &sinks {
        if let Some(sink) = sink {
            if paused && !sink.is_paused() {
                sink.pause();
            } else if !paused && sink.is_paused() {
                sink.play();
            }
        }
        if let Some(sink) = spatial_sink {
            if paused && !sink.is_paused() {
                sink.pause();
            } else if !paused && sink.is_paused() {
                sink.play();
            }
        }
    }
}