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
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    text::FontSource,
    ui::GlobalZIndex,
    ui_widgets::{Activate, Button},
    window::{MonitorSelection, PrimaryWindow, WindowMode},
    winit::WINIT_WINDOWS,
};

use super::{ride_fx::GearDisplay, stall::StallHint};

const TITLE_GOLD: Color = Color::srgb(0.918, 0.773, 0.541); // #EAC58A
const DIVIDER_GOLD: Color = Color::srgb(0.769, 0.608, 0.388);
const EYEBROW_COLOR: Color = Color::srgb(0.557, 0.525, 0.475);
const SUBTITLE_COLOR: Color = Color::srgb(0.612, 0.576, 0.525);
const BODY_IVORY: Color = Color::srgb(0.847, 0.808, 0.745);
const SECONDARY_IVORY: Color = Color::srgb(0.812, 0.776, 0.722);
const FOOTER_GREY: Color = Color::srgb(0.416, 0.396, 0.365);

const PRIMARY_BTN_BG: Color = Color::srgb(0.302, 0.153, 0.173); // #4D272C
const PRIMARY_BTN_BORDER: Color = Color::srgb(0.455, 0.263, 0.290); // #74434A
const KEYCAP_BG: Color = Color::srgb(0.094, 0.082, 0.086);
const KEYCAP_BORDER: Color = Color::srgb(0.227, 0.173, 0.180);

#[derive(Component, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Screen {
    #[default]
    Title,
    Controls,
    Credits,
    Riding,
    Paused,
}

#[derive(Component)]
pub(super) struct MenuBackdrop;

#[derive(Component, Clone, Copy)]
pub(super) struct MenuButton {
    screen: Screen,
    highlight: f32,
}

#[derive(Clone, Copy)]
enum Action {
    Ride,
    Controls,
    Credits,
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

struct MenuFonts {
    serif: FontSource,
    serif_italic: FontSource,
    sans: FontSource,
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
        *kept_icon = Some(icon);
        *done = true;
    });
}

pub(super) fn riding(menu: Res<Menu>) -> bool {
    menu.screen == Screen::Riding
}

fn dist_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len2 = ab.length_squared();
    if len2 <= 1e-6 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

fn build_menu_background() -> Image {
    const W: u32 = 1600;
    const H: u32 = 1000;
    let mut data = vec![0_u8; (W * H * 4) as usize];
    let aspect = W as f32 / H as f32;

    let tree_parts = [
        // Left tree trunk and Y-branches.
        (Vec2::new(0.115, 0.80), Vec2::new(0.118, 0.16), 0.017),
        (Vec2::new(0.117, 0.42), Vec2::new(0.020, 0.17), 0.013),
        (Vec2::new(0.117, 0.37), Vec2::new(0.240, 0.13), 0.013),
        // Right tree trunk and Y-branches.
        (Vec2::new(0.875, 0.77), Vec2::new(0.872, 0.16), 0.017),
        (Vec2::new(0.873, 0.39), Vec2::new(0.755, 0.19), 0.013),
        (Vec2::new(0.873, 0.43), Vec2::new(0.980, 0.15), 0.013),
    ];

    for py in 0..H {
        let y = (py as f32 + 0.5) / H as f32;
        for px in 0..W {
            let x = (px as f32 + 0.5) / W as f32;
            let p = Vec2::new(x * aspect, y);

            // Base near-black nighttime background.
            let mut rgb = Vec3::new(14.0, 16.0, 15.0) / 255.0;

            // Empty rural road narrowing toward a rounded horizon crest around y = 0.47.
            let horizon_y = 0.468 + 0.18 * (x - 0.5).powi(2);
            if y >= horizon_y {
                let t = ((y - 0.468) / 0.532).clamp(0.0, 1.0);
                let road_half_w = 0.068 + 0.335 * t.powf(0.92);
                let edge_dist = (x - 0.5).abs() - road_half_w;
                let road_mask = (1.0 - (edge_dist / 0.004).clamp(0.0, 1.0))
                    * ((y - horizon_y) / 0.012).clamp(0.0, 1.0);
                let road_col = Vec3::new(23.0, 24.0, 22.0) / 255.0;
                rgb = rgb.lerp(road_col, road_mask);

                // Subtle broken centerline markings.
                if y > 0.54 {
                    let stripe_w = 0.0018 + 0.0034 * ((y - 0.54) / 0.46);
                    let dash_phase = ((y - 0.54) * 11.5).fract();
                    if dash_phase < 0.58 {
                        let s_mask = 1.0 - (((x - 0.5).abs() - stripe_w) / 0.0015).clamp(0.0, 1.0);
                        let stripe_col = Vec3::new(66.0, 63.0, 58.0) / 255.0;
                        rgb = rgb.lerp(stripe_col, s_mask * road_mask * 0.85);
                    }
                }
            }

            // Dark tree silhouettes framing left and right edges.
            let mut tree_cov = 0.0_f32;
            for &(a, b, r) in &tree_parts {
                let d = dist_to_segment(
                    p,
                    Vec2::new(a.x * aspect, a.y),
                    Vec2::new(b.x * aspect, b.y),
                );
                let cov = 1.0 - ((d - r) / 0.003).clamp(0.0, 1.0);
                tree_cov = tree_cov.max(cov);
            }
            if tree_cov > 0.0 {
                let tree_col = Vec3::new(21.0, 28.0, 23.0) / 255.0;
                rgb = rgb.lerp(tree_col, tree_cov);
            }

            // Distant warm amber streetlamp (pole + arm + glowing head + soft radial glow).
            let pole_d = dist_to_segment(
                p,
                Vec2::new(0.635 * aspect, 0.445),
                Vec2::new(0.635 * aspect, 0.605),
            );
            let arm_d = dist_to_segment(
                p,
                Vec2::new(0.578 * aspect, 0.445),
                Vec2::new(0.635 * aspect, 0.445),
            );
            let lamp_struct = 1.0 - ((pole_d.min(arm_d) - 0.0028) / 0.002).clamp(0.0, 1.0);
            if lamp_struct > 0.0 {
                rgb = rgb.lerp(Vec3::new(40.0, 38.0, 34.0) / 255.0, lamp_struct);
            }

            // Glowing amber lamp tip.
            let bulb_d = dist_to_segment(
                p,
                Vec2::new(0.577 * aspect, 0.446),
                Vec2::new(0.597 * aspect, 0.446),
            );
            let bulb_cov = 1.0 - ((bulb_d - 0.0036) / 0.002).clamp(0.0, 1.0);
            if bulb_cov > 0.0 {
                rgb = rgb.lerp(Vec3::new(235.0, 174.0, 92.0) / 255.0, bulb_cov);
            }

            // Soft localized amber light around the streetlamp.
            let glow_center = Vec2::new(0.596 * aspect, 0.460);
            let gd = p.distance(glow_center);
            let glow = (-gd * gd * 28.0).exp() * 0.24 + (-gd * gd * 8.0).exp() * 0.07;
            rgb += Vec3::new(0.86, 0.56, 0.22) * glow;

            let idx = ((py * W + px) * 4) as usize;
            data[idx] = (rgb.x.clamp(0.0, 1.0) * 255.0).round() as u8;
            data[idx + 1] = (rgb.y.clamp(0.0, 1.0) * 255.0).round() as u8;
            data[idx + 2] = (rgb.z.clamp(0.0, 1.0) * 255.0).round() as u8;
            data[idx + 3] = 255;
        }
    }

    Image::new(
        Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

pub(super) fn setup(
    mut commands: Commands,
    mut fonts: ResMut<Assets<Font>>,
    mut images: ResMut<Assets<Image>>,
) {
    let menu_fonts = MenuFonts {
        serif: FontSource::Handle(fonts.add(Font::from_bytes(
            include_bytes!("../assets/fonts/LibreBaskerville-Regular.ttf").to_vec(),
        ))),
        serif_italic: FontSource::Handle(fonts.add(Font::from_bytes(
            include_bytes!("../assets/fonts/LibreBaskerville-Italic.ttf").to_vec(),
        ))),
        sans: FontSource::Handle(fonts.add(Font::from_bytes(
            include_bytes!("../assets/fonts/DMSans-Regular.ttf").to_vec(),
        ))),
    };

    let backdrop = images.add(build_menu_background());
    commands.spawn((
        MenuBackdrop,
        GlobalZIndex(9),
        ImageNode::new(backdrop),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            display: Display::Flex,
            ..default()
        },
    ));

    spawn_title_screen(&mut commands, &menu_fonts);
    spawn_controls_screen(&mut commands, &menu_fonts);
    spawn_credits_screen(&mut commands, &menu_fonts);
    spawn_paused_screen(&mut commands, &menu_fonts);
}

fn spawn_overlay(
    commands: &mut Commands,
    screen: Screen,
    bg_color: Color,
    visible: bool,
    build: impl FnOnce(&mut ChildSpawnerCommands),
) {
    commands
        .spawn((
            screen,
            GlobalZIndex(10),
            BackgroundColor(bg_color),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(28)),
                display: if visible {
                    Display::Flex
                } else {
                    Display::None
                },
                ..default()
            },
        ))
        .with_children(build);
}

fn spawn_title_screen(commands: &mut Commands, fonts: &MenuFonts) {
    spawn_overlay(commands, Screen::Title, Color::NONE, true, |root| {
        // Eyebrow (~8-12%)
        root.spawn((
            Text::new("A   M I D N I G H T   R I D E"),
            TextFont {
                font: fonts.sans.clone(),
                font_size: FontSize::Px(14.0),
                ..default()
            },
            TextColor(EYEBROW_COLOR),
            Node {
                margin: UiRect::bottom(px(16)),
                ..default()
            },
        ));

        // Two-line serif title (~14-33%)
        root.spawn((
            Text::new("The Last\nTea Stall"),
            TextFont {
                font: fonts.serif.clone(),
                font_size: FontSize::Px(64.0),
                ..default()
            },
            TextColor(TITLE_GOLD),
            TextLayout::justify(Justify::Center),
            Node {
                margin: UiRect::bottom(px(20)),
                ..default()
            },
        ));

        // Thin muted-gold divider (~37%)
        root.spawn((
            BackgroundColor(DIVIDER_GOLD),
            Node {
                width: px(106),
                height: px(1.5),
                margin: UiRect::bottom(px(20)),
                ..default()
            },
        ));

        // Italic subtitle (~42%)
        root.spawn((
            Text::new("Somewhere in South India."),
            TextFont {
                font: fonts.serif_italic.clone(),
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(SUBTITLE_COLOR),
            Node {
                margin: UiRect::bottom(px(40)),
                ..default()
            },
        ));

        // Primary action (~52-60%) + secondary actions (~64-84%) with consistent dimensions.
        root.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(10),
            ..default()
        })
        .with_children(|nav| {
            spawn_menu_button(nav, fonts, Screen::Title, "R I D E", Action::Ride);
            spawn_menu_button(nav, fonts, Screen::Title, "Controls", Action::Controls);
            spawn_menu_button(nav, fonts, Screen::Title, "Credits", Action::Credits);
            spawn_menu_button(nav, fonts, Screen::Title, "Quit", Action::Quit);
        });

        // Subtle footer corners
        root.spawn((
            Text::new("ALPHA"),
            TextFont {
                font: fonts.sans.clone(),
                font_size: FontSize::Px(13.0),
                ..default()
            },
            TextColor(FOOTER_GREY),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(20),
                left: px(28),
                ..default()
            },
        ));
        root.spawn((
            Text::new("alterasuraa"),
            TextFont {
                font: fonts.sans.clone(),
                font_size: FontSize::Px(13.0),
                ..default()
            },
            TextColor(FOOTER_GREY),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(20),
                right: px(28),
                ..default()
            },
        ));
    });
}

fn spawn_paused_screen(commands: &mut Commands, fonts: &MenuFonts) {
    spawn_overlay(
        commands,
        Screen::Paused,
        Color::srgba(0.020, 0.018, 0.022, 0.76),
        false,
        |root| {
            root.spawn((
                Text::new("Paused"),
                TextFont {
                    font: fonts.serif.clone(),
                    font_size: FontSize::Px(42.0),
                    ..default()
                },
                TextColor(TITLE_GOLD),
                Node {
                    margin: UiRect::bottom(px(28)),
                    ..default()
                },
            ));
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(10),
                ..default()
            })
            .with_children(|nav| {
                spawn_menu_button(nav, fonts, Screen::Paused, "R E S U M E", Action::Resume);
                spawn_menu_button(nav, fonts, Screen::Paused, "Replay", Action::Ride);
                spawn_menu_button(nav, fonts, Screen::Paused, "Main Menu", Action::Title);
                spawn_menu_button(nav, fonts, Screen::Paused, "Quit", Action::Quit);
            });
        },
    );
}

fn spawn_controls_screen(commands: &mut Commands, fonts: &MenuFonts) {
    spawn_overlay(
        commands,
        Screen::Controls,
        Color::srgba(0.035, 0.035, 0.033, 0.72),
        false,
        |root| {
            root.spawn((
                Text::new("Controls"),
                TextFont {
                    font: fonts.serif.clone(),
                    font_size: FontSize::Px(38.0),
                    ..default()
                },
                TextColor(TITLE_GOLD),
                Node {
                    margin: UiRect::bottom(px(10)),
                    ..default()
                },
            ));
            root.spawn((
                BackgroundColor(DIVIDER_GOLD),
                Node {
                    width: px(72),
                    height: px(1.5),
                    margin: UiRect::bottom(px(24)),
                    ..default()
                },
            ));

            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(44),
                row_gap: px(20),
                max_width: px(780),
                margin: UiRect::bottom(px(26)),
                ..default()
            })
            .with_children(|grid| {
                spawn_control_section(
                    grid,
                    fonts,
                    "Motorcycle",
                    &[
                        ("I", "Ignition"),
                        ("Enter", "Start engine"),
                        ("W", "Throttle"),
                        ("A / D", "Steer"),
                        ("S", "Rear brake"),
                        ("Space", "Front brake"),
                        ("S + Space", "Combined brake"),
                    ],
                );
                grid.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(20),
                    ..default()
                })
                .with_children(|right_col| {
                    spawn_control_section(
                        right_col,
                        fonts,
                        "Electrical",
                        &[
                            ("H", "High / low beam"),
                            ("F", "Fog lights"),
                            ("Q / E", "Indicators"),
                            ("B", "Horn"),
                        ],
                    );
                    spawn_control_section(
                        right_col,
                        fonts,
                        "General",
                        &[
                            ("C", "Camera"),
                            ("Esc", "Pause / back"),
                            ("R", "Replay (while riding)"),
                        ],
                    );
                });
            });

            spawn_menu_button(root, fonts, Screen::Controls, "Back", Action::Title);
        },
    );
}

fn spawn_control_section(
    parent: &mut ChildSpawnerCommands,
    fonts: &MenuFonts,
    heading: &str,
    bindings: &[(&str, &str)],
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            min_width: px(290),
            ..default()
        })
        .with_children(|section| {
            section.spawn((
                Text::new(heading),
                TextFont {
                    font: fonts.serif.clone(),
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(TITLE_GOLD),
                Node {
                    margin: UiRect::bottom(px(4)),
                    ..default()
                },
            ));
            for &(key, label) in bindings {
                section
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(14),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            BackgroundColor(KEYCAP_BG),
                            BorderColor::all(KEYCAP_BORDER),
                            Node {
                                width: px(102),
                                height: px(27),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(4)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                        ))
                        .with_children(|badge| {
                            badge.spawn((
                                Text::new(key),
                                TextFont {
                                    font: fonts.sans.clone(),
                                    font_size: FontSize::Px(13.0),
                                    ..default()
                                },
                                TextColor(TITLE_GOLD),
                            ));
                        });
                        row.spawn((
                            Text::new(label),
                            TextFont {
                                font: fonts.sans.clone(),
                                font_size: FontSize::Px(15.0),
                                ..default()
                            },
                            TextColor(BODY_IVORY),
                        ));
                    });
            }
        });
}

fn spawn_credits_screen(commands: &mut Commands, fonts: &MenuFonts) {
    spawn_overlay(
        commands,
        Screen::Credits,
        Color::srgba(0.035, 0.035, 0.033, 0.72),
        false,
        |root| {
            root.spawn((
                Text::new("Credits"),
                TextFont {
                    font: fonts.serif.clone(),
                    font_size: FontSize::Px(38.0),
                    ..default()
                },
                TextColor(TITLE_GOLD),
                Node {
                    margin: UiRect::bottom(px(10)),
                    ..default()
                },
            ));
            root.spawn((
                BackgroundColor(DIVIDER_GOLD),
                Node {
                    width: px(72),
                    height: px(1.5),
                    margin: UiRect::bottom(px(24)),
                    ..default()
                },
            ));

            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(14),
                max_width: px(640),
                margin: UiRect::bottom(px(28)),
                ..default()
            })
            .with_children(|body| {
                for &(heading, detail, color) in &[
                    ("The Last Tea Stall", "Developed by alterasuraa", BODY_IVORY),
                    (
                        "Technology",
                        "Built with Rust, Bevy 0.20.1, winit, rand, and winresource",
                        BODY_IVORY,
                    ),
                    (
                        "Source License",
                        "GNU General Public License v3.0 only (GPL-3.0-only)",
                        SUBTITLE_COLOR,
                    ),
                    (
                        "Typography (SIL OFL 1.1)",
                        "Libre Baskerville (The Libre Baskerville Project Authors) and DM Sans (The DM Sans Project Authors)",
                        BODY_IVORY,
                    ),
                    (
                        "Environmental Audio (CC0 1.0 Universal)",
                        "Freesound recordings by Defelozedd94, Sadiquecat, clif_creates, and SpinOpel",
                        BODY_IVORY,
                    ),
                    (
                        "Procedural & Project Assets",
                        "All 3D meshes, materials, and engine/rain WAV audio generated in Rust; application icon generated with ChatGPT",
                        SUBTITLE_COLOR,
                    ),
                ] {
                    body.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(3),
                        ..default()
                    })
                    .with_children(|entry| {
                        entry.spawn((
                            Text::new(heading),
                            TextFont {
                                font: fonts.serif.clone(),
                                font_size: FontSize::Px(15.0),
                                ..default()
                            },
                            TextColor(TITLE_GOLD),
                        ));
                        entry.spawn((
                            Text::new(detail),
                            TextFont {
                                font: fonts.sans.clone(),
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(color),
                            TextLayout::justify(Justify::Center),
                        ));
                    });
                }
            });

            spawn_menu_button(root, fonts, Screen::Credits, "Back", Action::Title);
        },
    );
}

fn spawn_menu_button(
    root: &mut ChildSpawnerCommands,
    fonts: &MenuFonts,
    screen: Screen,
    label: &str,
    action: Action,
) {
    root.spawn((
        Button,
        MenuButton {
            screen,
            highlight: 0.0,
        },
        Hovered::default(),
        BackgroundColor(PRIMARY_BTN_BG.with_alpha(0.0)),
        BorderColor::all(PRIMARY_BTN_BORDER.with_alpha(0.0)),
        Node {
            width: px(330),
            height: px(46),
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(6)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
    ))
    .with_children(|button| {
        button.spawn((
            Text::new(label),
            TextFont {
                font: fonts.sans.clone(),
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(SECONDARY_IVORY),
        ));
    })
    .observe(move |_: On<Activate>, mut menu: ResMut<Menu>| {
        menu.pending = Some(action);
    });
}

pub(super) fn update(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<Menu>,
    mut overlays: Query<(&Screen, &mut Node)>,
    mut backdrop: Query<&mut Node, (With<MenuBackdrop>, Without<Screen>)>,
    mut hud: Query<
        &mut Node,
        (
            Or<(With<GearDisplay>, With<StallHint>)>,
            Without<Screen>,
            Without<MenuBackdrop>,
        ),
    >,
    mut menu_buttons: Query<(
        &mut MenuButton,
        &Hovered,
        Has<bevy::ui::Pressed>,
        &mut BackgroundColor,
        &mut BorderColor,
        &Children,
    )>,
    mut text_colors: Query<&mut TextColor>,
    sinks: Query<AnyOf<(&AudioSink, &SpatialAudioSink)>>,
    mut exit: MessageWriter<AppExit>,
) {
    menu.restart = false;

    if keys.just_pressed(KeyCode::Escape) {
        menu.screen = match menu.screen {
            Screen::Riding => Screen::Paused,
            Screen::Paused => Screen::Riding,
            Screen::Controls | Screen::Credits => Screen::Title,
            Screen::Title => Screen::Title,
        };
    }

    if let Some(action) = menu.pending.take() {
        match action {
            Action::Ride => {
                menu.screen = Screen::Riding;
                menu.restart = true;
            }
            Action::Controls => menu.screen = Screen::Controls,
            Action::Credits => menu.screen = Screen::Credits,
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

    let show_backdrop = matches!(
        menu.screen,
        Screen::Title | Screen::Controls | Screen::Credits
    );
    let backdrop_display = if show_backdrop {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut backdrop {
        if node.display != backdrop_display {
            node.display = backdrop_display;
        }
    }

    let hud_display = if menu.screen == Screen::Riding {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut hud {
        if node.display != hud_display {
            node.display = hud_display;
        }
    }

    let dt = time.delta_secs().min(0.05);
    let step = (dt / 0.15).max(0.02);

    for (mut btn, hovered, pressed, mut bg, mut border, children) in &mut menu_buttons {
        let active = btn.screen == menu.screen && (hovered.get() || pressed);
        let target = if active { 1.0 } else { 0.0 };
        btn.highlight = if btn.highlight < target {
            (btn.highlight + step).min(target)
        } else {
            (btn.highlight - step).max(target)
        };
        let a = btn.highlight;
        bg.0 = PRIMARY_BTN_BG.with_alpha(a);
        *border = BorderColor::all(PRIMARY_BTN_BORDER.with_alpha(a));
        let text_col = SECONDARY_IVORY.mix(&Color::srgb(0.95, 0.89, 0.80), a);
        for child in children.iter() {
            if let Ok(mut tc) = text_colors.get_mut(child) {
                tc.0 = text_col;
            }
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_screens_spawn_once_and_hide_hud_outside_riding() {
        let mut world = World::new();
        world.insert_resource(Menu::default());
        world.insert_resource(Time::<()>::default());
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.init_resource::<Messages<AppExit>>();
        world.insert_resource(Assets::<Font>::default());
        world.insert_resource(Assets::<Image>::default());

        let mut setup_sched = Schedule::default();
        setup_sched.add_systems(setup);
        setup_sched.run(&mut world);

        assert_eq!(world.query::<&Screen>().iter(&world).count(), 4);
        assert_eq!(world.query::<&MenuBackdrop>().iter(&world).count(), 1);

        let gear = world.spawn((GearDisplay, Node::default())).id();
        let hint = world.spawn((StallHint, Node::default())).id();

        let mut update_sched = Schedule::default();
        update_sched.add_systems(update);
        update_sched
            .initialize(&mut world)
            .expect("menu::update must initialize without query conflicts");

        // Title screen: HUD hidden, backdrop visible.
        update_sched.run(&mut world);
        assert_eq!(world.get::<Node>(gear).unwrap().display, Display::None);
        assert_eq!(world.get::<Node>(hint).unwrap().display, Display::None);
        let bd = world
            .query_filtered::<&Node, With<MenuBackdrop>>()
            .single(&world)
            .unwrap();
        assert_eq!(bd.display, Display::Flex);

        // Controls screen -> Esc returns to Title, HUD stays hidden.
        world.resource_mut::<Menu>().pending = Some(Action::Controls);
        update_sched.run(&mut world);
        assert_eq!(world.resource::<Menu>().screen, Screen::Controls);
        assert_eq!(world.get::<Node>(gear).unwrap().display, Display::None);

        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        update_sched.run(&mut world);
        assert_eq!(world.resource::<Menu>().screen, Screen::Title);
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::Escape);

        // Credits screen -> Back returns to Title.
        world.resource_mut::<Menu>().pending = Some(Action::Credits);
        update_sched.run(&mut world);
        assert_eq!(world.resource::<Menu>().screen, Screen::Credits);
        world.resource_mut::<Menu>().pending = Some(Action::Title);
        update_sched.run(&mut world);
        assert_eq!(world.resource::<Menu>().screen, Screen::Title);

        // Enter Ride: HUD becomes visible, backdrop hides, restart triggers.
        world.resource_mut::<Menu>().pending = Some(Action::Ride);
        update_sched.run(&mut world);
        assert_eq!(world.resource::<Menu>().screen, Screen::Riding);
        assert!(world.resource::<Menu>().restart);
        assert_eq!(world.get::<Node>(gear).unwrap().display, Display::Flex);
        assert_eq!(world.get::<Node>(hint).unwrap().display, Display::Flex);
        let bd = world
            .query_filtered::<&Node, With<MenuBackdrop>>()
            .single(&world)
            .unwrap();
        assert_eq!(bd.display, Display::None);

        // Pause hides HUD; Esc resumes and restores HUD.
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        update_sched.run(&mut world);
        assert_eq!(world.resource::<Menu>().screen, Screen::Paused);
        assert_eq!(world.get::<Node>(gear).unwrap().display, Display::None);
        update_sched.run(&mut world);
        assert_eq!(world.resource::<Menu>().screen, Screen::Riding);
        assert_eq!(world.get::<Node>(gear).unwrap().display, Display::Flex);
    }

    #[test]
    fn menu_buttons_highlight_only_when_hovered_or_pressed_and_clear_on_leave() {
        let mut world = World::new();
        world.insert_resource(Menu::default());
        world.insert_resource(Time::<()>::default());
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.init_resource::<Messages<AppExit>>();
        world.insert_resource(Assets::<Font>::default());
        world.insert_resource(Assets::<Image>::default());

        let mut setup_sched = Schedule::default();
        setup_sched.add_systems(setup);
        setup_sched.run(&mut world);

        let mut update_sched = Schedule::default();
        update_sched.add_systems(update);
        update_sched.initialize(&mut world).unwrap();

        let title_buttons: Vec<Entity> = world
            .query::<(Entity, &MenuButton)>()
            .iter(&world)
            .filter(|(_, b)| b.screen == Screen::Title)
            .map(|(e, _)| e)
            .collect();
        assert_eq!(title_buttons.len(), 4);
        let ride_btn = title_buttons[0];
        let controls_btn = title_buttons[1];

        // Initially all buttons are transparent (no default Ride highlight).
        update_sched.run(&mut world);
        for &btn in &title_buttons {
            assert_eq!(world.get::<BackgroundColor>(btn).unwrap().0.alpha(), 0.0);
        }

        // Hover Controls: only Controls highlights.
        world.entity_mut(controls_btn).insert(Hovered(true));
        for _ in 0..5 {
            world
                .resource_mut::<Time<()>>()
                .advance_by(std::time::Duration::from_secs_f32(0.05));
            update_sched.run(&mut world);
        }
        assert_eq!(
            world.get::<BackgroundColor>(controls_btn).unwrap().0.alpha(),
            1.0
        );
        assert_eq!(
            world.get::<BackgroundColor>(ride_btn).unwrap().0.alpha(),
            0.0
        );

        // Leave all options: every button returns to transparent.
        world.entity_mut(controls_btn).insert(Hovered(false));
        for _ in 0..5 {
            world
                .resource_mut::<Time<()>>()
                .advance_by(std::time::Duration::from_secs_f32(0.05));
            update_sched.run(&mut world);
        }
        for &btn in &title_buttons {
            assert_eq!(world.get::<BackgroundColor>(btn).unwrap().0.alpha(), 0.0);
        }

        // Pressed state highlights Ride.
        world.entity_mut(ride_btn).insert(bevy::ui::Pressed);
        for _ in 0..5 {
            world
                .resource_mut::<Time<()>>()
                .advance_by(std::time::Duration::from_secs_f32(0.05));
            update_sched.run(&mut world);
        }
        assert_eq!(
            world.get::<BackgroundColor>(ride_btn).unwrap().0.alpha(),
            1.0
        );
    }
}
