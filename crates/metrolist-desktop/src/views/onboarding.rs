use iced::widget::{
    Space, button, column, container, mouse_area, row, scrollable, svg, text, text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Length};

use crate::icons::{Icon, render_icon};
use crate::state::{DesktopAppState, Message, OnboardingSeed};
use crate::theme::{
    MetroColors, filled_btn, ghost_btn, mix_color, outlined_btn, search_input_style,
    thin_scrollable_style, tonal_btn,
};
use crate::widgets::cover_art_widget;

#[derive(Debug, Clone, Copy)]
pub struct CountryOption {
    pub code: &'static str,
    pub name: &'static str,
    pub flag_svg: &'static [u8],
}

pub const COUNTRIES: &[CountryOption] = &[
    CountryOption {
        code: "US",
        name: "United States",
        flag_svg: br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" fill="#b22234"/><path d="M0 1.8h24M0 4.3h24M0 6.8h24M0 9.2h24M0 11.7h24M0 14.2h24" stroke="#fff" stroke-width="1.2"/><rect width="10.5" height="8.6" fill="#3c3b6e"/><g fill="#fff"><circle cx="2" cy="2" r="0.55"/><circle cx="5.2" cy="2" r="0.55"/><circle cx="8.4" cy="2" r="0.55"/><circle cx="3.6" cy="4.2" r="0.55"/><circle cx="6.8" cy="4.2" r="0.55"/><circle cx="2" cy="6.4" r="0.55"/><circle cx="5.2" cy="6.4" r="0.55"/><circle cx="8.4" cy="6.4" r="0.55"/></g></svg>"##,
    },
    CountryOption {
        code: "IN",
        name: "India",
        flag_svg: br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="5.33" fill="#ff9933"/><rect y="5.33" width="24" height="5.34" fill="#fff"/><rect y="10.67" width="24" height="5.33" fill="#138808"/><circle cx="12" cy="8" r="2.1" fill="none" stroke="#000080" stroke-width="0.65"/><circle cx="12" cy="8" r="0.5" fill="#000080"/><path d="M12 5.9v4.2M9.9 8h4.2M10.5 6.5l3 3M13.5 6.5l-3 3" stroke="#000080" stroke-width="0.35"/></svg>"##,
    },
    CountryOption {
        code: "GB",
        name: "United Kingdom",
        flag_svg: br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" fill="#012169"/><path d="M0 0l24 16M24 0L0 16" stroke="#fff" stroke-width="2.6"/><path d="M0 0l24 16M24 0L0 16" stroke="#c8102e" stroke-width="1.2"/><path d="M12 0v16M0 8h24" stroke="#fff" stroke-width="4.2"/><path d="M12 0v16M0 8h24" stroke="#c8102e" stroke-width="2.4"/></svg>"##,
    },
    CountryOption {
        code: "JP",
        name: "Japan",
        flag_svg: br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" fill="#fff"/><circle cx="12" cy="8" r="4.5" fill="#bc002d"/></svg>"##,
    },
    CountryOption {
        code: "KR",
        name: "South Korea",
        flag_svg: br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" fill="#fff"/><path d="M12 4.2a3.8 3.8 0 0 1 0 7.6 1.9 1.9 0 0 1 0-3.8 1.9 1.9 0 0 0 0-3.8z" fill="#cd2e3a"/><path d="M12 11.8a3.8 3.8 0 0 1 0-7.6 1.9 1.9 0 0 0 0 3.8 1.9 1.9 0 0 1 0 3.8z" fill="#0047a0"/><path d="M4.2 3.2l2.4 1.6M3.4 4.3l2.4 1.6M17.4 4.8l2.4-1.6M18.2 5.9l2.4-1.6M3.4 11.7l2.4-1.6M4.2 12.8l2.4-1.6M17.4 11.2l2.4 1.6M18.2 10.1l2.4 1.6" stroke="#111" stroke-width="0.9"/></svg>"##,
    },
    CountryOption {
        code: "BR",
        name: "Brazil",
        flag_svg: br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" fill="#009c3b"/><polygon points="12,1.8 22,8 12,14.2 2,8" fill="#ffdf00"/><circle cx="12" cy="8" r="3.2" fill="#002776"/><path d="M9.1 7.6c1.9-0.7 3.9-0.4 5.8 0.8" fill="none" stroke="#fff" stroke-width="0.7"/></svg>"##,
    },
    CountryOption {
        code: "DE",
        name: "Germany",
        flag_svg: br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="5.33" fill="#000"/><rect y="5.33" width="24" height="5.34" fill="#dd0000"/><rect y="10.67" width="24" height="5.33" fill="#ffce00"/></svg>"##,
    },
    CountryOption {
        code: "FR",
        name: "France",
        flag_svg: br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="8" height="16" fill="#002395"/><rect x="8" width="8" height="16" fill="#fff"/><rect x="16" width="8" height="16" fill="#ed2939"/></svg>"##,
    },
    CountryOption {
        code: "ES",
        name: "Spain",
        flag_svg: br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="4" fill="#aa151b"/><rect y="4" width="24" height="8" fill="#f1bf00"/><rect y="12" width="24" height="4" fill="#aa151b"/><rect x="5.5" y="6" width="2.6" height="3.8" rx="0.6" fill="#aa151b"/></svg>"##,
    },
    CountryOption {
        code: "CA",
        name: "Canada",
        flag_svg: br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="6" height="16" fill="#ff0000"/><rect x="6" width="12" height="16" fill="#fff"/><rect x="18" width="6" height="16" fill="#ff0000"/><polygon points="12,3.6 13.3,7.2 15.8,6.8 14,9.5 14.8,11.6 12,10.2 9.2,11.6 10,9.5 8.2,6.8 10.7,7.2" fill="#ff0000"/></svg>"##,
    },
    CountryOption {
        code: "AU",
        name: "Australia",
        flag_svg: br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" fill="#00008b"/><rect width="10" height="7" fill="#012169"/><path d="M5 0v7M0 3.5h10" stroke="#fff" stroke-width="1.5"/><path d="M5 0v7M0 3.5h10" stroke="#c8102e" stroke-width="0.8"/><circle cx="17.5" cy="4.2" r="0.9" fill="#fff"/><circle cx="19.8" cy="7.5" r="0.9" fill="#fff"/><circle cx="15.2" cy="8.2" r="0.9" fill="#fff"/><circle cx="17.6" cy="11.8" r="0.9" fill="#fff"/><circle cx="5" cy="11.5" r="1.2" fill="#fff"/></svg>"##,
    },
    CountryOption {
        code: "MX",
        name: "Mexico",
        flag_svg: br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="8" height="16" fill="#006847"/><rect x="8" width="8" height="16" fill="#fff"/><rect x="16" width="8" height="16" fill="#ce1126"/><circle cx="12" cy="8" r="1.9" fill="#8b5a2b"/></svg>"##,
    },
];

pub const GENRE_VIBES: &[(&str, &str)] = &[
    ("Pop", "Chart-toppers & upbeat hits"),
    ("Hip-Hop", "Rap, trap & urban beats"),
    ("Rock", "Classic, alt & indie rock"),
    ("Electronic", "EDM, house & synthwave"),
    ("R&B / Soul", "Smooth grooves & vocals"),
    ("Lo-Fi", "Chill beats & study vibes"),
    ("Bollywood", "Hindi & Desi hits"),
    ("K-Pop", "Korean pop & dance"),
    ("Latin", "Reggaeton, salsa & urbano"),
    ("Jazz", "Instrumental & vocal jazz"),
    ("Classical", "Orchestral & piano"),
    ("Indie", "Alternative & acoustic"),
];

pub fn view_onboarding<'a>(state: &'a DesktopAppState, c: &MetroColors) -> Element<'a, Message> {
    let step = state.onboarding_step;

    let header = row![
        column![
            text("Personalize Metrowave").size(24).color(c.on_surface),
            text(match step {
                0 => "Step 1 of 3: Choose your music region",
                1 => "Step 2 of 3: Pick your favorite vibes & genres",
                _ => "Step 3 of 3: Pick or search favorite artists & songs",
            })
            .size(13)
            .color(c.on_surface_variant),
        ]
        .spacing(4),
        Space::new().width(Length::Fill),
        button(text("Skip").size(13).color(c.on_surface_variant))
            .padding([8, 16])
            .style(ghost_btn(c.clone(), 10.0))
            .on_press(Message::SkipOnboarding),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let step_content: Element<'a, Message> = match step {
        0 => view_country_step(state, c),
        1 => view_genre_step(state, c),
        _ => view_seeds_step(state, c),
    };

    let footer = row![
        if step > 0 {
            Element::from(
                button(text("Back").size(13).color(c.on_surface))
                    .padding([10, 18])
                    .style(outlined_btn(c.clone(), false, 10.0))
                    .on_press(Message::OnboardingStep(step - 1)),
            )
        } else {
            Element::from(Space::new().width(Length::Fixed(0.0)))
        },
        Space::new().width(Length::Fill),
        if step < 2 {
            Element::from(
                button(text("Next").size(13))
                    .padding([10, 24])
                    .style(filled_btn(c.clone(), 10.0))
                    .on_press(Message::OnboardingStep(step + 1)),
            )
        } else {
            Element::from(
                button(text("Finish").size(13))
                    .padding([10, 24])
                    .style(filled_btn(c.clone(), 10.0))
                    .on_press(Message::FinishOnboarding),
            )
        }
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let card = container(
        column![
            header,
            container(step_content)
                .height(Length::Fill)
                .width(Length::Fill)
                .clip(true),
            footer,
        ]
        .spacing(16)
        .padding(22)
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fixed(820.0))
    .height(Length::Fixed(520.0))
    .style({
        let bg = c.surface_container_low;
        let border = c.outline_variant;
        move |_| container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                color: border,
                width: 1.0,
                radius: 18.0.into(),
            },
            ..Default::default()
        }
    });

    mouse_area(card).on_press(Message::Noop).into()
}

fn view_country_step<'a>(state: &'a DesktopAppState, c: &MetroColors) -> Element<'a, Message> {
    let mut rows = column![].spacing(10);
    for chunk in COUNTRIES.chunks(3) {
        let mut r = row![].spacing(10);
        for country in chunk {
            let selected = state.onboarding_country == country.code;
            let flag = container(
                svg(svg::Handle::from_memory(country.flag_svg))
                    .width(Length::Fixed(32.0))
                    .height(Length::Fixed(21.0)),
            )
            .clip(true)
            .style(|_| container::Style {
                border: Border {
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
                    width: 0.5,
                    radius: 4.0.into(),
                },
                ..Default::default()
            });
            let card_bg = if selected {
                mix_color(c.surface_container_high, c.primary, 0.22)
            } else {
                c.surface_container
            };
            let border_col = if selected {
                c.primary
            } else {
                c.outline_variant
            };
            let btn = button(
                row![
                    flag,
                    column![
                        text(country.name).size(14).color(c.on_surface),
                        text(country.code).size(11).color(c.on_surface_variant),
                    ]
                    .spacing(2),
                    Space::new().width(Length::Fill),
                    if selected {
                        Element::from(render_icon(Icon::Check, 16.0, c.primary))
                    } else {
                        Element::from(Space::new().width(Length::Fixed(16.0)))
                    }
                ]
                .spacing(12)
                .align_y(Alignment::Center)
                .padding([10, 14]),
            )
            .width(Length::Fill)
            .style(move |_, _| button::Style {
                background: Some(Background::Color(card_bg)),
                border: Border {
                    color: border_col,
                    width: if selected { 1.5 } else { 1.0 },
                    radius: 12.0.into(),
                },
                ..Default::default()
            })
            .on_press(Message::OnboardingSelectCountry(country.code.to_string()));
            r = r.push(btn);
        }
        rows = rows.push(r);
    }
    scrollable(rows)
        .height(Length::Fill)
        .style(thin_scrollable_style(c.clone()))
        .into()
}

fn view_genre_step<'a>(state: &'a DesktopAppState, c: &MetroColors) -> Element<'a, Message> {
    let mut rows = column![].spacing(10);
    for chunk in GENRE_VIBES.chunks(3) {
        let mut r = row![].spacing(10);
        for (genre, desc) in chunk {
            let selected = state.onboarding_genres.iter().any(|g| g == genre);
            let thumb = state
                .onboarding_genre_thumbs
                .get(*genre)
                .and_then(|u| state.cover_handles.get(u).cloned());
            let card_bg = if selected {
                mix_color(c.surface_container_high, c.primary, 0.22)
            } else {
                c.surface_container
            };
            let border_col = if selected {
                c.primary
            } else {
                c.outline_variant
            };
            let btn = button(
                row![
                    cover_art_widget(thumb, 40.0, 8.0, genre, c),
                    column![
                        text(*genre).size(14).color(c.on_surface),
                        text(*desc).size(11).color(c.on_surface_variant),
                    ]
                    .spacing(3)
                    .width(Length::Fill),
                    if selected {
                        Element::from(render_icon(Icon::Check, 16.0, c.primary))
                    } else {
                        Element::from(Space::new().width(Length::Fixed(16.0)))
                    }
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .padding([10, 12]),
            )
            .width(Length::Fill)
            .style(move |_, _| button::Style {
                background: Some(Background::Color(card_bg)),
                border: Border {
                    color: border_col,
                    width: if selected { 1.5 } else { 1.0 },
                    radius: 12.0.into(),
                },
                ..Default::default()
            })
            .on_press(Message::OnboardingToggleGenre((*genre).to_string()));
            r = r.push(btn);
        }
        rows = rows.push(r);
    }
    scrollable(rows)
        .height(Length::Fill)
        .style(thin_scrollable_style(c.clone()))
        .into()
}

fn seed_matches(a: &OnboardingSeed, b: &OnboardingSeed) -> bool {
    if !a.id.is_empty() && !b.id.is_empty() {
        a.id == b.id
    } else {
        a.title.eq_ignore_ascii_case(&b.title)
    }
}

fn view_seeds_step<'a>(state: &'a DesktopAppState, c: &MetroColors) -> Element<'a, Message> {
    let search_bar = row![
        text_input(
            "Search artists or songs you love...",
            &state.onboarding_search_query
        )
        .on_input(Message::OnboardingSearchChanged)
        .on_submit(Message::OnboardingSearchSubmit)
        .style(search_input_style(c.clone()))
        .padding([10, 14])
        .width(Length::Fill),
        button(text("Search").size(13))
            .padding([10, 18])
            .style(filled_btn(c.clone(), 10.0))
            .on_press(Message::OnboardingSearchSubmit),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let selected_row = if state.onboarding_seeds.is_empty() {
        Element::from(
            text("Pick from popular suggestions below or search for your favorite artists and songs.")
                .size(12)
                .color(c.on_surface_variant),
        )
    } else {
        let mut chips = row![].spacing(8);
        for seed in &state.onboarding_seeds {
            chips = chips.push(
                button(
                    row![
                        text(seed.title.as_str()).size(12),
                        render_icon(Icon::Close, 12.0, c.on_secondary_container),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .padding([6, 10]),
                )
                .style(tonal_btn(c.clone(), true, 12.0))
                .on_press(Message::OnboardingToggleSeed(seed.clone())),
            );
        }
        Element::from(
            scrollable(chips)
                .direction(scrollable::Direction::Horizontal(Default::default()))
                .style(thin_scrollable_style(c.clone())),
        )
    };

    let showing_search = !state.onboarding_search_results.is_empty()
        || !state.onboarding_search_query.trim().is_empty();
    let display_list: &[OnboardingSeed] = if !state.onboarding_search_results.is_empty() {
        &state.onboarding_search_results
    } else if state.onboarding_search_query.trim().is_empty() {
        &state.onboarding_suggestions
    } else {
        &[]
    };

    let mut results_col = column![].spacing(8);
    if state.onboarding_searching || (state.onboarding_suggestions_loading && !showing_search) {
        results_col = results_col.push(
            text("Loading artists & songs...")
                .size(13)
                .color(c.on_surface_variant),
        );
    } else if display_list.is_empty() {
        results_col = results_col.push(
            text("No matches found yet. Press Search to look up artists or songs.")
                .size(13)
                .color(c.on_surface_variant),
        );
    } else {
        for seed in display_list {
            let selected = state.onboarding_seeds.iter().any(|s| seed_matches(s, seed));
            let thumb_handle = if seed.thumbnail.is_empty() {
                None
            } else {
                state.cover_handles.get(&seed.thumbnail).cloned()
            };
            let radius = if seed.kind == "artist" { 20.0 } else { 8.0 };
            let thumb = cover_art_widget(thumb_handle, 40.0, radius, &seed.title, c);
            let bg = if selected {
                mix_color(c.surface_container_high, c.primary, 0.2)
            } else {
                c.surface_container
            };
            let border_col = if selected {
                c.primary
            } else {
                c.outline_variant
            };
            results_col = results_col.push(
                button(
                    row![
                        thumb,
                        column![
                            text(seed.title.as_str()).size(13).color(c.on_surface),
                            text(seed.subtitle.as_str())
                                .size(11)
                                .color(c.on_surface_variant),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        if selected {
                            Element::from(render_icon(Icon::Check, 16.0, c.primary))
                        } else {
                            Element::from(render_icon(Icon::Add, 16.0, c.on_surface_variant))
                        }
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center)
                    .padding([8, 12]),
                )
                .width(Length::Fill)
                .style(move |_, _| button::Style {
                    background: Some(Background::Color(bg)),
                    border: Border {
                        color: border_col,
                        width: 1.0,
                        radius: 10.0.into(),
                    },
                    ..Default::default()
                })
                .on_press(Message::OnboardingToggleSeed(seed.clone())),
            );
        }
    }

    column![
        search_bar,
        selected_row,
        scrollable(results_col)
            .height(Length::Fill)
            .style(thin_scrollable_style(c.clone())),
    ]
    .spacing(12)
    .height(Length::Fill)
    .into()
}
