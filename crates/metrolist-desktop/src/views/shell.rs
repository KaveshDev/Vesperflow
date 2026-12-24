use iced::widget::{
    Column, Row, Space, button, column, container, mouse_area, row, scrollable, slider, stack,
    text, text_input, tooltip,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use metrolist_innertube::models::YTItem;
use metrolist_settings::keys::REDUCE_MOTION;
use metrolist_settings::{RepeatMode, SliderStyle};

use crate::icons::{Icon, render_icon};
use crate::state::{
    DesktopAppState, Message, ModalOverlay, NavDestination, RightPanelMode, SettingsPageId,
    browse_destination,
};
use crate::theme::{
    MetroColors, connected_pill_btn, danger_btn, ghost_btn, mix_color, surface_container_style,
    surface_radius_style, thin_scrollable_style, ui_font_weight,
};
use crate::views::{
    history_stats, home_explore, integrations_modals, library, player_fullscreen, settings,
};
use crate::widgets::{
    SeekSliderWidget, cover_art_widget, format_duration_ms, loading_spinner, seek_slider,
    smooth_cubic_out,
};

pub fn view_main_window<'a>(state: &'a DesktopAppState) -> Element<'a, Message> {
    let c = MetroColors::from(&state.active_scheme);

    if state.fullscreen_player {
        let content = player_fullscreen::view_fullscreen_player(state, &c);
        let reduce_motion = state.ctrl.settings.get_bool(REDUCE_MOTION, false);
        let t = if reduce_motion {
            1.0
        } else {
            smooth_cubic_out(state.fullscreen_anim)
        };
        let faded: Element<'a, Message> = if t < 0.999 {
            let veil_bg = Color {
                a: (1.0 - t) * 0.85,
                ..c.surface_container_low
            };
            stack![
                content,
                container(Space::new())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(veil_bg)),
                        ..Default::default()
                    }),
            ]
            .into()
        } else {
            content
        };
        return wrap_with_modals_and_toast(state, &c, faded);
    }

    let top_bar = view_caption_top_bar(state, &c);
    let sidebar = view_sidebar(state, &c);
    let main_page = view_active_page(state, &c);

    let panel_w = (340.0 * state.right_panel_anim).round();
    let body_content: Element<'a, Message> = if panel_w >= 4.0 {
        let sheet = match state.right_panel {
            RightPanelMode::Lyrics => player_fullscreen::view_lyrics_side_sheet(state, &c),
            RightPanelMode::Queue | RightPanelMode::Closed => {
                player_fullscreen::view_queue_side_sheet(state, &c)
            }
        };
        row![
            container(main_page)
                .width(Length::Fill)
                .height(Length::Fill),
            container(sheet)
                .width(Length::Fixed(panel_w))
                .height(Length::Fill)
                .clip(true),
        ]
        .height(Length::Fill)
        .into()
    } else {
        main_page
    };

    let center_area: Element<'a, Message> = row![
        sidebar,
        container(body_content)
            .width(Length::Fill)
            .height(Length::Fill),
    ]
    .height(Length::Fill)
    .into();

    let player_bar = view_bottom_player_bar(state, &c);

    let outer_bg = c.surface_container_low;
    let root = container(column![top_bar, center_area, player_bar].height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(surface_container_style(outer_bg, 0.0));

    wrap_with_modals_and_toast(state, &c, root.into())
}

fn wrap_with_modals_and_toast<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
    base: Element<'a, Message>,
) -> Element<'a, Message> {
    let mut layers: Vec<Element<'a, Message>> = vec![base];

    let reduce_motion = state.ctrl.settings.get_bool(REDUCE_MOTION, false);
    let search_t = if reduce_motion {
        if state.search_overlay_open { 1.0 } else { 0.0 }
    } else {
        smooth_cubic_out(state.search_expand_anim)
    };
    if (state.search_overlay_open || search_t > 0.02)
        && state.modal == ModalOverlay::None
        && !state.fullscreen_player
        && let Some(overlay) = view_floating_search_overlay(
            state,
            c,
            if state.search_overlay_open {
                search_t.max(0.14)
            } else {
                search_t
            },
        )
    {
        let dismiss_backdrop = mouse_area(
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(surface_container_style(
                    Color::from_rgba(0.0, 0.0, 0.0, 0.44 * search_t),
                    0.0,
                )),
        )
        .on_press(Message::SetSearchOverlay(false));
        layers.push(stack![dismiss_backdrop, overlay].into());
    }

    if state.account_menu_open && state.modal == ModalOverlay::None {
        let dismiss_backdrop = mouse_area(
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .on_press(Message::CloseAccountMenu);
        let menu = view_account_popup_menu(state, c);
        layers.push(stack![dismiss_backdrop, menu].into());
    }

    if state.more_menu_open && state.modal == ModalOverlay::None {
        let dismiss_backdrop = mouse_area(
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .on_press(Message::SetMoreMenuOpen(false));
        let menu = view_more_tools_popup_menu(state, c);
        layers.push(stack![dismiss_backdrop, menu].into());
    }

    if state.modal != ModalOverlay::None {
        let modal_el = match &state.modal {
            ModalOverlay::Settings(page) => settings::view_settings_overlay(state, c, *page),
            ModalOverlay::Equalizer => integrations_modals::view_equalizer_modal(state, c),
            ModalOverlay::SleepTimer => integrations_modals::view_sleep_timer_modal(state, c),
            ModalOverlay::TempoPitch => integrations_modals::view_tempo_pitch_modal(state, c),
            ModalOverlay::Recognition => integrations_modals::view_recognition_modal(state, c),
            ModalOverlay::DeviceConnect => integrations_modals::view_device_connect_modal(state, c),
            ModalOverlay::CastPicker => integrations_modals::view_cast_picker_modal(state, c),
            ModalOverlay::ShortcutsHelp => integrations_modals::view_shortcuts_modal(state, c),
            ModalOverlay::LogsViewer => integrations_modals::view_logs_modal(state, c),
            ModalOverlay::CrashRecovery => integrations_modals::view_crash_modal(state, c),
            ModalOverlay::Onboarding => super::onboarding::view_onboarding(state, c),
            ModalOverlay::MetadataEditor {
                original_title,
                original_artist,
                ..
            } => integrations_modals::view_metadata_editor_modal(
                state,
                c,
                original_title,
                original_artist,
            ),
            ModalOverlay::AddToPlaylist(song) => {
                integrations_modals::view_add_to_playlist_modal(state, c, song.as_ref())
            }
            ModalOverlay::CreatePlaylist => {
                integrations_modals::view_create_playlist_modal(state, c)
            }
            ModalOverlay::None => Space::new().into(),
        };

        let reduce_motion = state.ctrl.settings.get_bool(REDUCE_MOTION, false);
        let m_t = if reduce_motion {
            1.0
        } else {
            smooth_cubic_out(state.modal_anim)
        };
        let rise_px = (1.0 - m_t) * 18.0;
        let scrim = mouse_area(
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(surface_container_style(
                    Color::from_rgba(0.0, 0.0, 0.0, 0.54 * m_t),
                    0.0,
                )),
        )
        .on_press(Message::CloseModal);

        let centered = container(modal_el)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .padding(Padding {
                top: 24.0 + rise_px,
                right: 24.0,
                bottom: (24.0 - rise_px).max(6.0),
                left: 24.0,
            });

        layers.push(stack![scrim, centered].into());
    }

    if state.drop_overlay_active {
        let drop_scrim = container(
            container(
                column![
                    render_icon(Icon::Folder, 32.0, c.primary),
                    text("Drop Local Audio or YouTube Music Links")
                        .size(16)
                        .color(c.on_surface),
                    text("MP3, FLAC, OGG, M4A, WAV, or music.youtube.com URL / .url file")
                        .size(12)
                        .color(c.on_surface_variant),
                ]
                .spacing(8)
                .align_x(Alignment::Center)
                .padding([24, 32]),
            )
            .style({
                let mc = c.clone();
                move |_| container::Style {
                    background: Some(Background::Color(Color {
                        a: 0.94,
                        ..mc.surface_container_high
                    })),
                    border: Border {
                        color: mc.primary,
                        width: 2.0,
                        radius: 18.0.into(),
                    },
                    ..Default::default()
                }
            }),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(|_| container::Style {
            background: Some(Background::Color(Color {
                a: 0.45,
                r: 0.0,
                g: 0.0,
                b: 0.0,
            })),
            ..Default::default()
        });
        layers.push(drop_scrim.into());
    }

    if let Some((msg, _)) = &state.toast_message {
        let alpha = state.toast_anim.clamp(0.05, 1.0);
        let slide_y = (1.0 - alpha) * 14.0;
        let toast_bg = Color {
            a: alpha * 0.96,
            ..c.surface_container_highest
        };
        let toast_fg = Color {
            a: alpha,
            ..c.on_surface
        };
        let toast_muted = Color {
            a: alpha,
            ..c.on_surface_variant
        };
        let toast_border = Color {
            a: alpha * 0.85,
            ..c.outline_variant
        };
        let toast_card = container(
            row![
                text(msg).size(13).color(toast_fg),
                Space::new().width(Length::Fixed(10.0)),
                button(render_icon(Icon::Close, 16.0, toast_muted))
                    .padding(4)
                    .style(ghost_btn(c.clone(), 8.0))
                    .on_press(Message::DismissToast),
            ]
            .align_y(Alignment::Center)
            .padding([10, 16]),
        )
        .max_width(640.0)
        .style(move |_| container::Style {
            background: Some(Background::Color(toast_bg)),
            border: Border {
                color: toast_border,
                width: 1.0,
                radius: 14.0.into(),
            },
            ..Default::default()
        });

        let anchored = container(toast_card)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(iced::Bottom)
            .padding(Padding {
                top: 0.0,
                right: 24.0,
                bottom: 124.0 - slide_y,
                left: 24.0,
            });
        layers.push(anchored.into());
    }

    stack(layers)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_caption_top_bar<'a>(state: &'a DesktopAppState, c: &MetroColors) -> Element<'a, Message> {
    let custom_frame = !state.ctrl.settings.enable_system_window_frame() && !state.main_fullscreen;

    let nav_arrows = row![
        button(render_icon(
            Icon::Back,
            18.0,
            if state.back_stack.is_empty() {
                Color {
                    a: 0.40,
                    ..c.on_surface_variant
                }
            } else {
                c.on_surface
            },
        ))
        .padding([6, 8])
        .style(ghost_btn(c.clone(), 16.0))
        .on_press_maybe((!state.back_stack.is_empty()).then_some(Message::NavigateBack)),
        button(render_icon(
            Icon::Forward,
            18.0,
            if state.forward_stack.is_empty() {
                Color {
                    a: 0.40,
                    ..c.on_surface_variant
                }
            } else {
                c.on_surface
            },
        ))
        .padding([6, 8])
        .style(ghost_btn(c.clone(), 16.0))
        .on_press_maybe((!state.forward_stack.is_empty()).then_some(Message::NavigateForward)),
        button(render_icon(Icon::Refresh, 17.0, c.on_surface))
            .padding([6, 8])
            .style(ghost_btn(c.clone(), 16.0))
            .on_press(Message::RefreshCurrent),
    ]
    .spacing(4)
    .align_y(Alignment::Center);

    let search_pill_bg = mix_color(c.surface_container_low, c.surface_container_highest, 0.42);
    let badge_bg = mix_color(search_pill_bg, c.on_surface, 0.08);

    let search_box = mouse_area(
        button(
            row![
                render_icon(Icon::Search, 18.0, c.primary),
                Space::new().width(Length::Fixed(10.0)),
                text(if state.search_query.is_empty() {
                    "Search music..."
                } else {
                    state.search_query.as_str()
                })
                .size(14)
                .font(ui_font_weight(iced::font::Weight::Medium))
                .wrapping(text::Wrapping::None)
                .color(if state.search_query.is_empty() {
                    c.on_surface_variant
                } else {
                    c.on_surface
                })
                .width(Length::Fill),
                container(
                    text("Ctrl+K")
                        .size(11)
                        .font(ui_font_weight(iced::font::Weight::Medium))
                        .color(c.on_surface_variant)
                )
                .padding([3, 8])
                .style(surface_container_style(badge_bg, 7.0)),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fixed(460.0))
        .height(Length::Fixed(38.0))
        .padding([0, 14])
        .style(connected_pill_btn(
            search_pill_bg,
            c.on_surface,
            19.0.into(),
        ))
        .on_press(Message::SetSearchOverlay(true)),
    )
    .interaction(iced::mouse::Interaction::Pointer);

    let drag_left_spacer = mouse_area(Space::new().width(Length::Fill).height(Length::Fixed(38.0)))
        .on_press(Message::DragMainWindow)
        .on_double_click(Message::ToggleMaximizeMainWindow);

    let drag_right_spacer =
        mouse_area(Space::new().width(Length::Fill).height(Length::Fixed(38.0)))
            .on_press(Message::DragMainWindow)
            .on_double_click(Message::ToggleMaximizeMainWindow);

    let initial = state
        .account_info
        .as_ref()
        .and_then(|a| a.name.trim().chars().next())
        .map(|ch| ch.to_uppercase().to_string())
        .unwrap_or_else(|| "M".into());

    let avatar_bg = mix_color(c.surface_container_highest, c.secondary_container, 0.50);
    let avatar_fg = c.on_surface;
    let mut actions = Row::new().spacing(4).align_y(Alignment::Center);
    actions = actions.push(tooltip(
        button(
            container(
                text(initial)
                    .size(14)
                    .font(ui_font_weight(iced::font::Weight::Medium))
                    .color(avatar_fg),
            )
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(34.0))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
        )
        .padding(0)
        .style(connected_pill_btn(avatar_bg, avatar_fg, 17.0.into()))
        .on_press(Message::ToggleAccountMenu),
        text("Account & Settings").size(12),
        tooltip::Position::Bottom,
    ));

    if custom_frame {
        actions = actions.push(Space::new().width(Length::Fixed(6.0)));
        actions = actions.push(
            button(render_icon(Icon::Minimize, 15.0, c.on_surface))
                .padding([6, 10])
                .style(ghost_btn(c.clone(), 6.0))
                .on_press(Message::MinimizeMainWindow),
        );
        actions = actions.push(
            button(render_icon(Icon::Maximize, 14.0, c.on_surface))
                .padding([6, 10])
                .style(ghost_btn(c.clone(), 6.0))
                .on_press(Message::ToggleMaximizeMainWindow),
        );
        actions = actions.push(
            button(render_icon(Icon::Close, 15.0, c.on_surface))
                .padding([6, 10])
                .style(danger_btn(c.clone(), 6.0))
                .on_press(Message::CloseMainWindow),
        );
    }

    container(
        row![
            nav_arrows,
            drag_left_spacer,
            search_box,
            drag_right_spacer,
            actions,
        ]
        .align_y(Alignment::Center)
        .padding([6, 12]),
    )
    .width(Length::Fill)
    .height(Length::Fixed(56.0))
    .style(surface_container_style(c.surface_container_low, 0.0))
    .into()
}

fn view_sidebar<'a>(state: &'a DesktopAppState, c: &MetroColors) -> Element<'a, Message> {
    let nav_items = state.ctrl.settings.sidebar_nav_items();
    let width = state.sidebar_width_anim.round().clamp(86.0, 228.0);
    let compact = width < 145.0;

    let mut list = Column::new().spacing(6).padding(Padding {
        top: 10.0,
        right: if compact { 6.0 } else { 12.0 },
        bottom: 10.0,
        left: if compact { 6.0 } else { 12.0 },
    });

    if compact {
        list = list.push(
            container(
                button(render_icon(Icon::Menu, 20.0, c.on_surface))
                    .padding(10)
                    .style(ghost_btn(c.clone(), 18.0))
                    .on_press(Message::ToggleSidebar),
            )
            .width(Length::Fill)
            .align_x(Alignment::Center),
        );
    } else {
        list = list.push(
            row![
                button(render_icon(Icon::MenuOpen, 20.0, c.on_surface))
                    .padding(8)
                    .style(ghost_btn(c.clone(), 16.0))
                    .on_press(Message::ToggleSidebar),
                Space::new().width(Length::Fill),
                button(render_icon(Icon::Edit, 18.0, c.on_surface_variant))
                    .padding(8)
                    .style(ghost_btn(c.clone(), 16.0))
                    .on_press(Message::OpenModal(ModalOverlay::Settings(
                        SettingsPageId::AppearanceNavigation,
                    ))),
            ]
            .align_y(Alignment::Center),
        );
    }

    list = list.push(Space::new().height(Length::Fixed(18.0)));

    for item in nav_items.iter().filter(|n| n.visible) {
        let (icon, label, dest) = match item.id.as_str() {
            "HOME" => (Icon::Home, "Home", NavDestination::Home),
            "LIBRARY" => (Icon::Library, "Library", NavDestination::Library),
            "HISTORY" => (Icon::History, "History", NavDestination::History),
            "STATISTICS" => (Icon::Statistics, "Statistics", NavDestination::Statistics),
            "LISTEN_TOGETHER" => (
                Icon::ListenTogether,
                "Together",
                NavDestination::ListenTogether,
            ),
            _ => continue,
        };
        list = list.push(sidebar_button(state, c, icon, label, dest, compact));
    }

    container(
        scrollable(list)
            .height(Length::Fill)
            .style(thin_scrollable_style(c.clone())),
    )
    .width(Length::Fixed(width))
    .height(Length::Fill)
    .clip(true)
    .style(surface_container_style(c.surface_container_low, 0.0))
    .into()
}

fn sidebar_button<'a>(
    state: &DesktopAppState,
    c: &MetroColors,
    icon: Icon,
    label: &'static str,
    dest: NavDestination,
    collapsed: bool,
) -> Element<'a, Message> {
    let active = state.destination == dest;
    let pill_bg = if active {
        c.secondary_container
    } else {
        Color::TRANSPARENT
    };
    let icon_fg = if active {
        c.on_secondary_container
    } else {
        c.on_surface_variant
    };
    let label_fg = if active {
        c.on_surface
    } else {
        c.on_surface_variant
    };

    if collapsed {
        let icon_pill = container(render_icon(icon, 22.0, icon_fg))
            .width(Length::Fixed(58.0))
            .height(Length::Fixed(34.0))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(surface_container_style(pill_bg, 17.0));

        button(
            column![
                icon_pill,
                text(label)
                    .size(12)
                    .font(ui_font_weight(iced::font::Weight::Medium))
                    .wrapping(text::Wrapping::None)
                    .color(label_fg),
            ]
            .spacing(5)
            .align_x(Alignment::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .padding([6, 2])
        .style(ghost_btn(c.clone(), 16.0))
        .on_press(Message::Navigate(dest))
        .into()
    } else {
        let active_bg = if active {
            c.secondary_container
        } else {
            Color::TRANSPARENT
        };
        let fg = if active {
            c.on_secondary_container
        } else {
            c.on_surface_variant
        };
        button(
            container(
                row![
                    render_icon(icon, 22.0, fg),
                    Space::new().width(Length::Fixed(14.0)),
                    text(label)
                        .size(15)
                        .font(ui_font_weight(iced::font::Weight::Medium))
                        .wrapping(text::Wrapping::None)
                        .color(fg),
                ]
                .align_y(Alignment::Center),
            )
            .height(Length::Fill)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(52.0))
        .padding([0, 18])
        .style(connected_pill_btn(active_bg, fg, 26.0.into()))
        .on_press(Message::Navigate(dest))
        .into()
    }
}

fn view_active_page<'a>(state: &'a DesktopAppState, c: &MetroColors) -> Element<'a, Message> {
    let page: Element<'a, Message> = match &state.destination {
        NavDestination::Home | NavDestination::Explore => home_explore::view_home(state, c),
        NavDestination::Charts => home_explore::view_charts(state, c),
        NavDestination::Search(_) => home_explore::view_search(state, c),
        NavDestination::Library => library::view_library(state, c),
        NavDestination::Album { id, title } => library::view_album_detail(state, c, id, title),
        NavDestination::Artist { id, name } => library::view_artist_detail(state, c, id, name),
        NavDestination::AboutArtist { id, name } => library::view_about_artist(state, c, id, name),
        NavDestination::Playlist { id, title } => {
            library::view_playlist_detail(state, c, id, title)
        }
        NavDestination::AutoPlaylist(kind) => library::view_auto_playlist(state, c, kind.clone()),
        NavDestination::LocalPlaylist(id) => library::view_local_playlist(state, c, id),
        NavDestination::Podcast { id, title } => library::view_podcast_detail(state, c, id, title),
        NavDestination::Browse { id, title, params } => {
            library::view_browse_detail(state, c, id, title, params.as_deref())
        }
        NavDestination::History => history_stats::view_history(state, c),
        NavDestination::Statistics => history_stats::view_statistics(state, c),
        NavDestination::Wrapped => history_stats::view_wrapped(state, c),
        NavDestination::Downloads => history_stats::view_downloads(state, c),
        NavDestination::ListenTogether => {
            integrations_modals::view_listen_together_screen(state, c)
        }
    };

    let reduce_motion = state.ctrl.settings.get_bool(REDUCE_MOTION, false);
    let anim_t = if reduce_motion {
        1.0
    } else {
        smooth_cubic_out(state.page_fade_anim)
    };
    let body: Element<'a, Message> = if anim_t < 0.999 {
        let slide_px = (1.0 - anim_t) * 14.0;
        let veil_alpha = (1.0 - anim_t) * 0.72;
        let veil_bg = Color {
            a: veil_alpha,
            ..c.surface
        };
        let shifted = container(
            column![
                Space::new().height(Length::Fixed(slide_px)),
                container(page).width(Length::Fill).height(Length::Fill),
            ]
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true);
        let veil = container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(veil_bg)),
                ..Default::default()
            });
        stack![shifted, veil].into()
    } else {
        page
    };

    let inner_bg = c.background;
    container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([12, 22])
        .clip(true)
        .style(surface_radius_style(
            inner_bg,
            iced::border::Radius {
                top_left: 20.0,
                top_right: 0.0,
                bottom_right: 0.0,
                bottom_left: 20.0,
            },
        ))
        .into()
}

fn view_bottom_player_bar<'a>(state: &'a DesktopAppState, c: &MetroColors) -> Element<'a, Message> {
    let song = state.current_song();
    let title = song
        .and_then(|s| {
            s.custom_title
                .as_deref()
                .filter(|t| !t.is_empty())
                .or(Some(&s.title))
        })
        .unwrap_or("Nothing playing");
    let artist = song
        .map(|s| {
            s.custom_artist
                .as_deref()
                .filter(|a| !a.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| {
                    let joined = s
                        .artists
                        .iter()
                        .map(|a| a.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ");
                    if joined.is_empty() {
                        s.album
                            .as_ref()
                            .map(|al| al.name.clone())
                            .unwrap_or_default()
                    } else {
                        joined
                    }
                })
        })
        .unwrap_or_else(|| "Select a track to start".into());

    let thumb_handle = song.and_then(|s| state.cover_for_song(s));

    let liked = song.is_some_and(|s| {
        state
            .lib_songs
            .iter()
            .any(|db_s| db_s.song.id == s.id && db_s.song.liked)
    });

    let mut meta_col = Column::new().spacing(2).width(Length::Fill);
    meta_col = meta_col.push(
        text(crate::widgets::ellipsize(title, 34))
            .size(15)
            .font(ui_font_weight(iced::font::Weight::Medium))
            .wrapping(text::Wrapping::None)
            .color(c.on_surface),
    );
    if !artist.is_empty() {
        meta_col = meta_col.push(
            text(crate::widgets::ellipsize(&artist, 36))
                .size(13)
                .wrapping(text::Wrapping::None)
                .color(c.on_surface_variant),
        );
    }

    let left_track = row![
        mouse_area(
            row![
                cover_art_widget(thumb_handle, 52.0, 10.0, title, c),
                Space::new().width(Length::Fixed(12.0)),
                container(meta_col).width(Length::Fill).clip(true),
            ]
            .width(Length::Fill)
            .align_y(Alignment::Center),
        )
        .interaction(iced::mouse::Interaction::Pointer)
        .on_press(Message::ToggleFullscreenPlayer),
        Space::new().width(Length::Fixed(10.0)),
        {
            let pill_bg = mix_color(c.surface_container_low, c.surface_container_highest, 0.50);
            let pill_fg = c.on_surface_variant;
            let heart_fg = if liked { c.primary } else { pill_fg };
            let like_msg = song.cloned().map(Message::ToggleLikeSong);
            row![
                button(render_icon(Icon::Share, 17.0, pill_fg))
                    .padding([11, 13])
                    .style(connected_pill_btn(
                        pill_bg,
                        pill_fg,
                        iced::border::Radius {
                            top_left: 20.0,
                            top_right: 4.0,
                            bottom_right: 4.0,
                            bottom_left: 20.0,
                        },
                    ))
                    .on_press_maybe(song.is_some().then_some(Message::ShareCurrentSong)),
                button(render_icon(
                    if liked {
                        Icon::Favorite
                    } else {
                        Icon::FavoriteBorder
                    },
                    17.0,
                    heart_fg,
                ))
                .padding([11, 13])
                .style(connected_pill_btn(pill_bg, heart_fg, 4.0.into()))
                .on_press_maybe(like_msg),
                button(render_icon(Icon::MoreVert, 17.0, pill_fg))
                    .padding([11, 13])
                    .style(connected_pill_btn(
                        pill_bg,
                        pill_fg,
                        iced::border::Radius {
                            top_left: 4.0,
                            top_right: 20.0,
                            bottom_right: 20.0,
                            bottom_left: 4.0,
                        },
                    ))
                    .on_press(Message::SetMoreMenuOpen(!state.more_menu_open)),
            ]
            .spacing(2)
            .align_y(Alignment::Center)
        },
    ]
    .width(Length::FillPortion(4))
    .align_y(Alignment::Center);

    let pos_ms = state.telemetry.position_ms;
    let dur_ms = state
        .telemetry
        .duration_ms
        .max(song.and_then(|s| s.duration).map(|s| s * 1000).unwrap_or(0));
    let frac = if dur_ms > 0 {
        (pos_ms as f32 / dur_ms as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let slider_style = SliderStyle::from_ordinal(
        state
            .ctrl
            .settings
            .get_i32("sliderStyle", SliderStyle::LINEAR.ordinal()),
    )
    .unwrap_or(SliderStyle::LINEAR);
    let thickness = state
        .ctrl
        .settings
        .get_f32("sliderTrackThicknessDp", 9.0)
        .max(8.0);

    let progress_strip = row![
        text(format_duration_ms(pos_ms))
            .size(12)
            .font(ui_font_weight(iced::font::Weight::Medium))
            .color(c.on_surface_variant),
        seek_slider(SeekSliderWidget {
            progress: frac,
            style: slider_style,
            thickness,
            phase_radians: state.slider_phase,
            wave_amplitude: state.wave_amplitude_anim,
            active_color: c.primary,
            track_color: mix_color(c.surface_container_low, c.surface_container_highest, 0.55),
            on_seek: Message::SeekFraction,
        }),
        text(format_duration_ms(dur_ms))
            .size(12)
            .font(ui_font_weight(iced::font::Weight::Medium))
            .color(c.on_surface_variant),
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let repeat_icon = match state.repeat_mode {
        RepeatMode::ONE => Icon::RepeatOne,
        _ => Icon::Repeat,
    };

    let play_inner: Element<'a, Message> = if state.stream_loading {
        loading_spinner(22.0, c.on_primary, state.spin_phase)
    } else {
        row![
            render_icon(
                if state.telemetry.is_playing {
                    Icon::Pause
                } else {
                    Icon::Play
                },
                22.0,
                c.on_primary,
            ),
            text(if state.telemetry.is_playing {
                "Pause"
            } else {
                "Play"
            })
            .size(17)
            .font(ui_font_weight(iced::font::Weight::Semibold))
            .color(c.on_primary),
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .into()
    };

    let circle_bg = mix_color(c.surface_container_low, c.surface_container_highest, 0.50);
    let transport = container(
        row![
            button(
                container(render_icon(Icon::SkipPrevious, 22.0, c.on_surface))
                    .width(Length::Fixed(48.0))
                    .height(Length::Fixed(48.0))
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
            )
            .padding(0)
            .style(connected_pill_btn(circle_bg, c.on_surface, 24.0.into()))
            .on_press(Message::PreviousTrack),
            button(
                container(play_inner)
                    .height(Length::Fill)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
            )
            .height(Length::Fixed(54.0))
            .padding([0, 38])
            .style(crate::theme::expressive_play_btn(
                c.clone(),
                state.play_morph_anim,
                27.0,
            ))
            .on_press(Message::PlayPause),
            button(
                container(render_icon(Icon::SkipNext, 22.0, c.on_surface))
                    .width(Length::Fixed(48.0))
                    .height(Length::Fixed(48.0))
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
            )
            .padding(0)
            .style(connected_pill_btn(circle_bg, c.on_surface, 24.0.into()))
            .on_press(Message::NextTrack),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .width(Length::FillPortion(3))
    .align_x(Alignment::Center);

    let pill_bg = mix_color(c.surface_container_low, c.surface_container_highest, 0.50);
    let pill_fg = c.on_surface_variant;
    let queue_active = state.right_panel == RightPanelMode::Queue;
    let lyrics_active = state.right_panel == RightPanelMode::Lyrics;
    let shuffle_active = state.is_shuffled;
    let repeat_active = state.repeat_mode != RepeatMode::OFF;
    let muted = state.volume <= 0.001;

    let right_tools = row![
        Space::new().width(Length::Fill),
        row![
            button(render_icon(
                Icon::Queue,
                18.0,
                if queue_active { c.on_primary } else { pill_fg },
            ))
            .padding([12, 14])
            .style(connected_pill_btn(
                if queue_active { c.primary } else { pill_bg },
                if queue_active { c.on_primary } else { pill_fg },
                iced::border::Radius {
                    top_left: 20.0,
                    top_right: 4.0,
                    bottom_right: 4.0,
                    bottom_left: 20.0,
                },
            ))
            .on_press(Message::SetRightPanel(if queue_active {
                RightPanelMode::Closed
            } else {
                RightPanelMode::Queue
            })),
            button(render_icon(
                Icon::Lyrics,
                18.0,
                if lyrics_active { c.on_primary } else { pill_fg },
            ))
            .padding([12, 14])
            .style(connected_pill_btn(
                if lyrics_active { c.primary } else { pill_bg },
                if lyrics_active { c.on_primary } else { pill_fg },
                4.0.into(),
            ))
            .on_press(Message::SetRightPanel(if lyrics_active {
                RightPanelMode::Closed
            } else {
                RightPanelMode::Lyrics
            })),
            button(render_icon(
                Icon::Shuffle,
                18.0,
                if shuffle_active {
                    c.on_primary
                } else {
                    pill_fg
                },
            ))
            .padding([12, 14])
            .style(connected_pill_btn(
                if shuffle_active { c.primary } else { pill_bg },
                if shuffle_active {
                    c.on_primary
                } else {
                    pill_fg
                },
                4.0.into(),
            ))
            .on_press(Message::ToggleShuffle),
            button(render_icon(
                repeat_icon,
                18.0,
                if repeat_active { c.on_primary } else { pill_fg },
            ))
            .padding([12, 14])
            .style(connected_pill_btn(
                if repeat_active { c.primary } else { pill_bg },
                if repeat_active { c.on_primary } else { pill_fg },
                4.0.into(),
            ))
            .on_press(Message::CycleRepeat),
            button(render_icon(
                if muted {
                    Icon::VolumeMute
                } else {
                    Icon::VolumeUp
                },
                18.0,
                if muted { c.on_primary } else { pill_fg },
            ))
            .padding([12, 14])
            .style(connected_pill_btn(
                if muted { c.primary } else { pill_bg },
                if muted { c.on_primary } else { pill_fg },
                iced::border::Radius {
                    top_left: 4.0,
                    top_right: 20.0,
                    bottom_right: 20.0,
                    bottom_left: 4.0,
                },
            ))
            .on_press(Message::ToggleMute),
        ]
        .spacing(2)
        .align_y(Alignment::Center),
        Space::new().width(Length::Fixed(10.0)),
        button(
            container(render_icon(Icon::MoreVert, 18.0, pill_fg))
                .width(Length::Fixed(44.0))
                .height(Length::Fixed(44.0))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        )
        .padding(0)
        .style(connected_pill_btn(pill_bg, pill_fg, 22.0.into()))
        .on_press(Message::SetMoreMenuOpen(!state.more_menu_open)),
    ]
    .width(Length::FillPortion(4))
    .align_y(Alignment::Center);

    container(
        column![
            progress_strip,
            row![left_track, transport, right_tools]
                .align_y(Alignment::Center)
                .spacing(12),
        ]
        .spacing(8)
        .padding(Padding {
            top: 8.0,
            right: 20.0,
            bottom: 12.0,
            left: 20.0,
        }),
    )
    .width(Length::Fill)
    .height(Length::Fixed(108.0))
    .style(surface_container_style(c.surface_container_low, 0.0))
    .into()
}

fn view_floating_search_overlay<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
    t: f32,
) -> Option<Element<'a, Message>> {
    let trimmed = state.search_query.trim();
    let lower = trimmed.to_ascii_lowercase();
    let matching_history: Vec<&String> = state
        .search_history
        .iter()
        .filter(|h| lower.is_empty() || h.to_ascii_lowercase().contains(&lower))
        .take(5)
        .collect();

    let bar_w = 460.0 + 200.0 * t;
    let top_y = 8.0 + 30.0 * t;
    let radius = 19.0 + 6.0 * t;
    let fg_muted = c.on_surface_variant;
    let fg = c.on_surface;
    let primary = c.primary;

    let mut spotlight_input_row = row![
        container(render_icon(Icon::Search, 18.0 + 2.0 * t, c.primary))
            .width(Length::Fixed(24.0))
            .height(Length::Fixed(48.0))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
        Space::new().width(Length::Fixed(8.0)),
        container(
            text_input("Search songs, artists, albums...", &state.search_query)
                .id("spotlight-search-input")
                .font(ui_font_weight(iced::font::Weight::Medium))
                .on_input(Message::SearchInputChanged)
                .on_submit(Message::SearchSubmitted)
                .size(14.5 + 1.5 * t)
                .padding([6, 4])
                .width(Length::Fill)
                .style(move |_, _| text_input::Style {
                    background: Background::Color(Color::TRANSPARENT),
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: 0.0.into(),
                    },
                    icon: fg_muted,
                    placeholder: fg_muted,
                    value: fg,
                    selection: Color { a: 0.35, ..primary },
                }),
        )
        .width(Length::Fill)
        .height(Length::Fixed(48.0))
        .align_y(Alignment::Center),
    ]
    .align_y(Alignment::Center)
    .height(Length::Fixed(50.0))
    .padding([0, 14]);

    if !state.search_query.is_empty() {
        spotlight_input_row = spotlight_input_row.push(
            container(
                button(
                    container(render_icon(Icon::Close, 16.0, c.on_surface_variant))
                        .width(Length::Fixed(28.0))
                        .height(Length::Fixed(28.0))
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center),
                )
                .padding(0)
                .style(ghost_btn(c.clone(), 14.0))
                .on_press(Message::SearchInputChanged(String::new())),
            )
            .height(Length::Fixed(48.0))
            .align_y(Alignment::Center),
        );
    }
    spotlight_input_row = spotlight_input_row.push(Space::new().width(Length::Fixed(8.0)));
    spotlight_input_row = spotlight_input_row.push(
        container(
            button(
                container(
                    text("Esc")
                        .size(11)
                        .font(ui_font_weight(iced::font::Weight::Medium))
                        .color(c.on_surface_variant),
                )
                .padding([4, 8])
                .style(surface_container_style(
                    mix_color(c.surface_container_high, c.on_surface, 0.08),
                    8.0,
                )),
            )
            .padding(0)
            .style(ghost_btn(c.clone(), 8.0))
            .on_press(Message::SetSearchOverlay(false)),
        )
        .height(Length::Fixed(48.0))
        .align_y(Alignment::Center),
    );

    let mut list = Column::new().spacing(4);
    list = list.push(
        container(
            text("Use ↑/↓ to select, Enter to search, or Esc to close.")
                .size(11)
                .color(c.on_surface_variant),
        )
        .padding([4, 12]),
    );

    if !trimmed.is_empty() {
        list = list.push(
            button(
                row![
                    render_icon(Icon::Search, 16.0, c.primary),
                    Space::new().width(Length::Fixed(10.0)),
                    text(format!("Search \"{trimmed}\""))
                        .size(13)
                        .color(c.primary),
                ]
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(ghost_btn(c.clone(), 10.0))
            .on_press(Message::SearchSubmitted),
        );
    }

    for h in matching_history {
        let h_click = h.clone();
        let h_del = h.clone();
        list = list.push(
            row![
                button(
                    row![
                        render_icon(Icon::History, 16.0, c.on_surface_variant),
                        Space::new().width(Length::Fixed(10.0)),
                        text(h).size(13).color(c.on_surface),
                    ]
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([7, 10])
                .style(ghost_btn(c.clone(), 10.0))
                .on_press(Message::OpenSearchSuggestion(h_click)),
                button(render_icon(Icon::Close, 14.0, c.on_surface_variant))
                    .padding(6)
                    .style(ghost_btn(c.clone(), 10.0))
                    .on_press(Message::DeleteSearchHistoryQuery(h_del)),
            ]
            .align_y(Alignment::Center),
        );
    }

    for sug in state.search_suggestions.iter().take(7) {
        let q = sug.clone();
        list = list.push(
            button(
                row![
                    render_icon(Icon::Search, 16.0, c.on_surface_variant),
                    Space::new().width(Length::Fixed(10.0)),
                    text(sug).size(13).color(c.on_surface),
                ]
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([7, 10])
            .style(ghost_btn(c.clone(), 10.0))
            .on_press(Message::OpenSearchSuggestion(q)),
        );
    }

    if !state.search_suggested_items.is_empty() {
        list = list.push(Space::new().height(Length::Fixed(4.0)));
        list = list.push(
            container(text("Recommended").size(11).color(c.on_surface_variant)).padding([2, 10]),
        );
        for item in state.search_suggested_items.iter().take(5) {
            let thumb = match item {
                YTItem::Song(s) => state.cover_for_song(s),
                _ => item
                    .thumbnail()
                    .and_then(|u| state.cover_handles.get(u).cloned()),
            };
            let title = item.title().to_string();
            let (subtitle, action) = match item {
                YTItem::Song(s) => {
                    let artists = s
                        .artists
                        .iter()
                        .map(|a| a.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let kind = if s.is_video_song() { "Video" } else { "Song" };
                    let sub = if artists.is_empty() {
                        kind.to_string()
                    } else {
                        format!("{kind} · {artists}")
                    };
                    (
                        sub,
                        Message::PlaySongList {
                            songs: vec![s.clone()],
                            start_index: 0,
                            source_title: Some(s.title.clone()),
                            playlist_id: None,
                        },
                    )
                }
                YTItem::Album(a) => (
                    "Album".into(),
                    Message::Navigate(NavDestination::Album {
                        id: a.id.clone(),
                        title: a.title.clone(),
                    }),
                ),
                YTItem::Artist(a) => (
                    "Artist".into(),
                    Message::Navigate(NavDestination::Artist {
                        id: a.id.clone(),
                        name: a.title.clone(),
                    }),
                ),
                YTItem::Playlist(p) => (
                    "Playlist".into(),
                    Message::Navigate(NavDestination::Playlist {
                        id: p.id.clone(),
                        title: p.title.clone(),
                    }),
                ),
                YTItem::Podcast(p) => (
                    "Podcast".into(),
                    Message::Navigate(NavDestination::Podcast {
                        id: p.id.clone(),
                        title: p.title.clone(),
                    }),
                ),
                YTItem::Episode(ep) => (
                    "Episode".into(),
                    Message::PlaySongList {
                        songs: vec![ep.to_song_item()],
                        start_index: 0,
                        source_title: Some(ep.title.clone()),
                        playlist_id: ep.podcast_id.clone(),
                    },
                ),
                YTItem::Browse(b) => (
                    "Browse".into(),
                    Message::Navigate(browse_destination(
                        b.id.clone(),
                        b.title.clone(),
                        b.params.clone(),
                    )),
                ),
            };
            let radius = if matches!(item, YTItem::Artist(_)) {
                19.0
            } else {
                8.0
            };
            list = list.push(
                button(
                    row![
                        cover_art_widget(thumb, 38.0, radius, &title, c),
                        Space::new().width(Length::Fixed(10.0)),
                        column![
                            text(title)
                                .size(13)
                                .wrapping(text::Wrapping::None)
                                .color(c.on_surface),
                            text(subtitle)
                                .size(11)
                                .wrapping(text::Wrapping::None)
                                .color(c.on_surface_variant),
                        ]
                        .spacing(2),
                    ]
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([6, 10])
                .style(ghost_btn(c.clone(), 10.0))
                .on_press(action),
            );
        }
    }

    let bg = mix_color(c.surface_container, c.surface_container_high, 0.65);
    let divider_col = Color {
        a: 0.35 * t,
        ..c.outline_variant
    };
    let border_col = mix_color(c.outline_variant, c.primary, 0.58 * t);
    let has_rows = !trimmed.is_empty()
        || !state.search_history.is_empty()
        || !state.search_suggestions.is_empty()
        || !state.search_suggested_items.is_empty();

    let mut card_col = Column::new().spacing(0);
    card_col = card_col.push(spotlight_input_row);
    if t > 0.25 && has_rows {
        card_col = card_col.push(
            container(Space::new().height(Length::Fixed(1.0)))
                .width(Length::Fill)
                .style(surface_container_style(divider_col, 0.0)),
        );
        card_col = card_col.push(
            container(
                scrollable(list)
                    .height(Length::Shrink)
                    .style(thin_scrollable_style(c.clone())),
            )
            .max_height(380.0 * t)
            .padding(8),
        );
    }

    let card = container(card_col)
        .width(Length::Fixed(bar_w))
        .clip(true)
        .style(move |_| container::Style {
            background: Some(Background::Color(Color { a: 0.97, ..bg })),
            border: Border {
                color: border_col,
                width: 1.25,
                radius: radius.into(),
            },
            ..Default::default()
        });

    Some(
        container(mouse_area(card).on_press(Message::Noop))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(iced::Top)
            .padding(Padding {
                top: top_y,
                right: 24.0,
                bottom: 24.0,
                left: 24.0,
            })
            .into(),
    )
}

fn view_account_popup_menu<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
) -> Element<'a, Message> {
    let signed_in = state.account_info.is_some();
    let name = state
        .account_info
        .as_ref()
        .map(|a| a.name.clone())
        .unwrap_or_else(|| "Guest account".into());
    let email = state
        .account_info
        .as_ref()
        .and_then(|a| a.email.clone())
        .unwrap_or_else(|| "Sign in to sync YouTube Music".into());
    let initial = name
        .trim()
        .chars()
        .next()
        .map(|ch| ch.to_uppercase().to_string())
        .unwrap_or_else(|| "M".into());

    let avatar_bg = mix_color(c.surface_container_highest, c.secondary_container, 0.55);
    let avatar_ring = c.primary;
    let top_card_bg = c.surface_container;
    let mid_card_bg = mix_color(c.surface_container, c.surface_container_high, 0.65);

    let header_card = container(
        row![
            container(text(initial).size(20).color(c.on_surface))
                .width(Length::Fixed(44.0))
                .height(Length::Fixed(44.0))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(move |_| container::Style {
                    background: Some(Background::Color(avatar_bg)),
                    border: Border {
                        color: avatar_ring,
                        width: 2.0,
                        radius: 22.0.into(),
                    },
                    ..Default::default()
                }),
            Space::new().width(Length::Fixed(12.0)),
            column![
                text(name).size(15).color(c.on_surface),
                text(email).size(11).color(c.on_surface_variant),
            ]
            .spacing(2)
            .width(Length::Fill),
            button(render_icon(
                Icon::Logout,
                18.0,
                if signed_in {
                    c.error
                } else {
                    c.on_surface_variant
                },
            ))
            .padding(6)
            .style(ghost_btn(c.clone(), 12.0))
            .on_press(if signed_in {
                Message::SignOutYouTube
            } else {
                Message::OpenModal(ModalOverlay::Settings(SettingsPageId::Integrations))
            }),
        ]
        .align_y(Alignment::Center)
        .padding([14, 14]),
    )
    .width(Length::Fill)
    .style(surface_radius_style(
        top_card_bg,
        iced::border::Radius {
            top_left: 16.0,
            top_right: 16.0,
            bottom_right: 4.0,
            bottom_left: 4.0,
        },
    ));

    let tokens_row = button(
        row![
            render_icon(Icon::Token, 17.0, c.on_surface_variant),
            Space::new().width(Length::Fixed(12.0)),
            text("Tap to view or edit tokens")
                .size(12)
                .color(c.on_surface_variant),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([12, 14])
    .style(connected_pill_btn(
        mid_card_bg,
        c.on_surface_variant,
        iced::border::Radius {
            top_left: 4.0,
            top_right: 4.0,
            bottom_right: 16.0,
            bottom_left: 16.0,
        },
    ))
    .on_press(Message::OpenModal(ModalOverlay::Settings(
        SettingsPageId::Integrations,
    )));

    let integrations_row = button(
        row![
            render_icon(Icon::Extension, 18.0, c.primary),
            Space::new().width(Length::Fixed(12.0)),
            text("Integrations").size(13).color(c.on_surface),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([13, 14])
    .style(connected_pill_btn(
        top_card_bg,
        c.on_surface,
        iced::border::Radius {
            top_left: 16.0,
            top_right: 16.0,
            bottom_right: 4.0,
            bottom_left: 4.0,
        },
    ))
    .on_press(Message::OpenModal(ModalOverlay::Settings(
        SettingsPageId::Integrations,
    )));

    let settings_row = button(
        row![
            render_icon(Icon::Settings, 18.0, c.primary),
            Space::new().width(Length::Fixed(12.0)),
            text("Settings").size(13).color(c.on_surface),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([13, 14])
    .style(connected_pill_btn(
        top_card_bg,
        c.on_surface,
        iced::border::Radius {
            top_left: 4.0,
            top_right: 4.0,
            bottom_right: 16.0,
            bottom_left: 16.0,
        },
    ))
    .on_press(Message::OpenModal(ModalOverlay::Settings(
        SettingsPageId::Appearance,
    )));

    let menu_card = container(
        column![
            column![header_card, tokens_row].spacing(2),
            Space::new().height(Length::Fixed(10.0)),
            column![integrations_row, settings_row].spacing(2),
            Space::new().height(Length::Fixed(12.0)),
            container(
                column![
                    text("Metrowave (3.0.0)").size(12).color(c.primary),
                    text("GPL-3.0 KaveshDev")
                        .size(11)
                        .color(c.on_surface_variant),
                ]
                .spacing(2)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .align_x(Alignment::Center),
        ]
        .padding(12),
    )
    .width(Length::Fixed(310.0))
    .style({
        let bg = c.surface_container_low;
        let border_col = Color {
            a: 0.45,
            ..c.outline_variant
        };
        move |_| container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                color: border_col,
                width: 1.0,
                radius: 22.0.into(),
            },
            ..Default::default()
        }
    });

    let reduce_motion = state.ctrl.settings.get_bool(REDUCE_MOTION, false);
    let m_t = if reduce_motion {
        1.0
    } else {
        smooth_cubic_out(state.modal_anim)
    };
    let drop_px = (1.0 - m_t) * 10.0;

    container(mouse_area(menu_card).on_press(Message::Noop))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::End)
        .align_y(iced::Top)
        .padding(Padding {
            top: (50.0 - drop_px).max(36.0),
            right: 14.0,
            bottom: 0.0,
            left: 0.0,
        })
        .into()
}

fn view_more_tools_popup_menu<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
) -> Element<'a, Message> {
    let item = |icon: Icon, label: &'static str, msg: Message| -> Element<'a, Message> {
        button(
            row![
                render_icon(icon, 16.0, c.on_surface_variant),
                Space::new().width(Length::Fixed(10.0)),
                text(label).size(12).color(c.on_surface),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([8, 12])
        .style(ghost_btn(c.clone(), 10.0))
        .on_press(msg)
        .into()
    };

    let mut list = Column::new().spacing(2);
    list = list.push(item(
        Icon::Fullscreen,
        if state.fullscreen_player {
            "Exit Fullscreen Player"
        } else {
            "Fullscreen Player"
        },
        Message::ToggleFullscreenPlayer,
    ));
    list = list.push(item(
        Icon::Miniplayer,
        "Miniplayer",
        Message::ToggleMiniplayer,
    ));
    list = list.push(item(
        Icon::Lyrics,
        "Floating Desktop Lyrics",
        Message::ToggleLyricsOverlay,
    ));
    list = list.push(item(
        Icon::Equalizer,
        "Equalizer",
        Message::OpenModal(ModalOverlay::Equalizer),
    ));
    list = list.push(item(
        Icon::Timer,
        "Sleep Timer",
        Message::OpenModal(ModalOverlay::SleepTimer),
    ));
    list = list.push(item(
        Icon::Tune,
        "Tempo & Pitch",
        Message::OpenModal(ModalOverlay::TempoPitch),
    ));
    list = list.push(item(
        Icon::Devices,
        "Device Connect",
        Message::OpenModal(ModalOverlay::DeviceConnect),
    ));
    list = list.push(item(
        Icon::Cast,
        "Cast to Device",
        Message::OpenModal(ModalOverlay::CastPicker),
    ));
    list = list.push(item(
        Icon::Mic,
        "Recognize Song",
        Message::OpenModal(ModalOverlay::Recognition),
    ));
    list = list.push(item(
        Icon::Statistics,
        "Music Charts",
        Message::Navigate(NavDestination::Charts),
    ));
    list = list.push(item(
        Icon::Downloads,
        "Downloads",
        Message::Navigate(NavDestination::Downloads),
    ));
    list = list.push(item(
        Icon::Settings,
        "Settings",
        Message::OpenModal(ModalOverlay::Settings(SettingsPageId::Appearance)),
    ));

    let bg = c.surface_container_high;
    let border_col = Color {
        a: 0.45,
        ..c.outline_variant
    };
    let card = container(
        column![
            row![
                text("Volume").size(11).color(c.on_surface_variant),
                Space::new().width(Length::Fill),
                text(format!("{}%", (state.volume * 100.0).round() as i32))
                    .size(11)
                    .color(c.on_surface_variant),
            ],
            slider(0.0..=1.0, state.volume, Message::SetVolume)
                .step(0.01f32)
                .width(Length::Fill),
            Space::new().height(Length::Fixed(4.0)),
            list,
        ]
        .spacing(4)
        .padding(10),
    )
    .width(Length::Fixed(240.0))
    .style(move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: border_col,
            width: 1.0,
            radius: 18.0.into(),
        },
        ..Default::default()
    });

    let reduce_motion = state.ctrl.settings.get_bool(REDUCE_MOTION, false);
    let m_t = if reduce_motion {
        1.0
    } else {
        smooth_cubic_out(state.modal_anim)
    };
    let rise_px = (1.0 - m_t) * 12.0;

    container(mouse_area(card).on_press(Message::Noop))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::End)
        .align_y(iced::Bottom)
        .padding(Padding {
            top: 0.0,
            right: 16.0,
            bottom: (100.0 - rise_px).max(76.0),
            left: 0.0,
        })
        .into()
}
