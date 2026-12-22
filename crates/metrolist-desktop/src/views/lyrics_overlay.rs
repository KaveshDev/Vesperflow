use iced::widget::{Row, Space, button, column, container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length};
use metrolist_settings::keys::{
    LYRICS_OVERLAY_CLICK_THROUGH, LYRICS_OVERLAY_FONT_SCALE, LYRICS_OVERLAY_OPACITY,
};

use crate::icons::{Icon, render_icon};
use crate::state::{DesktopAppState, Message};
use crate::theme::{MetroColors, ghost_btn, mix_color};

/// Always-on-top translucent Desktop Lyrics overlay window.
/// Renders synced line + word-level karaoke highlighting, subtle line progress, and compact transport controls.
pub fn view_lyrics_overlay_window<'a>(state: &'a DesktopAppState) -> Element<'a, Message> {
    let c = MetroColors::from(&state.active_scheme);
    let opacity = state
        .ctrl
        .settings
        .get_f32(LYRICS_OVERLAY_OPACITY, 0.84)
        .clamp(0.25, 0.98);
    let scale = state
        .ctrl
        .settings
        .get_f32(LYRICS_OVERLAY_FONT_SCALE, 1.0)
        .clamp(0.75, 1.75);
    let click_through = state
        .ctrl
        .settings
        .get_bool(LYRICS_OVERLAY_CLICK_THROUGH, false);

    let offset_ms = state
        .current_lyrics
        .as_ref()
        .map(|l| l.offset_ms)
        .unwrap_or_else(|| {
            state
                .ctrl
                .settings
                .get_i32(metrolist_settings::keys::GLOBAL_LYRICS_OFFSET_MS, 0)
        });
    let pos_ms = state.telemetry.position_ms + i64::from(offset_ms);

    let is_plain = state.lyrics_timing == metrolist_lyrics::LyricsTimingKind::Plain;
    let active_idx_opt = if state.parsed_lyrics.is_empty() {
        None
    } else if is_plain {
        let len = state.parsed_lyrics.len();
        let dur_ms = state.telemetry.duration_ms.max(1);
        let ratio = (state.telemetry.position_ms.max(0) as f64 / dur_ms as f64).clamp(0.0, 0.999);
        Some(((ratio * len as f64) as usize).min(len - 1))
    } else {
        Some(
            state
                .parsed_lyrics
                .iter()
                .rposition(|l| pos_ms >= l.time)
                .unwrap_or(0),
        )
    };

    let (prev_line, active_entry_opt, next_line, line_progress) =
        if let Some(active_idx) = active_idx_opt {
            let prev = if active_idx > 0 {
                state
                    .parsed_lyrics
                    .get(active_idx - 1)
                    .map(|l| l.text.trim())
                    .filter(|s| !s.is_empty())
                    .unwrap_or("")
                    .to_string()
            } else {
                String::new()
            };
            let cur_entry = state.parsed_lyrics.get(active_idx);
            let nxt = state
                .parsed_lyrics
                .get(active_idx + 1)
                .map(|l| l.text.trim())
                .filter(|s| !s.is_empty())
                .unwrap_or("")
                .to_string();

            let progress = if is_plain {
                let dur_ms = state.telemetry.duration_ms.max(1);
                (state.telemetry.position_ms.max(0) as f32 / dur_ms as f32).clamp(0.0, 1.0)
            } else if let Some(cur) = cur_entry {
                let end_ms = state
                    .parsed_lyrics
                    .get(active_idx + 1)
                    .map(|n| n.time)
                    .unwrap_or(cur.time + 4000)
                    .max(cur.time + 400);
                ((pos_ms - cur.time) as f32 / (end_ms - cur.time) as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };

            (prev, cur_entry, nxt, progress)
        } else {
            let next_hint = if state.current_song().is_some() && !state.lyrics_loading {
                "No synced lyrics available for this track".to_string()
            } else {
                "Play a track to display live synced lyrics".to_string()
            };
            (String::new(), None, next_hint, 0.0)
        };

    let song_label = state
        .current_song()
        .map(|s| s.title.as_str())
        .unwrap_or("Desktop Lyrics");

    let header = mouse_area(
        row![
            container(
                Space::new()
                    .width(Length::Fixed(7.0))
                    .height(Length::Fixed(7.0))
            )
            .style({
                let dot = if state.telemetry.is_playing {
                    c.primary
                } else {
                    c.on_surface_variant
                };
                move |_| container::Style {
                    background: Some(Background::Color(dot)),
                    border: Border {
                        radius: 4.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            }),
            text(crate::widgets::ellipsize(song_label, 34))
                .size(11)
                .color(c.on_surface_variant),
            Space::new().width(Length::Fill),
            button(render_icon(Icon::SkipPrevious, 14.0, c.on_surface_variant))
                .padding(3)
                .style(ghost_btn(c.clone(), 6.0))
                .on_press(Message::PreviousTrack),
            button(render_icon(
                if state.telemetry.is_playing {
                    Icon::Pause
                } else {
                    Icon::Play
                },
                14.0,
                c.on_surface,
            ))
            .padding(3)
            .style(ghost_btn(c.clone(), 6.0))
            .on_press(Message::PlayPause),
            button(render_icon(Icon::SkipNext, 14.0, c.on_surface_variant))
                .padding(3)
                .style(ghost_btn(c.clone(), 6.0))
                .on_press(Message::NextTrack),
            button(render_icon(
                if click_through {
                    Icon::Lock
                } else {
                    Icon::LockOpen
                },
                14.0,
                if click_through {
                    c.primary
                } else {
                    c.on_surface_variant
                },
            ))
            .padding(4)
            .style(ghost_btn(c.clone(), 8.0))
            .on_press(Message::SetLyricsClickThrough(!click_through)),
            button(render_icon(Icon::Close, 14.0, c.on_surface))
                .padding(4)
                .style(ghost_btn(c.clone(), 8.0))
                .on_press(Message::ToggleLyricsOverlay),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .padding([6, 12]),
    )
    .interaction(iced::mouse::Interaction::Grab)
    .on_press(Message::DragLyricsWindow);

    let bg_color = Color {
        a: opacity,
        ..mix_color(c.surface_container_lowest, c.surface_container, 0.45)
    };
    let border_color = Color {
        a: 0.42,
        ..c.outline_variant
    };
    let active_fg = mix_color(c.on_surface, c.primary, 0.28);
    let active_size = (20.0 * scale).round();

    let active_line_el: Element<'a, Message> = if let Some(entry) = active_entry_opt {
        if let Some(ref words) = entry.words
            && !words.is_empty()
        {
            let mut word_row = Row::new().spacing(0).align_y(Alignment::Center);
            for w in words {
                let word_start = (w.start_time * 1000.0).round() as i64;
                let word_end = (w.end_time * 1000.0).round() as i64;
                let color = if pos_ms >= word_end {
                    mix_color(c.on_surface, c.primary, 0.45)
                } else if pos_ms >= word_start {
                    c.primary
                } else {
                    Color {
                        a: 0.62,
                        ..c.on_surface
                    }
                };
                let label = if w.has_trailing_space {
                    format!("{} ", w.text)
                } else {
                    w.text.clone()
                };
                word_row = word_row.push(text(label).size(active_size).color(color));
            }
            container(word_row.wrap())
                .width(Length::Fill)
                .align_x(Alignment::Center)
                .into()
        } else {
            let txt = entry.text.trim();
            text(if txt.is_empty() { "..." } else { txt })
                .size(active_size)
                .color(active_fg)
                .width(Length::Fill)
                .wrapping(text::Wrapping::Word)
                .align_x(Alignment::Center)
                .into()
        }
    } else {
        let fallback_title = if state.lyrics_loading {
            "Fetching synced lyrics..."
        } else {
            state
                .current_song()
                .map(|s| s.title.as_str())
                .unwrap_or("No track playing")
        };
        text(fallback_title)
            .size(active_size)
            .color(active_fg)
            .align_x(Alignment::Center)
            .into()
    };

    let progress_bar: Element<'a, Message> = if active_entry_opt.is_some() {
        let fill_w = (220.0 * line_progress).max(4.0);
        container(row![
            container(
                Space::new()
                    .width(Length::Fixed(fill_w))
                    .height(Length::Fixed(2.5))
            )
            .style({
                let p = c.primary;
                move |_| container::Style {
                    background: Some(Background::Color(p)),
                    border: Border {
                        radius: 2.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            }),
            Space::new().width(Length::Fill),
        ])
        .width(Length::Fixed(220.0))
        .height(Length::Fixed(2.5))
        .style({
            let track = Color {
                a: 0.18,
                ..c.on_surface_variant
            };
            move |_| container::Style {
                background: Some(Background::Color(track)),
                border: Border {
                    radius: 2.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        })
        .into()
    } else {
        Space::new().height(Length::Fixed(0.0)).into()
    };

    let body = column![
        header,
        column![
            if prev_line.is_empty() {
                Element::from(Space::new().height(Length::Fixed(0.0)))
            } else {
                Element::from(
                    text(prev_line)
                        .size((12.0 * scale).round())
                        .color(Color {
                            a: 0.45,
                            ..c.on_surface_variant
                        })
                        .width(Length::Fill)
                        .wrapping(text::Wrapping::Word)
                        .align_x(Alignment::Center),
                )
            },
            active_line_el,
            progress_bar,
            if next_line.is_empty() {
                Element::from(Space::new().height(Length::Fixed(0.0)))
            } else {
                Element::from(
                    text(next_line)
                        .size((13.0 * scale).round())
                        .color(Color {
                            a: 0.72,
                            ..c.on_surface_variant
                        })
                        .width(Length::Fill)
                        .wrapping(text::Wrapping::Word)
                        .align_x(Alignment::Center),
                )
            },
        ]
        .spacing(4)
        .padding(iced::Padding {
            top: 2.0,
            right: 20.0,
            bottom: 12.0,
            left: 20.0,
        })
        .width(Length::Fill)
        .align_x(Alignment::Center),
    ]
    .width(Length::Fill);

    container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(bg_color)),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 16.0.into(),
            },
            ..Default::default()
        })
        .into()
}
