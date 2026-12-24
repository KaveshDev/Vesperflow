use iced::widget::{
    Column, Row, Space, button, column, container, mouse_area, row, scrollable, stack, text,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use metrolist_core::{AppController, apply_artist_alias};
use metrolist_innertube::models::{BrowseItem, HomeSection, SearchFilter, SongItem, YTItem};

use crate::icons::{Icon, render_icon};
use crate::state::{DesktopAppState, Message, ModalOverlay, NavDestination, browse_destination};
use crate::theme::{
    MetroColors, connected_pill_btn, ghost_btn, list_row_btn, mix_color, outlined_card_style,
    surface_container_style, thin_scrollable_style, tonal_btn, ui_font_weight,
};
use crate::widgets::{
    cover_art_widget, ellipsize, format_duration_secs, hover_card, loading_indicator_row,
    pill_badge, skeleton_home_grid, skeleton_search_list, smooth_cubic_out, virtual_window_range,
};

pub fn view_home<'a>(state: &'a DesktopAppState, c: &MetroColors) -> Element<'a, Message> {
    let mut col = Column::new().spacing(20).padding(Padding {
        top: 6.0,
        right: 4.0,
        bottom: 18.0,
        left: 4.0,
    });

    let filter_cfg = metrolist_core::ContentFilterConfig::from_settings(&state.ctrl.settings);

    // Mood / Activity Filter Chips (matches Metrolist 14.2.0 top strip)
    if let Some(ref home) = state.home_page
        && !home.chips.is_empty()
    {
        let mut chip_row = Row::new().spacing(8).align_y(Alignment::Center);
        for chip in &home.chips {
            if filter_cfg.hide_podcasts && chip.title.eq_ignore_ascii_case("Podcasts") {
                continue;
            }
            let selected = state.active_home_chip.as_deref() == Some(&chip.title);
            let chip_bg = if selected {
                c.secondary_container
            } else {
                mix_color(c.background, c.surface_container_high, 0.72)
            };
            let chip_fg = if selected {
                c.on_secondary_container
            } else {
                c.on_surface
            };
            chip_row = chip_row.push(
                button(
                    text(&chip.title)
                        .size(14)
                        .font(ui_font_weight(iced::font::Weight::Medium))
                        .color(chip_fg),
                )
                .padding([9, 18])
                .style(connected_pill_btn(chip_bg, chip_fg, 14.0.into()))
                .on_press(Message::HomeChipSelected(
                    Some(chip.title.clone()),
                    chip.params.clone(),
                )),
            );
        }
        col = col.push(
            scrollable(chip_row)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new()
                        .width(0.0)
                        .margin(0.0)
                        .scroller_width(0.0),
                ))
                .style(thin_scrollable_style(c.clone())),
        );
    }

    // Build Speed dial song pool (pinned SpeedDial + unique Home songs for full 2-row grid)
    let mut sd_songs: Vec<SongItem> = Vec::new();
    let mut seen_ids = std::collections::HashSet::new();
    if let Some(ref home) = state.home_page {
        for sec in &home.sections {
            for it in &sec.items {
                if let YTItem::Song(s) = it
                    && seen_ids.insert(s.id.clone())
                {
                    sd_songs.push(s.clone());
                }
            }
        }
    }

    // Speed dial 2-row horizontal grid with 5-dot Dice shuffle tile
    let show_speed_dial = !state.speed_dial.is_empty() || !sd_songs.is_empty();
    if show_speed_dial {
        let sd_header = row![
            text("Speed dial")
                .size(30)
                .font(ui_font_weight(iced::font::Weight::Semibold))
                .color(c.primary),
            Space::new().width(Length::Fill),
            button(
                container(render_icon(Icon::Forward, 20.0, c.on_primary))
                    .width(Length::Fixed(40.0))
                    .height(Length::Fixed(40.0))
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
            )
            .padding(0)
            .style(connected_pill_btn(c.primary, c.on_primary, 20.0.into()))
            .on_press(Message::StartRandomQueue),
        ]
        .align_y(Alignment::Center);

        let tile_size = 172.0f32;
        let tile_radius = 16.0f32;

        // Build ordered tile cards (Slot 0 = 5-dot Dice card)
        let mut tiles: Vec<Element<'a, Message>> = Vec::new();
        let dot_color = mix_color(c.primary, Color::WHITE, 0.55);
        let dot = || {
            container(Space::new())
                .width(Length::Fixed(24.0))
                .height(Length::Fixed(24.0))
                .style(surface_container_style(dot_color, 12.0))
        };
        let dice_card = button(
            container(
                column![
                    row![dot(), Space::new().width(Length::Fill), dot()].width(Length::Fixed(98.0)),
                    Space::new().height(Length::Fill),
                    container(dot())
                        .width(Length::Fixed(98.0))
                        .align_x(Alignment::Center),
                    Space::new().height(Length::Fill),
                    row![dot(), Space::new().width(Length::Fill), dot()].width(Length::Fixed(98.0)),
                ]
                .height(Length::Fixed(98.0))
                .align_x(Alignment::Center),
            )
            .width(Length::Fixed(tile_size))
            .height(Length::Fixed(tile_size))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
        )
        .padding(0)
        .style(connected_pill_btn(
            c.primary_container,
            c.on_primary_container,
            tile_radius.into(),
        ))
        .on_press(Message::StartRandomQueue);
        tiles.push(dice_card.into());

        // Add pinned speed dial items first (limit 8), then fill with home songs up to 18 total
        for item in state.speed_dial.iter().take(8) {
            let thumb = item
                .thumbnail_url
                .as_deref()
                .and_then(|u| state.cover_handles.get(u).cloned());
            let nav_msg = match item.r#type.as_str() {
                "ALBUM" => NavDestination::Album {
                    id: item.id.clone(),
                    title: item.title.clone(),
                },
                "ARTIST" => NavDestination::Artist {
                    id: item.id.clone(),
                    name: item.title.clone(),
                },
                "PLAYLIST" => NavDestination::Playlist {
                    id: item.id.clone(),
                    title: item.title.clone(),
                },
                _ => NavDestination::Search(item.title.clone()),
            };
            tiles.push(speed_dial_tile(
                thumb,
                &item.title,
                c,
                Message::Navigate(nav_msg),
                Some(Message::UnpinSpeedDial(item.id.clone())),
                None,
            ));
        }

        let remaining = 18usize.saturating_sub(tiles.len());
        for song in sd_songs.iter().take(remaining) {
            let thumb = state.cover_for_song(song);
            let hkey = format!("sd:{}", song.id);
            let hover_t = smooth_cubic_out(state.hover_progress(&hkey));
            tiles.push(speed_dial_tile(
                thumb,
                &song.title,
                c,
                Message::PlaySongList {
                    songs: vec![song.clone()],
                    start_index: 0,
                    source_title: Some("Speed dial radio".into()),
                    playlist_id: Some(format!("RDAMVM{}", song.id)),
                },
                None,
                Some((hkey, hover_t)),
            ));
        }

        let mut row1 = Row::new().spacing(12);
        let mut row2 = Row::new().spacing(12);
        for (idx, tile) in tiles.into_iter().enumerate() {
            if idx % 2 == 0 {
                row1 = row1.push(tile);
            } else {
                row2 = row2.push(tile);
            }
        }

        let grid = column![row1, row2].spacing(12).padding(Padding {
            top: 0.0,
            right: 4.0,
            bottom: 8.0,
            left: 0.0,
        });
        col = col.push(
            column![
                sd_header,
                scrollable(grid)
                    .direction(scrollable::Direction::Horizontal(
                        scrollable::Scrollbar::new()
                            .width(0.0)
                            .margin(0.0)
                            .scroller_width(0.0),
                    ))
                    .style(thin_scrollable_style(c.clone())),
            ]
            .spacing(14),
        );
    }

    if state.home_loading && state.home_page.is_none() {
        col = col.push(skeleton_home_grid(c, state.elapsed_secs));
    } else if let Some(ref home) = state.home_page {
        if home.sections.is_empty() {
            col = col.push(
                container(
                    column![
                        text("No home shelves available yet")
                            .size(16)
                            .color(c.on_surface),
                        text("Check your network connection or refresh to fetch discovery music.")
                            .size(13)
                            .color(c.on_surface_variant),
                    ]
                    .spacing(6),
                )
                .padding(20),
            );
        } else {
            for sec in &home.sections {
                col = col.push(view_home_section(state, c, sec));
            }
        }
    }

    let reduce_motion = state
        .ctrl
        .settings
        .get_bool(metrolist_settings::keys::REDUCE_MOTION, false);
    let fade_t = if reduce_motion {
        1.0
    } else {
        smooth_cubic_out(state.home_fade_anim)
    };
    let content: Element<'a, Message> = scrollable(col)
        .height(Length::Fill)
        .style(thin_scrollable_style(c.clone()))
        .into();

    if fade_t < 0.999 {
        let rise_px = (1.0 - fade_t) * 16.0;
        let veil_bg = Color {
            a: (1.0 - fade_t) * 0.85,
            ..c.background
        };
        stack![
            container(
                column![Space::new().height(Length::Fixed(rise_px)), content].height(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true),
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
    }
}

fn speed_dial_tile<'a>(
    thumb: Option<iced::widget::image::Handle>,
    title: &str,
    c: &MetroColors,
    msg: Message,
    unpin_msg: Option<Message>,
    hover: Option<(String, f32)>,
) -> Element<'a, Message> {
    let size = 172.0f32;
    let radius = 16.0f32;
    let hover_t = hover.as_ref().map(|(_, t)| *t).unwrap_or(0.0);
    let scrim_alpha = 0.56 + 0.16 * hover_t;
    let scrim = container(
        text(ellipsize(title, 22))
            .size(14)
            .font(ui_font_weight(iced::font::Weight::Medium))
            .wrapping(text::Wrapping::None)
            .color(Color::WHITE),
    )
    .width(Length::Fixed(size))
    .padding(Padding {
        top: 10.0,
        right: 10.0,
        bottom: 8.0,
        left: 10.0,
    })
    .style(move |_| container::Style {
        background: Some(Background::Color(Color::from_rgba(
            0.0,
            0.0,
            0.0,
            scrim_alpha,
        ))),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: iced::border::Radius {
                top_left: 0.0,
                top_right: 0.0,
                bottom_right: radius,
                bottom_left: radius,
            },
        },
        ..Default::default()
    });

    let mut layers: Vec<Element<'a, Message>> = vec![
        cover_art_widget(thumb, size, radius, title, c),
        container(scrim)
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .align_y(iced::Bottom)
            .into(),
    ];

    if hover_t > 0.02 {
        // Metrolist-style soft white wash over the song artwork on hover
        layers.push(
            container(Space::new())
                .width(Length::Fixed(size))
                .height(Length::Fixed(size))
                .style(move |_| container::Style {
                    background: Some(Background::Color(Color::from_rgba(
                        1.0,
                        1.0,
                        1.0,
                        0.22 * hover_t,
                    ))),
                    border: Border {
                        color: Color::from_rgba(1.0, 1.0, 1.0, 0.35 * hover_t),
                        width: 1.5,
                        radius: radius.into(),
                    },
                    ..Default::default()
                })
                .into(),
        );
        let play_pill = container(render_icon(Icon::Play, 18.0, c.on_primary))
            .width(Length::Fixed(38.0))
            .height(Length::Fixed(38.0))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(surface_container_style(
                Color {
                    a: 0.94 * hover_t,
                    ..c.primary
                },
                19.0,
            ));
        layers.push(
            container(play_pill)
                .width(Length::Fixed(size))
                .height(Length::Fixed(size))
                .align_x(Alignment::End)
                .align_y(iced::Bottom)
                .padding(Padding {
                    top: 0.0,
                    right: 10.0,
                    bottom: 38.0,
                    left: 0.0,
                })
                .into(),
        );
    }

    if let Some(um) = unpin_msg {
        layers.push(
            container(
                button(render_icon(Icon::Close, 12.0, Color::WHITE))
                    .padding(4)
                    .style(connected_pill_btn(
                        Color::from_rgba(0.0, 0.0, 0.0, 0.55),
                        Color::WHITE,
                        10.0.into(),
                    ))
                    .on_press(um),
            )
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .align_x(Alignment::End)
            .align_y(iced::Top)
            .padding(6)
            .into(),
        );
    }

    let card = container(stack(layers))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .clip(true)
        .style(surface_container_style(c.surface_container, radius));

    let area = mouse_area(card)
        .interaction(iced::mouse::Interaction::Pointer)
        .on_press(msg);
    if let Some((hkey, _)) = hover {
        area.on_enter(Message::CardHoverChanged(hkey.clone(), true))
            .on_exit(Message::CardHoverChanged(hkey, false))
            .into()
    } else {
        area.into()
    }
}

pub fn view_home_section<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
    sec: &'a HomeSection,
) -> Element<'a, Message> {
    let mut header = Row::new().align_y(Alignment::Center).spacing(8);
    header = header.push(
        text(&sec.title)
            .size(22)
            .font(ui_font_weight(iced::font::Weight::Semibold))
            .color(c.on_surface),
    );
    header = header.push(Space::new().width(Length::Fill));

    let section_songs: Vec<SongItem> = sec
        .items
        .iter()
        .filter_map(|it| match it {
            YTItem::Song(s) => Some(s.clone()),
            _ => None,
        })
        .collect();
    if !section_songs.is_empty() {
        header = header.push(
            button(text("Play all").size(12))
                .padding([5, 12])
                .style(tonal_btn(c.clone(), false, 14.0))
                .on_press(Message::PlaySongList {
                    songs: section_songs,
                    start_index: 0,
                    source_title: Some(sec.title.clone()),
                    playlist_id: sec.browse_id.clone(),
                }),
        );
    }
    if let Some(ref bid) = sec.browse_id {
        header = header.push(
            button(text("More").size(12))
                .padding([5, 10])
                .style(ghost_btn(c.clone(), 12.0))
                .on_press(Message::Navigate(browse_destination(
                    bid.clone(),
                    sec.title.clone(),
                    sec.params.clone(),
                ))),
        );
    }

    let all_browse =
        !sec.items.is_empty() && sec.items.iter().all(|it| matches!(it, YTItem::Browse(_)));
    if all_browse {
        let mut grid = Column::new().spacing(10);
        for chunk in sec.items.chunks(4) {
            let mut r = Row::new().spacing(10);
            for (offset, item) in chunk.iter().enumerate() {
                if let YTItem::Browse(b) = item {
                    r = r.push(view_browse_pill_card(state, c, b, offset + sec.title.len()));
                }
            }
            grid = grid.push(r);
        }
        return column![header, grid].spacing(10).into();
    }

    let mut shelf = Row::new().spacing(12).padding(Padding {
        top: 0.0,
        right: 4.0,
        bottom: 6.0,
        left: 0.0,
    });
    for (idx, item) in sec.items.iter().enumerate() {
        shelf = shelf.push(view_yt_item_card(state, c, item, sec, idx));
    }

    column![
        header,
        scrollable(shelf)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new()
                    .width(0.0)
                    .margin(0.0)
                    .scroller_width(0.0),
            ))
            .style(thin_scrollable_style(c.clone())),
    ]
    .spacing(10)
    .into()
}

pub fn view_browse_pill_card<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
    b: &'a BrowseItem,
    seed: usize,
) -> Element<'a, Message> {
    const STRIPES: &[Color] = &[
        Color::from_rgb(0.90, 0.45, 0.45),
        Color::from_rgb(0.45, 0.72, 0.92),
        Color::from_rgb(0.48, 0.78, 0.56),
        Color::from_rgb(0.88, 0.70, 0.38),
        Color::from_rgb(0.70, 0.52, 0.88),
        Color::from_rgb(0.90, 0.55, 0.72),
    ];
    let stripe_idx = (seed + b.title.bytes().map(usize::from).sum::<usize>()) % STRIPES.len();
    let stripe = STRIPES[stripe_idx];
    let hkey = format!("browse:{}:{}", b.id, b.title);
    let t = smooth_cubic_out(state.hover_progress(&hkey));
    let bg = mix_color(c.surface_container_low, c.surface_container_high, 0.85 * t);
    let fg = c.on_surface;
    let border_col = mix_color(c.outline_variant, stripe, 0.45 * t);

    mouse_area(
        button(
            row![
                container(
                    Space::new()
                        .width(Length::Fixed(6.0))
                        .height(Length::Fixed(28.0))
                )
                .style(move |_| container::Style {
                    background: Some(Background::Color(stripe)),
                    border: Border {
                        radius: 3.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }),
                Space::new().width(Length::Fixed(10.0)),
                container(
                    text(ellipsize(&b.title, 28))
                        .size(13)
                        .wrapping(text::Wrapping::None)
                        .color(fg),
                )
                .width(Length::Fill)
                .clip(true),
                render_icon(Icon::Forward, 15.0, c.on_surface_variant),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::FillPortion(1))
        .padding([10, 12])
        .style(move |_, status| {
            let pressed = matches!(status, button::Status::Pressed);
            button::Style {
                background: Some(Background::Color(if pressed {
                    mix_color(bg, fg, 0.1)
                } else {
                    bg
                })),
                text_color: fg,
                border: Border {
                    color: border_col,
                    width: 1.0,
                    radius: 12.0.into(),
                },
                ..Default::default()
            }
        })
        .on_press(Message::Navigate(browse_destination(
            b.id.clone(),
            b.title.clone(),
            b.params.clone(),
        ))),
    )
    .on_enter(Message::CardHoverChanged(hkey.clone(), true))
    .on_exit(Message::CardHoverChanged(hkey, false))
    .into()
}

pub fn view_yt_item_card<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
    item: &'a YTItem,
    sec: &'a HomeSection,
    idx_in_sec: usize,
) -> Element<'a, Message> {
    let aliases = state.ctrl.settings.artist_name_aliases();
    let thumb = match item {
        YTItem::Song(s) => state.cover_for_song(s),
        _ => item
            .thumbnail()
            .and_then(|u| state.cover_handles.get(u).cloned()),
    };
    let title = item.title().to_string();

    let (subtitle, msg) = match item {
        YTItem::Song(s) => {
            let mut sub = s
                .artists
                .iter()
                .map(|a| apply_artist_alias(&a.name, &aliases))
                .collect::<Vec<_>>()
                .join(", ");
            if s.is_video_song() {
                sub = if sub.is_empty() {
                    "Video".into()
                } else {
                    format!("Video · {sub}")
                };
            }
            (
                sub,
                Message::PlaySongList {
                    songs: vec![s.clone()],
                    start_index: 0,
                    source_title: Some(sec.title.clone()),
                    playlist_id: (!s.is_local).then(|| format!("RDAMVM{}", s.id)),
                },
            )
        }
        YTItem::Album(a) => {
            let sub = a
                .artists
                .iter()
                .map(|x| apply_artist_alias(&x.name, &aliases))
                .collect::<Vec<_>>()
                .join(", ");
            (
                if sub.is_empty() {
                    a.subtitle.clone().unwrap_or_else(|| "Album".into())
                } else {
                    sub
                },
                Message::Navigate(NavDestination::Album {
                    id: a.id.clone(),
                    title: a.title.clone(),
                }),
            )
        }
        YTItem::Artist(a) => (
            a.subscribers.clone().unwrap_or_else(|| "Artist".into()),
            Message::Navigate(NavDestination::Artist {
                id: a.id.clone(),
                name: a.title.clone(),
            }),
        ),
        YTItem::Playlist(p) => (
            p.author.clone().unwrap_or_else(|| "Playlist".into()),
            Message::Navigate(NavDestination::Playlist {
                id: p.id.clone(),
                title: p.title.clone(),
            }),
        ),
        YTItem::Podcast(p) => (
            p.author.clone().unwrap_or_else(|| "Podcast".into()),
            Message::Navigate(NavDestination::Podcast {
                id: p.id.clone(),
                title: p.title.clone(),
            }),
        ),
        YTItem::Episode(ep) => (
            ep.author
                .as_ref()
                .map(|a| a.name.clone())
                .unwrap_or_else(|| "Episode".into()),
            Message::PlaySongList {
                songs: vec![ep.to_song_item()],
                start_index: 0,
                source_title: Some(ep.title.clone()),
                playlist_id: ep.podcast_id.clone(),
            },
        ),
        YTItem::Browse(b) => (
            "Explore".into(),
            Message::Navigate(browse_destination(
                b.id.clone(),
                b.title.clone(),
                b.params.clone(),
            )),
        ),
    };

    let art_radius = if matches!(item, YTItem::Artist(_)) {
        78.0
    } else {
        14.0
    };

    let item_pin = item.clone();
    let card_key = format!("yt:{}:{}:{idx_in_sec}", sec.title, title);
    let hover_t = state.hover_progress(&card_key);
    let art_el: Element<'a, Message> = if hover_t > 0.02 {
        stack![
            cover_art_widget(thumb, 156.0, art_radius, &title, c),
            container(Space::new())
                .width(Length::Fixed(156.0))
                .height(Length::Fixed(156.0))
                .style(move |_| container::Style {
                    background: Some(Background::Color(Color::from_rgba(
                        1.0,
                        1.0,
                        1.0,
                        0.22 * hover_t,
                    ))),
                    border: Border {
                        color: Color::from_rgba(1.0, 1.0, 1.0, 0.28 * hover_t),
                        width: 1.0,
                        radius: art_radius.into(),
                    },
                    ..Default::default()
                }),
        ]
        .into()
    } else {
        cover_art_widget(thumb, 156.0, art_radius, &title, c)
    };
    let card_content: Element<'a, Message> = column![
        mouse_area(
            column![
                art_el,
                container(
                    text(ellipsize(&title, 22))
                        .size(14)
                        .font(ui_font_weight(iced::font::Weight::Medium))
                        .wrapping(text::Wrapping::None)
                        .color(c.on_surface),
                )
                .width(Length::Fixed(156.0))
                .clip(true),
                container(
                    text(ellipsize(&subtitle, 24))
                        .size(12)
                        .wrapping(text::Wrapping::None)
                        .color(c.on_surface_variant),
                )
                .width(Length::Fixed(156.0))
                .clip(true),
            ]
            .spacing(6)
            .width(Length::Fixed(156.0)),
        )
        .interaction(iced::mouse::Interaction::Pointer)
        .on_press(msg),
        row![
            Space::new().width(Length::Fill),
            button(text("Pin").size(10).color(c.on_surface_variant))
                .padding([2, 6])
                .style(ghost_btn(c.clone(), 6.0))
                .on_press(Message::PinSpeedDial(item_pin)),
        ]
        .width(Length::Fixed(140.0)),
    ]
    .spacing(4)
    .into();

    hover_card(c, hover_t, card_key, 14.0, 10, card_content, None, true)
}

#[allow(dead_code)]
pub fn view_explore<'a>(state: &'a DesktopAppState, c: &MetroColors) -> Element<'a, Message> {
    let mut col = Column::new().spacing(18).padding([4, 8]);
    col = col.push(
        row![
            text("Explore").size(24).color(c.on_background),
            Space::new().width(Length::Fill),
            button(text("Charts").size(12))
                .padding([7, 14])
                .style(tonal_btn(c.clone(), false, 16.0))
                .on_press(Message::Navigate(NavDestination::Charts)),
        ]
        .align_y(Alignment::Center),
    );

    if let Some(ref page) = state.explore_page {
        for sec in &page.sections {
            col = col.push(view_home_section(state, c, sec));
        }
    } else {
        col = col.push(loading_indicator_row(
            c,
            "Loading Explore feed...",
            state.spin_phase,
        ));
    }

    let reduce_motion = state
        .ctrl
        .settings
        .get_bool(metrolist_settings::keys::REDUCE_MOTION, false);
    let fade_t = if reduce_motion {
        1.0
    } else {
        smooth_cubic_out(state.home_fade_anim)
    };
    let content: Element<'a, Message> = scrollable(col)
        .height(Length::Fill)
        .style(thin_scrollable_style(c.clone()))
        .into();

    if fade_t < 0.999 {
        let rise_px = (1.0 - fade_t) * 16.0;
        let veil_bg = Color {
            a: (1.0 - fade_t) * 0.85,
            ..c.background
        };
        stack![
            container(
                column![Space::new().height(Length::Fixed(rise_px)), content].height(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true),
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
    }
}

pub fn view_charts<'a>(state: &'a DesktopAppState, c: &MetroColors) -> Element<'a, Message> {
    let mut col = Column::new().spacing(18).padding([4, 8]);
    col = col.push(text("Music Charts").size(24).color(c.on_background));

    if let Some(ref page) = state.charts_page {
        for sec in &page.sections {
            col = col.push(view_home_section(state, c, sec));
        }
    } else {
        col = col.push(loading_indicator_row(
            c,
            "Loading global and regional charts...",
            state.spin_phase,
        ));
    }

    let reduce_motion = state
        .ctrl
        .settings
        .get_bool(metrolist_settings::keys::REDUCE_MOTION, false);
    let fade_t = if reduce_motion {
        1.0
    } else {
        smooth_cubic_out(state.home_fade_anim)
    };
    let content: Element<'a, Message> = scrollable(col)
        .height(Length::Fill)
        .style(thin_scrollable_style(c.clone()))
        .into();

    if fade_t < 0.999 {
        let rise_px = (1.0 - fade_t) * 16.0;
        let veil_bg = Color {
            a: (1.0 - fade_t) * 0.85,
            ..c.background
        };
        stack![
            container(
                column![Space::new().height(Length::Fixed(rise_px)), content].height(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true),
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
    }
}

pub fn view_search<'a>(state: &'a DesktopAppState, c: &MetroColors) -> Element<'a, Message> {
    let mut col = Column::new().spacing(14).padding([4, 8]);

    let title = if state.search_query.trim().is_empty() {
        "Search YouTube Music & Local Library".to_string()
    } else {
        format!("Results for \"{}\"", state.search_query)
    };
    col = col.push(text(title).size(22).color(c.on_background));

    // Filter chips row
    let mut chips = Row::new().spacing(6);
    chips = chips.push(
        button(text("All").size(12))
            .padding([6, 12])
            .style(tonal_btn(c.clone(), state.search_filter.is_none(), 16.0))
            .on_press(Message::SetSearchFilter(None)),
    );
    for &f in SearchFilter::ALL {
        let label = match f {
            SearchFilter::Song => "Songs",
            SearchFilter::Video => "Videos",
            SearchFilter::Album => "Albums",
            SearchFilter::Artist => "Artists",
            SearchFilter::FeaturedPlaylist => "Featured Playlists",
            SearchFilter::CommunityPlaylist => "Playlists",
            SearchFilter::Podcast => "Podcasts",
            SearchFilter::Episode => "Episodes",
            SearchFilter::Profile => "Profiles",
        };
        let active = state.search_filter == Some(f);
        chips = chips.push(
            button(text(label).size(12))
                .padding([6, 12])
                .style(tonal_btn(c.clone(), active, 16.0))
                .on_press(Message::SetSearchFilter(Some(f))),
        );
    }
    col = col.push(
        scrollable(chips)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new()
                    .width(0.0)
                    .margin(0.0)
                    .scroller_width(0.0),
            ))
            .style(thin_scrollable_style(c.clone())),
    );

    if state.search_query.trim().is_empty() {
        if !state.onboarding_seeds.is_empty() || !state.onboarding_genres.is_empty() {
            let mut pref_row = Row::new().spacing(8).align_y(Alignment::Center);
            pref_row = pref_row.push(text("For You:").size(12).color(c.on_surface_variant));
            for seed in state.onboarding_seeds.iter().take(6) {
                pref_row = pref_row.push(
                    button(text(&seed.title).size(12))
                        .padding([5, 10])
                        .style(tonal_btn(c.clone(), false, 14.0))
                        .on_press(Message::Navigate(NavDestination::Search(
                            seed.title.clone(),
                        ))),
                );
            }
            for genre in state.onboarding_genres.iter().take(6) {
                pref_row = pref_row.push(
                    button(text(genre).size(12))
                        .padding([5, 10])
                        .style(tonal_btn(c.clone(), false, 14.0))
                        .on_press(Message::Navigate(NavDestination::Search(format!(
                            "{genre} music"
                        )))),
                );
            }
            col = col.push(
                scrollable(pref_row)
                    .direction(scrollable::Direction::Horizontal(Default::default()))
                    .style(thin_scrollable_style(c.clone())),
            );
        }
        if !state.search_history.is_empty() {
            let mut recent_col = Column::new().spacing(4);
            recent_col = recent_col.push(
                row![
                    text("Recent searches").size(26).color(c.primary),
                    Space::new().width(Length::Fill),
                    button(render_icon(Icon::Close, 20.0, c.on_surface_variant))
                        .padding(6)
                        .style(ghost_btn(c.clone(), 16.0))
                        .on_press(Message::ClearSearchHistory),
                ]
                .align_y(Alignment::Center),
            );
            recent_col = recent_col.push(Space::new().height(Length::Fixed(6.0)));
            for q in state.search_history.iter().take(12) {
                recent_col = recent_col.push(
                    button(
                        row![
                            render_icon(Icon::History, 18.0, c.on_surface_variant),
                            Space::new().width(Length::Fixed(14.0)),
                            text(q).size(14).color(c.on_surface).width(Length::Fill),
                            render_icon(Icon::NorthWest, 16.0, c.on_surface_variant),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding([11, 10])
                    .style(ghost_btn(c.clone(), 10.0))
                    .on_press(Message::Navigate(NavDestination::Search(q.clone()))),
                );
            }
            col = col.push(recent_col);
        }
    }

    let mut enable_virtual_scroll = false;

    if state.search_loading {
        col = col.push(skeleton_search_list(c, state.elapsed_secs));
    } else if let Some(ref filtered_page) = state.search_filtered_page {
        let total_items: usize = filtered_page.sections.iter().map(|s| s.items.len()).sum();
        if total_items == 0 {
            col = col.push(
                container(
                    column![
                        text("No results found for this category")
                            .size(16)
                            .color(c.on_surface),
                        text("Try switching to All or a different filter tab.")
                            .size(13)
                            .color(c.on_surface_variant),
                    ]
                    .spacing(6),
                )
                .padding(16),
            );
        } else {
            enable_virtual_scroll = total_items > 48;
            let mut y_cursor: f32 = 96.0;
            for sec in &filtered_page.sections {
                col = col.push(view_search_items_list_windowed(
                    state,
                    c,
                    &sec.title,
                    sec.items.clone(),
                    enable_virtual_scroll.then_some(y_cursor),
                ));
                y_cursor += search_section_height(&sec.title, sec.items.len()) + 14.0;
            }
            if filtered_page.continuation.is_some() {
                if state.search_loading_more {
                    col = col.push(loading_indicator_row(
                        c,
                        "Loading more results...",
                        state.spin_phase,
                    ));
                } else {
                    col = col.push(
                        container(
                            button(text("Load more results").size(13))
                                .padding([8, 18])
                                .style(tonal_btn(c.clone(), false, 16.0))
                                .on_press(Message::LoadMoreSearch),
                        )
                        .padding([6, 0]),
                    );
                }
            }
        }
    } else if let Some(ref summary) = state.search_summary {
        let mut y_cursor: f32 = 96.0;
        let trimmed = state.search_query.trim().to_ascii_lowercase();
        let local_matches: Vec<YTItem> = if !trimmed.is_empty() {
            state
                .lib_songs
                .iter()
                .filter(|s| {
                    s.song.title.to_ascii_lowercase().contains(&trimmed)
                        || s.artists
                            .iter()
                            .any(|a| a.name.to_ascii_lowercase().contains(&trimmed))
                })
                .take(8)
                .map(|s| YTItem::Song(AppController::song_item_from_db(s)))
                .collect()
        } else {
            Vec::new()
        };
        let total_items: usize = local_matches.len()
            + summary
                .summaries
                .iter()
                .map(|g| g.items.len())
                .sum::<usize>();
        enable_virtual_scroll = total_items > 48;

        if !local_matches.is_empty() {
            let count = local_matches.len();
            col = col.push(view_search_items_list_windowed(
                state,
                c,
                "In Your Library",
                local_matches,
                enable_virtual_scroll.then_some(y_cursor),
            ));
            y_cursor += search_section_height("In Your Library", count) + 14.0;
        }

        if summary.online_search_failed {
            col = col.push(
                container(
                    row![
                        text("Online search failed. Showing saved library results if any.")
                            .size(13)
                            .color(c.error),
                        Space::new().width(Length::Fill),
                        button(text("Retry").size(12))
                            .padding([6, 12])
                            .style(tonal_btn(c.clone(), false, 12.0))
                            .on_press(Message::RefreshCurrent),
                    ]
                    .align_y(Alignment::Center),
                )
                .padding(12)
                .style(outlined_card_style(c.surface_container_low, c.error, 12.0)),
            );
            y_cursor += 64.0;
        }

        if summary.summaries.is_empty() {
            col = col.push(
                container(
                    column![
                        text("No online results found").size(16).color(c.on_surface),
                        text("Try another query or check the Songs / Videos filter tabs.")
                            .size(13)
                            .color(c.on_surface_variant),
                    ]
                    .spacing(6),
                )
                .padding(16),
            );
        } else {
            for grp in &summary.summaries {
                col = col.push(view_search_items_list_windowed(
                    state,
                    c,
                    &grp.title,
                    grp.items.clone(),
                    enable_virtual_scroll.then_some(y_cursor),
                ));
                y_cursor += search_section_height(&grp.title, grp.items.len()) + 14.0;
            }
        }
    }

    let mut scroller = scrollable(col)
        .height(Length::Fill)
        .style(thin_scrollable_style(c.clone()));
    if enable_virtual_scroll {
        let scroll_key = "search:main".to_string();
        scroller = scroller.on_scroll(move |vp| Message::ScrollChanged {
            key: scroll_key.clone(),
            offset_y: vp.absolute_offset().y,
            viewport_h: vp.bounds().height,
        });
    }
    scroller.into()
}

const SEARCH_ROW_HEIGHT: f32 = 62.0;
const SEARCH_ROW_GAP: f32 = 8.0;
const SEARCH_ROW_STRIDE: f32 = SEARCH_ROW_HEIGHT + SEARCH_ROW_GAP;
const SEARCH_HEADING_STRIDE: f32 = 30.0;

fn search_section_height(heading: &str, count: usize) -> f32 {
    let head = if heading.is_empty() {
        0.0
    } else {
        SEARCH_HEADING_STRIDE
    };
    let rows = if count == 0 {
        0.0
    } else {
        (count as f32) * SEARCH_ROW_STRIDE - SEARCH_ROW_GAP
    };
    head + rows
}

pub fn view_search_items_list<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
    heading: &'a str,
    items: &'a [YTItem],
) -> Element<'a, Message> {
    view_search_items_list_windowed(state, c, heading, items.to_vec(), None)
}

fn view_search_items_list_windowed<'a>(
    state: &'a DesktopAppState,
    c: &MetroColors,
    heading: &str,
    items: Vec<YTItem>,
    section_start_y: Option<f32>,
) -> Element<'a, Message> {
    let total = items.len();
    let head_h = if heading.is_empty() {
        0.0
    } else {
        SEARCH_HEADING_STRIDE
    };

    let (start_idx, end_idx) = if let Some(sec_y) = section_start_y {
        let scroll_y = state.scroll_offset_for("search:main");
        let vp_h = state.main_viewport_height.max(400.0);
        let body_y = sec_y + head_h;
        let rows_h = if total == 0 {
            0.0
        } else {
            (total as f32) * SEARCH_ROW_STRIDE - SEARCH_ROW_GAP
        };
        let body_end = body_y + rows_h;
        if body_end + 320.0 < scroll_y || body_y > scroll_y + vp_h + 320.0 {
            return Space::new()
                .height(Length::Fixed((head_h + rows_h).max(0.0)))
                .into();
        }
        let rel_scroll = (scroll_y - body_y).max(0.0);
        virtual_window_range(total, SEARCH_ROW_STRIDE, rel_scroll, vp_h, 5)
    } else {
        (0, total)
    };

    let mut col = Column::new().spacing(SEARCH_ROW_GAP);
    if !heading.is_empty() {
        col = col.push(
            container(text(heading.to_string()).size(16).color(c.on_surface))
                .height(Length::Fixed(22.0)),
        );
    }

    if start_idx > 0 {
        col = col.push(Space::new().height(Length::Fixed(
            ((start_idx as f32) * SEARCH_ROW_STRIDE - SEARCH_ROW_GAP).max(0.0),
        )));
    }

    let has_visible_song = items
        .iter()
        .take(end_idx)
        .skip(start_idx)
        .any(|it| matches!(it, YTItem::Song(_)));
    let songs: Vec<SongItem> = if has_visible_song {
        let mut collected = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for it in &items {
            if let YTItem::Song(s) = it
                && seen.insert(s.id.clone())
            {
                collected.push(s.clone());
            }
        }
        if let NavDestination::Search(_) = state.destination {
            if let Some(ref summary) = state.search_summary {
                for grp in &summary.summaries {
                    for it in &grp.items {
                        if let YTItem::Song(s) = it
                            && seen.insert(s.id.clone())
                        {
                            collected.push(s.clone());
                        }
                    }
                }
            } else if let Some(ref filtered) = state.search_filtered_page {
                for sec in &filtered.sections {
                    for it in &sec.items {
                        if let YTItem::Song(s) = it
                            && seen.insert(s.id.clone())
                        {
                            collected.push(s.clone());
                        }
                    }
                }
            }
        }
        collected
    } else {
        Vec::new()
    };

    for it in items.into_iter().take(end_idx).skip(start_idx) {
        let thumb = match &it {
            YTItem::Song(s) => state.cover_for_song(s),
            _ => it
                .thumbnail()
                .and_then(|u| state.cover_handles.get(u).cloned()),
        };
        match it {
            YTItem::Song(s) => {
                let s_clone = s.clone();
                let list_clone = songs.clone();
                let idx = list_clone.iter().position(|x| x.id == s.id).unwrap_or(0);
                let is_current = state.current_song().is_some_and(|cur| cur.id == s.id);
                let artists = s
                    .artists
                    .iter()
                    .map(|a| a.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                let dur = s.duration.map(format_duration_secs).unwrap_or_default();
                let mut title_row = Row::new().spacing(8).align_y(Alignment::Center);
                title_row = title_row.push(
                    text(ellipsize(&s.title, 68))
                        .size(14)
                        .wrapping(text::Wrapping::None)
                        .color(c.on_surface),
                );
                if s.is_video_song() {
                    title_row = title_row.push(pill_badge(
                        "VIDEO",
                        c.secondary_container,
                        c.on_secondary_container,
                    ));
                }
                if s.is_explicit {
                    title_row =
                        title_row.push(pill_badge("E", c.surface_container_highest, c.on_surface));
                }

                let mut text_col = Column::new().spacing(2).width(Length::Fill);
                text_col = text_col.push(container(title_row).width(Length::Fill).clip(true));

                let mut sub_row = Row::new().spacing(6).align_y(Alignment::Center);
                if !artists.is_empty() {
                    if let Some(first_art) = s.artists.first().and_then(|a| a.id.clone()) {
                        let first_name = s
                            .artists
                            .first()
                            .map(|a| a.name.clone())
                            .unwrap_or_default();
                        sub_row =
                            sub_row.push(
                                button(
                                    text(artists)
                                        .size(12)
                                        .wrapping(text::Wrapping::None)
                                        .color(c.on_surface_variant),
                                )
                                .padding(0)
                                .style(ghost_btn(c.clone(), 4.0))
                                .on_press(Message::Navigate(NavDestination::Artist {
                                    id: first_art,
                                    name: first_name,
                                })),
                            );
                    } else {
                        sub_row = sub_row.push(
                            text(artists)
                                .size(12)
                                .wrapping(text::Wrapping::None)
                                .color(c.on_surface_variant),
                        );
                    }
                }
                if let Some(ref alb) = s.album
                    && let Some(ref aid) = alb.id
                {
                    sub_row = sub_row.push(text("·").size(12).color(c.on_surface_variant));
                    sub_row = sub_row.push(
                        button(
                            text(alb.name.clone())
                                .size(12)
                                .wrapping(text::Wrapping::None)
                                .color(c.on_surface_variant),
                        )
                        .padding(0)
                        .style(ghost_btn(c.clone(), 4.0))
                        .on_press(Message::Navigate(
                            NavDestination::Album {
                                id: aid.clone(),
                                title: alb.name.clone(),
                            },
                        )),
                    );
                }
                if let Some(ref vc) = s.play_count_text {
                    sub_row = sub_row.push(
                        text(format!("· {vc}"))
                            .size(12)
                            .wrapping(text::Wrapping::None)
                            .color(c.on_surface_variant),
                    );
                }
                text_col = text_col.push(container(sub_row).width(Length::Fill).clip(true));

                let heading_str = heading.to_string();
                let row_hkey = format!("sr:{}:{}", heading_str, s_clone.id);
                let row_ht = smooth_cubic_out(state.hover_progress(&row_hkey));
                let s_next = s_clone.clone();
                let s_end = s_clone.clone();
                let s_dl = s_clone.clone();
                let s_pl = s_clone.clone();
                let (play_songs, play_idx) =
                    if matches!(state.destination, NavDestination::Search(_)) {
                        (vec![s_clone], 0)
                    } else {
                        (list_clone, idx)
                    };
                let row_thumb: Element<'a, Message> = if row_ht > 0.02 {
                    stack![
                        cover_art_widget(thumb, 46.0, 8.0, &s.title, c),
                        container(render_icon(
                            Icon::Play,
                            18.0,
                            Color::from_rgba(1.0, 1.0, 1.0, 0.95 * row_ht),
                        ))
                        .width(Length::Fixed(46.0))
                        .height(Length::Fixed(46.0))
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .style(move |_| container::Style {
                            background: Some(Background::Color(Color::from_rgba(
                                1.0,
                                1.0,
                                1.0,
                                0.24 * row_ht,
                            ))),
                            border: Border {
                                color: Color::from_rgba(1.0, 1.0, 1.0, 0.30 * row_ht),
                                width: 1.0,
                                radius: 8.0.into(),
                            },
                            ..Default::default()
                        }),
                    ]
                    .into()
                } else {
                    cover_art_widget(thumb, 46.0, 8.0, &s.title, c)
                };
                let row_content = row![
                    row_thumb,
                    Space::new().width(Length::Fixed(12.0)),
                    container(text_col).width(Length::Fill).clip(true),
                    text(dur).size(12).color(c.on_surface_variant),
                    button(render_icon(Icon::Queue, 16.0, c.on_surface_variant))
                        .padding(6)
                        .style(ghost_btn(c.clone(), 10.0))
                        .on_press(Message::EnqueueNext(s_next)),
                    button(render_icon(Icon::Add, 16.0, c.on_surface_variant))
                        .padding(6)
                        .style(ghost_btn(c.clone(), 10.0))
                        .on_press(Message::OpenModal(ModalOverlay::AddToPlaylist(Box::new(
                            s_pl
                        )))),
                    button(render_icon(Icon::Downloads, 15.0, c.on_surface_variant))
                        .padding(6)
                        .style(ghost_btn(c.clone(), 10.0))
                        .on_press(Message::DownloadSong(s_dl)),
                    button(render_icon(Icon::MoreVert, 15.0, c.on_surface_variant))
                        .padding(6)
                        .style(ghost_btn(c.clone(), 10.0))
                        .on_press(Message::EnqueueEnd(s_end)),
                ]
                .spacing(4)
                .align_y(Alignment::Center);
                col = col.push(
                    mouse_area(
                        button(row_content)
                            .width(Length::Fill)
                            .height(Length::Fixed(SEARCH_ROW_HEIGHT))
                            .padding([6, 10])
                            .style(list_row_btn(c.clone(), is_current, 10.0))
                            .on_press(Message::PlaySongList {
                                songs: play_songs,
                                start_index: play_idx,
                                source_title: Some(heading_str),
                                playlist_id: None,
                            }),
                    )
                    .on_enter(Message::CardHoverChanged(row_hkey.clone(), true))
                    .on_exit(Message::CardHoverChanged(row_hkey, false)),
                );
            }
            YTItem::Album(a) => {
                let mut sub_parts = vec!["Album".to_string()];
                if !a.artists.is_empty() {
                    sub_parts.push(
                        a.artists
                            .iter()
                            .map(|x| x.name.as_str())
                            .collect::<Vec<_>>()
                            .join(", "),
                    );
                }
                if let Some(y) = a.year {
                    sub_parts.push(y.to_string());
                }
                let sub = sub_parts.join(" · ");
                let target = NavDestination::Album {
                    id: a.id.clone(),
                    title: a.title.clone(),
                };
                col = col.push(generic_nav_row(c, thumb, &a.title, &sub, target));
            }
            YTItem::Artist(a) => {
                let sub = a.subscribers.as_deref().unwrap_or("Artist");
                let target = NavDestination::Artist {
                    id: a.id.clone(),
                    name: a.title.clone(),
                };
                col = col.push(generic_nav_row(c, thumb, &a.title, sub, target));
            }
            YTItem::Playlist(p) => {
                let sub = p.author.as_deref().unwrap_or("Playlist");
                let target = NavDestination::Playlist {
                    id: p.id.clone(),
                    title: p.title.clone(),
                };
                col = col.push(generic_nav_row(c, thumb, &p.title, sub, target));
            }
            YTItem::Podcast(p) => {
                let sub = p.author.as_deref().unwrap_or("Podcast");
                let target = NavDestination::Podcast {
                    id: p.id.clone(),
                    title: p.title.clone(),
                };
                col = col.push(generic_nav_row(c, thumb, &p.title, sub, target));
            }
            YTItem::Episode(ep) => {
                let s = ep.to_song_item();
                let ep_body = row![
                    cover_art_widget(thumb, 44.0, 8.0, &ep.title, c),
                    Space::new().width(Length::Fixed(12.0)),
                    column![
                        text(ep.title.clone()).size(14).color(c.on_surface),
                        text(
                            ep.publish_date_text
                                .clone()
                                .unwrap_or_else(|| "Episode".to_string())
                        )
                        .size(12)
                        .color(c.on_surface_variant),
                    ]
                    .spacing(2),
                ]
                .align_y(Alignment::Center);
                col = col.push(
                    button(ep_body)
                        .width(Length::Fill)
                        .height(Length::Fixed(SEARCH_ROW_HEIGHT))
                        .padding([8, 10])
                        .style(list_row_btn(c.clone(), false, 10.0))
                        .on_press(Message::PlaySongList {
                            songs: vec![s],
                            start_index: 0,
                            source_title: Some(ep.title),
                            playlist_id: ep.podcast_id,
                        }),
                );
            }
            YTItem::Browse(b) => {
                let target = browse_destination(b.id.clone(), b.title.clone(), b.params.clone());
                col = col.push(generic_nav_row(c, thumb, &b.title, "Browse", target));
            }
        }
    }
    if end_idx < total {
        let rem = total - end_idx;
        col = col.push(Space::new().height(Length::Fixed(
            ((rem as f32) * SEARCH_ROW_STRIDE - SEARCH_ROW_GAP).max(0.0),
        )));
    }
    col.into()
}

fn generic_nav_row<'a>(
    c: &MetroColors,
    thumb: Option<iced::widget::image::Handle>,
    title: &str,
    subtitle: &str,
    target: NavDestination,
) -> Element<'a, Message> {
    let title_owned = title.to_string();
    let sub_owned = subtitle.to_string();
    let radius = if matches!(target, NavDestination::Artist { .. }) {
        22.0
    } else {
        8.0
    };
    let row_body = row![
        cover_art_widget(thumb, 44.0, radius, &title_owned, c),
        Space::new().width(Length::Fixed(12.0)),
        column![
            text(title_owned).size(14).color(c.on_surface),
            text(sub_owned).size(12).color(c.on_surface_variant),
        ]
        .spacing(2),
        Space::new().width(Length::Fill),
        render_icon(Icon::Forward, 16.0, c.on_surface_variant),
    ]
    .align_y(Alignment::Center);
    button(row_body)
        .width(Length::Fill)
        .height(Length::Fixed(SEARCH_ROW_HEIGHT))
        .padding([8, 10])
        .style(list_row_btn(c.clone(), false, 10.0))
        .on_press(Message::Navigate(target))
        .into()
}
