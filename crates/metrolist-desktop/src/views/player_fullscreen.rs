use iced::widget::{
    Column, Space, button, column, container, image, mouse_area, row, scrollable, stack, text,
};
use iced::{Alignment, Background, Color, Element, Length};
use metrolist_settings::{PlayerBackgroundStyle, RepeatMode, SliderStyle};

use crate::icons::{Icon, render_icon};
use crate::shader_bg::{ArtworkShaderProgram, liquid_artwork_shader};
use crate::state::{DesktopAppState, Message, ModalOverlay, RightPanelMode};
use crate::theme::{
    MetroColors, connected_pill_btn, danger_btn, ghost_btn, mix_color, surface_container_style,
    thin_scrollable_style, tonal_btn, ui_font_weight,
};
use crate::widgets::{
    SeekSliderWidget, cover_art_widget, equalizer_bars_widget, format_duration_ms,
    loading_indicator_row, loading_spinner, seek_slider, smooth_cubic_out,
};

pub fn view_fullscreen_player<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
) -> Element<'a, Message> {
    let bg_style = state.ctrl.settings.player_background_style();
    let background: Element<'a, Message> = match bg_style {
        PlayerBackgroundStyle::SOLID => container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(surface_container_style(c.surface_container, 0.0))
            .into(),
        PlayerBackgroundStyle::GRADIENT | PlayerBackgroundStyle::ANIMATED_GRADIENT => {
            if !state.software_renderer && state.current_preblurred.is_some() {
                liquid_artwork_shader(ArtworkShaderProgram {
                    current: state.current_preblurred.clone(),
                    previous: state.previous_preblurred.clone(),
                    elapsed_secs: state.elapsed_secs,
                    crossfade: state.artwork_crossfade,
                    liquid_mode: bg_style == PlayerBackgroundStyle::ANIMATED_GRADIENT,
                    scrim_alpha: 0.56,
                    mirror_seam: 0.0,
                    mirror_fade_start: 0.0,
                    fallback_rgb: [
                        c.primary_container.r,
                        c.primary_container.g,
                        c.primary_container.b,
                        1.0,
                    ],
                })
            } else {
                let pc = c.primary_container;
                let sc = c.secondary_container;
                let phase = if bg_style == PlayerBackgroundStyle::ANIMATED_GRADIENT {
                    0.5 + 0.5 * (state.elapsed_secs * 0.45).sin()
                } else {
                    0.25
                };
                let r = (pc.r * (0.42 + 0.14 * phase) + sc.r * 0.16).clamp(0.0, 1.0);
                let g = (pc.g * (0.42 + 0.14 * phase) + sc.g * 0.16).clamp(0.0, 1.0);
                let b = (pc.b * (0.42 + 0.14 * phase) + sc.b * 0.16).clamp(0.0, 1.0);
                container(Space::new())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(Color::from_rgb(r, g, b))),
                        ..Default::default()
                    })
                    .into()
            }
        }
        PlayerBackgroundStyle::BLURRED_ARTWORK | PlayerBackgroundStyle::LIQUID => {
            if state.software_renderer {
                if let Some(ref h) = state.current_preblurred_img {
                    stack![
                        image(h.clone())
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .content_fit(iced::ContentFit::Cover),
                        container(Space::new())
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .style(|_| container::Style {
                                background: Some(Background::Color(Color {
                                    a: 0.45,
                                    r: 0.0,
                                    g: 0.0,
                                    b: 0.0,
                                })),
                                ..Default::default()
                            }),
                    ]
                    .into()
                } else {
                    container(Space::new())
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .style(surface_container_style(c.primary_container, 0.0))
                        .into()
                }
            } else {
                liquid_artwork_shader(ArtworkShaderProgram {
                    current: state.current_preblurred.clone(),
                    previous: state.previous_preblurred.clone(),
                    elapsed_secs: state.elapsed_secs,
                    crossfade: state.artwork_crossfade,
                    liquid_mode: bg_style == PlayerBackgroundStyle::LIQUID,
                    scrim_alpha: 0.45,
                    mirror_seam: 0.0,
                    mirror_fade_start: 0.0,
                    fallback_rgb: [c.surface.r, c.surface.g, c.surface.b, 1.0],
                })
            }
        }
    };

    let fg = if bg_style == PlayerBackgroundStyle::SOLID {
        c.on_surface
    } else {
        Color::WHITE
    };
    let fg_muted = Color { a: 0.72, ..fg };

    let song = state.current_song();
    let title = song
        .and_then(|s| {
            s.custom_title
                .as_deref()
                .filter(|t| !t.is_empty())
                .or(Some(&s.title))
        })
        .unwrap_or("Nothing Playing");
    let artist = song
        .map(|s| {
            s.custom_artist
                .as_deref()
                .filter(|a| !a.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| {
                    s.artists
                        .iter()
                        .map(|a| a.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                })
        })
        .unwrap_or_default();

    let thumb = song.and_then(|s| state.cover_for_song_hq(s));

    let custom_frame = !state.ctrl.settings.enable_system_window_frame() && !state.main_fullscreen;
    let pill_bg = mix_color(c.surface_container_low, c.surface_container_highest, 0.50);
    let fg_main = if bg_style == PlayerBackgroundStyle::SOLID {
        c.on_surface
    } else {
        fg
    };

    let mut top_controls = row![
        button(render_icon(Icon::Back, 18.0, fg_main))
            .padding([8, 10])
            .style(ghost_btn(c.clone(), 16.0))
            .on_press(Message::ToggleFullscreenPlayer),
        mouse_area(Space::new().width(Length::Fill).height(Length::Fixed(34.0)))
            .on_press(Message::DragMainWindow)
            .on_double_click(Message::ToggleMaximizeMainWindow),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .padding([10, 18]);

    if custom_frame {
        top_controls = top_controls
            .push(
                button(render_icon(Icon::Minimize, 15.0, fg_main))
                    .padding([6, 10])
                    .style(ghost_btn(c.clone(), 6.0))
                    .on_press(Message::MinimizeMainWindow),
            )
            .push(
                button(render_icon(Icon::Maximize, 14.0, fg_main))
                    .padding([6, 10])
                    .style(ghost_btn(c.clone(), 6.0))
                    .on_press(Message::ToggleMaximizeMainWindow),
            )
            .push(
                button(render_icon(Icon::Close, 15.0, fg_main))
                    .padding([6, 10])
                    .style(danger_btn(c.clone(), 6.0))
                    .on_press(Message::CloseMainWindow),
            );
    }

    let art_size = if state.right_panel == RightPanelMode::Closed {
        388.0
    } else {
        290.0
    };
    let media_display: Element<'a, Message> = if state.video_mode_active
        && let Some(ref vframe) = state.video_frame
    {
        container(
            image(vframe.clone())
                .width(Length::Fixed(art_size * 1.35))
                .height(Length::Fixed(art_size * 0.76))
                .content_fit(iced::ContentFit::Contain),
        )
        .clip(true)
        .style(surface_container_style(Color::BLACK, 18.0))
        .into()
    } else {
        cover_art_widget(thumb, art_size, 18.0, title, c)
    };

    let liked = song.is_some_and(|s| {
        state
            .lib_songs
            .iter()
            .any(|db_s| db_s.song.id == s.id && db_s.song.liked)
    });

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

    let queue_active = state.right_panel == RightPanelMode::Queue;
    let lyrics_active = state.right_panel == RightPanelMode::Lyrics;
    let muted = state.volume <= 0.001;
    let cast_active = state.active_cast_device.is_some();

    let title_row = row![
        column![
            container(
                text(crate::widgets::ellipsize(title, 30))
                    .size(28)
                    .font(ui_font_weight(iced::font::Weight::Semibold))
                    .wrapping(text::Wrapping::None)
                    .color(fg),
            )
            .clip(true),
            container(
                text(crate::widgets::ellipsize(&artist, 40))
                    .size(14)
                    .wrapping(text::Wrapping::None)
                    .color(fg_muted),
            )
            .clip(true),
        ]
        .spacing(4)
        .width(Length::Fill),
        Space::new().width(Length::Fixed(12.0)),
        row![
            button(render_icon(Icon::Share, 17.0, fg))
                .padding([10, 12])
                .style(connected_pill_btn(
                    pill_bg,
                    fg,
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
                if liked { c.primary } else { fg },
            ))
            .padding([10, 12])
            .style(connected_pill_btn(
                pill_bg,
                if liked { c.primary } else { fg },
                iced::border::Radius {
                    top_left: 4.0,
                    top_right: 20.0,
                    bottom_right: 20.0,
                    bottom_left: 4.0,
                },
            ))
            .on_press_maybe(song.cloned().map(Message::ToggleLikeSong)),
        ]
        .spacing(2),
    ]
    .align_y(Alignment::Center);

    let controls_col = column![
        title_row,
        Space::new().height(Length::Fixed(16.0)),
        column![
            seek_slider(SeekSliderWidget {
                progress: frac,
                style: slider_style,
                thickness: 6.5,
                phase_radians: state.slider_phase,
                wave_amplitude: state.wave_amplitude_anim,
                active_color: c.primary,
                track_color: Color { a: 0.28, ..fg },
                on_seek: Message::SeekFraction,
            }),
            row![
                text(format_duration_ms(pos_ms)).size(11).color(fg_muted),
                Space::new().width(Length::Fill),
                text(format_duration_ms(dur_ms)).size(11).color(fg_muted),
            ],
        ]
        .spacing(4),
        Space::new().height(Length::Fixed(14.0)),
        row![
            button(
                container(render_icon(Icon::SkipPrevious, 22.0, fg))
                    .width(Length::Fixed(52.0))
                    .height(Length::Fixed(52.0))
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
            )
            .padding(0)
            .style(connected_pill_btn(pill_bg, fg, 26.0.into()))
            .on_press(Message::PreviousTrack),
            button(
                container(if state.stream_loading {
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
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .into()
                })
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fixed(58.0))
            .padding([0, 28])
            .style(crate::theme::expressive_play_btn(
                c.clone(),
                state.play_morph_anim,
                29.0,
            ))
            .on_press(Message::PlayPause),
            button(
                container(render_icon(Icon::SkipNext, 22.0, fg))
                    .width(Length::Fixed(52.0))
                    .height(Length::Fixed(52.0))
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
            )
            .padding(0)
            .style(connected_pill_btn(pill_bg, fg, 26.0.into()))
            .on_press(Message::NextTrack),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
        Space::new().height(Length::Fixed(16.0)),
        row![
            row![
                connected_player_pill(
                    Icon::Queue,
                    queue_active,
                    c,
                    fg,
                    pill_bg,
                    iced::border::Radius {
                        top_left: 18.0,
                        top_right: 4.0,
                        bottom_right: 4.0,
                        bottom_left: 18.0,
                    },
                    Message::SetRightPanel(if queue_active {
                        RightPanelMode::Closed
                    } else {
                        RightPanelMode::Queue
                    }),
                ),
                connected_player_pill(
                    Icon::Lyrics,
                    lyrics_active,
                    c,
                    fg,
                    pill_bg,
                    4.0.into(),
                    Message::SetRightPanel(if lyrics_active {
                        RightPanelMode::Closed
                    } else {
                        RightPanelMode::Lyrics
                    }),
                ),
                connected_player_pill(
                    Icon::Shuffle,
                    state.is_shuffled,
                    c,
                    fg,
                    pill_bg,
                    4.0.into(),
                    Message::ToggleShuffle,
                ),
                connected_player_pill(
                    if state.repeat_mode == RepeatMode::ONE {
                        Icon::RepeatOne
                    } else {
                        Icon::Repeat
                    },
                    state.repeat_mode != RepeatMode::OFF,
                    c,
                    fg,
                    pill_bg,
                    4.0.into(),
                    Message::CycleRepeat,
                ),
                connected_player_pill(
                    if muted {
                        Icon::VolumeMute
                    } else {
                        Icon::VolumeUp
                    },
                    muted,
                    c,
                    fg,
                    pill_bg,
                    4.0.into(),
                    Message::ToggleMute,
                ),
                connected_player_pill(
                    Icon::Cast,
                    cast_active,
                    c,
                    fg,
                    pill_bg,
                    4.0.into(),
                    Message::OpenModal(ModalOverlay::CastPicker),
                ),
                connected_player_pill(
                    Icon::Video,
                    state.video_mode_active,
                    c,
                    fg,
                    pill_bg,
                    4.0.into(),
                    Message::ToggleVideoMode,
                ),
                connected_player_pill(
                    Icon::Fullscreen,
                    state.main_fullscreen,
                    c,
                    fg,
                    pill_bg,
                    iced::border::Radius {
                        top_left: 4.0,
                        top_right: 18.0,
                        bottom_right: 18.0,
                        bottom_left: 4.0,
                    },
                    Message::ToggleNativeFullscreen,
                ),
            ]
            .spacing(2),
            Space::new().width(Length::Fill),
            button(
                container(render_icon(Icon::MoreVert, 17.0, fg))
                    .width(Length::Fixed(40.0))
                    .height(Length::Fixed(40.0))
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
            )
            .padding(0)
            .style(connected_pill_btn(pill_bg, fg, 20.0.into()))
            .on_press(Message::SetMoreMenuOpen(!state.more_menu_open)),
        ]
        .align_y(Alignment::Center),
    ]
    .max_width(470.0)
    .width(Length::Fill);

    let split_body: Element<'a, Message> = match state.right_panel {
        RightPanelMode::Closed => container(
            container(
                row![
                    container(media_display)
                        .width(Length::FillPortion(5))
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center),
                    container(controls_col)
                        .width(Length::FillPortion(5))
                        .align_x(Alignment::Start)
                        .align_y(Alignment::Center)
                        .padding([0, 24]),
                ]
                .spacing(28)
                .align_y(Alignment::Center),
            )
            .max_width(1080.0),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .padding([12, 32])
        .into(),
        RightPanelMode::Queue => row![
            container(
                column![
                    media_display,
                    Space::new().height(Length::Fixed(18.0)),
                    controls_col
                ]
                .align_x(Alignment::Center)
                .max_width(480.0),
            )
            .width(Length::FillPortion(5))
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .padding(20),
            container(view_queue_list_content(state, c, fg, fg_muted))
                .width(Length::FillPortion(4))
                .height(Length::Fill)
                .padding(20),
        ]
        .into(),
        RightPanelMode::Lyrics => row![
            container(
                column![
                    media_display,
                    Space::new().height(Length::Fixed(18.0)),
                    controls_col
                ]
                .align_x(Alignment::Center)
                .max_width(480.0),
            )
            .width(Length::FillPortion(5))
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .padding(20),
            container(view_lyrics_content(state, c, fg, fg_muted))
                .width(Length::FillPortion(4))
                .height(Length::Fill)
                .padding(20),
        ]
        .into(),
    };

    let fg_layer = column![top_controls, split_body].height(Length::Fill);
    stack![background, fg_layer]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

pub fn view_queue_side_sheet<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
) -> Element<'a, Message> {
    container(view_queue_list_content(
        state,
        c,
        c.on_surface,
        c.on_surface_variant,
    ))
    .width(Length::Fixed(340.0))
    .height(Length::Fill)
    .padding(12)
    .style(surface_container_style(c.surface_container_low, 0.0))
    .into()
}

pub fn view_lyrics_side_sheet<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
) -> Element<'a, Message> {
    container(view_lyrics_content(
        state,
        c,
        c.on_surface,
        c.on_surface_variant,
    ))
    .width(Length::Fixed(360.0))
    .height(Length::Fill)
    .padding(12)
    .style(surface_container_style(c.surface_container_low, 0.0))
    .into()
}

fn view_queue_list_content<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
    fg: Color,
    fg_muted: Color,
) -> Element<'a, Message> {
    let header = row![
        text(format!("Queue ({})", state.queue_entries.len()))
            .size(16)
            .color(fg),
        Space::new().width(Length::Fill),
        button(render_icon(
            if state.queue_locked {
                Icon::Lock
            } else {
                Icon::LockOpen
            },
            16.0,
            if state.queue_locked {
                c.primary
            } else {
                fg_muted
            },
        ))
        .padding(6)
        .style(ghost_btn(c.clone(), 8.0))
        .on_press(Message::ToggleQueueLock),
        button(text("Clear").size(12).color(fg_muted))
            .padding([4, 8])
            .style(danger_btn(c.clone(), 8.0))
            .on_press(Message::ClearQueue),
    ]
    .align_y(Alignment::Center);

    let mut list = Column::new().spacing(6);
    for (idx, entry) in state.queue_entries.iter().enumerate() {
        let active = state.current_queue_idx == Some(idx);
        let artists = entry
            .song
            .artists
            .iter()
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let thumb = state.cover_for_song(&entry.song);
        let q_lead: Element<'a, Message> =
            if active && (state.telemetry.is_playing || state.stream_loading) {
                if state.stream_loading {
                    loading_spinner(16.0, c.primary, state.spin_phase)
                } else {
                    equalizer_bars_widget(
                        16.0,
                        c.primary,
                        state.spin_phase,
                        state.telemetry.is_playing,
                    )
                }
            } else {
                cover_art_widget(thumb, 38.0, 6.0, &entry.song.title, c)
            };
        list = list.push(
            container(
                row![
                    mouse_area(
                        row![
                            q_lead,
                            Space::new().width(Length::Fixed(8.0)),
                            container(
                                column![
                                    text(crate::widgets::ellipsize(&entry.song.title, 34))
                                        .size(13)
                                        .wrapping(text::Wrapping::None)
                                        .color(if active { c.primary } else { fg }),
                                    text(crate::widgets::ellipsize(&artists, 36))
                                        .size(11)
                                        .wrapping(text::Wrapping::None)
                                        .color(fg_muted),
                                ]
                                .spacing(2)
                                .width(Length::Fill),
                            )
                            .width(Length::Fill)
                            .clip(true),
                        ]
                        .align_y(Alignment::Center)
                        .width(Length::Fill),
                    )
                    .interaction(iced::mouse::Interaction::Pointer)
                    .on_press(Message::JumpToQueueIndex(idx)),
                    button(text("^").size(11).color(fg_muted))
                        .padding([3, 6])
                        .style(ghost_btn(c.clone(), 6.0))
                        .on_press_maybe((idx > 0).then(|| Message::MoveQueueItem(idx, idx - 1)),),
                    button(text("v").size(11).color(fg_muted))
                        .padding([3, 6])
                        .style(ghost_btn(c.clone(), 6.0))
                        .on_press_maybe(
                            (idx + 1 < state.queue_entries.len())
                                .then(|| Message::MoveQueueItem(idx, idx + 1)),
                        ),
                    button(render_icon(Icon::Close, 14.0, fg_muted))
                        .padding(4)
                        .style(danger_btn(c.clone(), 6.0))
                        .on_press(Message::RemoveQueueIndex(idx)),
                ]
                .align_y(Alignment::Center)
                .padding([6, 8]),
            )
            .style(surface_container_style(
                if active {
                    Color {
                        a: 0.24,
                        ..c.primary
                    }
                } else {
                    Color { a: 0.08, ..fg }
                },
                10.0,
            )),
        );
    }

    column![
        header,
        Space::new().height(Length::Fixed(8.0)),
        scrollable(list)
            .height(Length::Fill)
            .style(thin_scrollable_style(c.clone())),
    ]
    .height(Length::Fill)
    .into()
}

fn view_lyrics_content<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
    fg: Color,
    fg_muted: Color,
) -> Element<'a, Message> {
    let track_offset_ms = state
        .current_lyrics
        .as_ref()
        .map(|l| l.offset_ms)
        .unwrap_or(0);
    let global_offset_ms = state
        .ctrl
        .settings
        .get_i32(metrolist_settings::keys::GLOBAL_LYRICS_OFFSET_MS, 0);
    let total_offset_ms = track_offset_ms + global_offset_ms;
    let provider_lbl = state
        .current_lyrics
        .as_ref()
        .map(|l| l.provider.as_str())
        .unwrap_or("None");

    let header = column![
        row![
            text("Lyrics")
                .size(18)
                .font(ui_font_weight(iced::font::Weight::Semibold))
                .color(fg),
            Space::new().width(Length::Fill),
            button(
                text(if state.lyrics_auto_sync {
                    "Synced"
                } else {
                    "Sync"
                })
                .size(11)
                .font(ui_font_weight(iced::font::Weight::Semibold))
                .color(if state.lyrics_auto_sync {
                    c.on_primary
                } else {
                    fg
                }),
            )
            .padding([5, 11])
            .style(connected_pill_btn(
                if state.lyrics_auto_sync {
                    c.primary
                } else {
                    c.surface_container_highest
                },
                if state.lyrics_auto_sync {
                    c.on_primary
                } else {
                    fg
                },
                12.0.into(),
            ))
            .on_press(if state.lyrics_auto_sync {
                Message::ResyncLyricsScroll
            } else {
                Message::ToggleLyricsAutoSync
            }),
            button(text("Translate").size(11).color(fg))
                .padding([5, 9])
                .style(tonal_btn(c.clone(), false, 10.0))
                .on_press(Message::RequestTranslateLyrics),
            button(render_icon(Icon::Refresh, 15.0, fg_muted))
                .padding(5)
                .style(ghost_btn(c.clone(), 8.0))
                .on_press(Message::RefreshLyrics),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
        row![
            text(provider_lbl).size(11).color(fg_muted),
            Space::new().width(Length::Fill),
            button(text("-100ms").size(10).color(fg))
                .padding([3, 7])
                .style(tonal_btn(c.clone(), false, 7.0))
                .on_press(Message::AdjustLyricsOffset(-100)),
            button(
                text(format!("{total_offset_ms:+}ms"))
                    .size(10)
                    .font(ui_font_weight(iced::font::Weight::Medium))
                    .color(if global_offset_ms == 0 {
                        fg_muted
                    } else {
                        c.primary
                    }),
            )
            .padding([3, 7])
            .style(ghost_btn(c.clone(), 7.0))
            .on_press(Message::ResetLyricsOffset),
            button(text("+100ms").size(10).color(fg))
                .padding([3, 7])
                .style(tonal_btn(c.clone(), false, 7.0))
                .on_press(Message::AdjustLyricsOffset(100)),
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    ]
    .spacing(6);

    let pos_ms = state.telemetry.position_ms + i64::from(total_offset_ms);
    let active_idx = if state.lyrics_timing == metrolist_lyrics::LyricsTimingKind::Plain {
        None
    } else {
        state
            .parsed_lyrics
            .iter()
            .enumerate()
            .rfind(|(_, l)| pos_ms >= l.time)
            .map(|(i, _)| i)
    };
    let line_t = smooth_cubic_out(state.lyrics_line_anim);

    let mut body = Column::new().spacing(8).padding([12, 6]);
    if state.lyrics_loading {
        body = body.push(loading_indicator_row(
            c,
            "Fetching synced lyrics...",
            state.spin_phase,
        ));
    } else if state.parsed_lyrics.is_empty() {
        body = body.push(
            text("No lyrics available for this track.")
                .size(14)
                .color(fg_muted),
        );
    } else {
        let len = state.parsed_lyrics.len();
        for (i, line) in state.parsed_lyrics.iter().enumerate() {
            let is_active = active_idx == Some(i);
            let dist = active_idx.map(|ai| ai.abs_diff(i)).unwrap_or(0);
            let base_alpha = if is_active {
                0.78 + 0.22 * line_t
            } else {
                match dist {
                    1 => 0.64,
                    2 => 0.42,
                    _ => 0.26,
                }
            };
            let line_color = Color {
                a: base_alpha,
                ..(if is_active { fg } else { fg_muted })
            };
            let font_sz = if is_active { 17.0 + 5.0 * line_t } else { 15.0 };
            let next_time = state
                .parsed_lyrics
                .get(i + 1)
                .map(|nl| nl.time)
                .unwrap_or_else(|| (line.time + 4000).max(state.telemetry.duration_ms));
            let line_content: Element<'a, Message> = if is_active {
                let mut words_row = iced::widget::Row::new()
                    .spacing(5)
                    .align_y(Alignment::Center);
                let make_word = |tok: &str, w_start: i64, w_end: i64| -> Element<'a, Message> {
                    let is_cur = pos_ms >= w_start && pos_ms < w_end;
                    let is_past = pos_ms >= w_end;
                    let w_color = if is_cur {
                        c.primary
                    } else if is_past {
                        fg
                    } else {
                        Color { a: 0.48, ..fg }
                    };
                    if is_cur {
                        container(
                            text(tok.to_string())
                                .size(20.0 + 3.0 * line_t)
                                .font(ui_font_weight(iced::font::Weight::Bold))
                                .color(w_color),
                        )
                        .padding([1, 6])
                        .style(surface_container_style(
                            Color {
                                a: 0.22 * line_t,
                                ..c.primary
                            },
                            9.0,
                        ))
                        .into()
                    } else {
                        text(tok.to_string())
                            .size(19.0 + 2.0 * line_t)
                            .font(ui_font_weight(if is_past {
                                iced::font::Weight::Bold
                            } else {
                                iced::font::Weight::Medium
                            }))
                            .color(w_color)
                            .into()
                    }
                };
                if let Some(ref ws) = line.words
                    && !ws.is_empty()
                {
                    for w in ws {
                        let start_ms = (w.start_time * 1000.0).round() as i64;
                        let end_ms = ((w.end_time * 1000.0).round() as i64).max(start_ms + 80);
                        let tok = w.text.trim();
                        if !tok.is_empty() {
                            words_row = words_row.push(make_word(tok, start_ms, end_ms));
                        }
                    }
                } else {
                    // Character-weighted smooth word-by-word interpolation for line-synced LRC tracks.
                    let tokens: Vec<&str> = line.text.split_whitespace().collect();
                    if tokens.is_empty() {
                        words_row = words_row.push(
                            text(&line.text)
                                .size(font_sz)
                                .font(ui_font_weight(iced::font::Weight::Bold))
                                .color(fg),
                        );
                    } else {
                        let line_span = (next_time - line.time).max(300) as f32;
                        let total_chars: f32 = tokens
                            .iter()
                            .map(|t| (t.chars().count() as f32).max(1.0) + 0.6)
                            .sum();
                        let mut acc = 0.0f32;
                        for tok in tokens {
                            let w_weight = (tok.chars().count() as f32).max(1.0) + 0.6;
                            let w_start = line.time + ((acc / total_chars) * line_span) as i64;
                            acc += w_weight;
                            let w_end = line.time + ((acc / total_chars) * line_span) as i64;
                            words_row = words_row.push(make_word(tok, w_start, w_end));
                        }
                    }
                }
                words_row.wrap().into()
            } else {
                text(&line.text)
                    .size(font_sz)
                    .font(ui_font_weight(iced::font::Weight::Medium))
                    .color(line_color)
                    .into()
            };

            let mut lcol = Column::new().spacing(4);
            lcol = lcol.push(line_content);
            if let Some(ref rom) = line.romanized_text
                && !rom.trim().is_empty()
            {
                lcol = lcol.push(text(rom).size(12).color(Color {
                    a: (base_alpha * 0.85).clamp(0.18, 0.9),
                    ..fg_muted
                }));
            }
            if let Some(tr) = state
                .translated_lyrics_lines
                .get(i)
                .or(line.translated_text.as_ref())
                && !tr.trim().is_empty()
            {
                lcol = lcol.push(text(tr).size(12).color(Color {
                    a: (base_alpha * 0.95).clamp(0.22, 1.0),
                    ..c.secondary
                }));
            }

            if is_active {
                let span = (next_time - line.time).max(1) as f32;
                let line_prog = ((pos_ms - line.time) as f32 / span).clamp(0.0, 1.0);
                let fill_portion = (line_prog * 100.0).round().clamp(1.0, 100.0) as u16;
                let rem_portion = 100u16.saturating_sub(fill_portion);
                let bar_row = if rem_portion > 0 {
                    row![
                        container(Space::new().height(Length::Fixed(3.5)))
                            .width(Length::FillPortion(fill_portion))
                            .style(surface_container_style(c.primary, 2.0)),
                        container(Space::new().height(Length::Fixed(3.5)))
                            .width(Length::FillPortion(rem_portion))
                            .style(surface_container_style(
                                Color {
                                    a: 0.16,
                                    ..c.primary
                                },
                                2.0,
                            )),
                    ]
                    .width(Length::Fill)
                } else {
                    row![
                        container(Space::new().height(Length::Fixed(3.5)))
                            .width(Length::Fill)
                            .style(surface_container_style(c.primary, 2.0)),
                    ]
                    .width(Length::Fill)
                };
                lcol = lcol.push(Space::new().height(Length::Fixed(4.0)));
                lcol = lcol.push(bar_row);
            }

            let slide_top = if is_active {
                10.0 + (1.0 - line_t) * 6.0
            } else {
                5.0
            };
            let bubble_bg = if is_active {
                Color {
                    a: 0.20 * line_t,
                    ..c.primary
                }
            } else {
                Color::TRANSPARENT
            };
            let bubble_border = if is_active {
                Color {
                    a: 0.36 * line_t,
                    ..c.primary
                }
            } else {
                Color::TRANSPARENT
            };
            let card = container(lcol)
                .width(Length::Fill)
                .padding(iced::Padding {
                    top: slide_top,
                    right: 16.0,
                    bottom: if is_active { 12.0 } else { 5.0 },
                    left: 16.0,
                })
                .style(move |_| container::Style {
                    background: Some(Background::Color(bubble_bg)),
                    border: iced::Border {
                        color: bubble_border,
                        width: if is_active { 1.0 } else { 0.0 },
                        radius: 20.0.into(),
                    },
                    ..Default::default()
                });
            body = body.push(
                mouse_area(card)
                    .interaction(iced::mouse::Interaction::Pointer)
                    .on_press(Message::SeekToMs(
                        (line.time - i64::from(total_offset_ms)).max(0),
                    )),
            );
            if i + 1 == len {
                body = body.push(Space::new().height(Length::Fixed(180.0)));
            }
        }
    }

    column![
        header,
        Space::new().height(Length::Fixed(8.0)),
        scrollable(body)
            .id("lyrics-scroll")
            .height(Length::Fill)
            .style(thin_scrollable_style(c.clone())),
    ]
    .height(Length::Fill)
    .into()
}

fn connected_player_pill<'a>(
    icon: Icon,
    active: bool,
    c: &MetroColors,
    fg: Color,
    pill_bg: Color,
    radius: iced::border::Radius,
    msg: Message,
) -> Element<'a, Message> {
    let icon_color = if active { c.on_primary } else { fg };
    let bg = if active { c.primary } else { pill_bg };
    button(render_icon(icon, 16.0, icon_color))
        .padding([11, 13])
        .style(connected_pill_btn(bg, icon_color, radius))
        .on_press(msg)
        .into()
}
