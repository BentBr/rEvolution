//! How the rows of a panel are laid out: one function per [`Layout`].

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::cards::card;
use super::controls::{choice, entry, facts, languages, slider};
use super::menu::MenuRoot;
use super::opening::{main_menu, setup};
use super::scroll::PageBody;
use super::stepper::{check, stepper};
use super::theme::{ABYSS, EMBER, EVOLY, HULL, Icon, MIST, RADIUS_PANEL, SHELL, VEIL};
use super::widgets::{
    Kit, Shape, Tone, button, column, head, icon, icon_button, line, look, progress, rounded, words,
};
use crate::shell::{Card, Layout, Panel, Picture, Row, UiAction};

/// The width a page has for its content at the designed window size.
const PAGE_WIDTH: f32 = 1184.0;
const GAP: f32 = 16.0;

pub(crate) fn full_screen() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..default()
    }
}

const fn is_back(row: &Row) -> bool {
    matches!(row, Row::Button(_, UiAction::Cancel))
}

/// The rows no layout places by itself, drawn one below the other.
pub(crate) fn plain(parent: &mut ChildSpawnerCommands, kit: &Kit, row: &Row, tone: Tone) {
    match row {
        Row::Title(title) => {
            parent.spawn(words(title, kit.fonts.display(32.0), SHELL));
        }
        Row::Text(text) => {
            parent.spawn(words(text, kit.fonts.text(16.0), MIST));
        }
        Row::Warning(text) => {
            parent.spawn(line(8.0)).with_children(|warning| {
                warning.spawn(icon(kit, Icon::Warning, 20.0, EMBER));
                warning.spawn(words(text, kit.fonts.text(16.0), SHELL));
            });
        }
        Row::Rule => {
            let line = Node { width: Val::Percent(100.0), height: Val::Px(2.0), ..default() };
            parent.spawn((line, BackgroundColor(super::theme::LIFT)));
        }
        Row::Group(heading) => {
            let node = Node { margin: UiRect::top(Val::Px(10.0)), ..default() };
            parent.spawn(node).with_children(|node| {
                node.spawn(words(heading, kit.fonts.display(20.0), EVOLY));
            });
        }
        Row::Button(caption, action) => {
            button(parent, kit, caption, *action, Shape::new(46.0, 18.0, tone));
        }
        Row::Stepper { label, value, down, up, hint, edit, typing } => {
            stepper(parent, kit, (label, value, hint), (*down, *up), (*edit, *typing));
        }
        Row::Check { label, on, action, hint } => {
            check(parent, kit, (label, hint), *on, *action);
        }
        Row::Facts(pairs) => facts(parent, kit, pairs),
        Row::Entry { label, value, edit, typing } => {
            entry(parent, kit, (label, value), *edit, *typing);
        }
        Row::Languages { label, chosen, open, system } => {
            languages(parent, kit, (label, system.as_deref()), *chosen, *open);
        }
        Row::Card(shown) => card(parent, kit, shown, PAGE_WIDTH),
        Row::Choice { label, options, chosen } => choice(parent, kit, label, options, *chosen),
        Row::Slider { label, dial, share, value, muted } => {
            slider(parent, kit, (label, value), (*dial, *share), *muted);
        }
        Row::Progress { part, whole } => progress(parent, (*part, *whole), (220.0, 10.0), EVOLY),
    }
}

/// How wide a card is so that the cards of one gallery fill its lines evenly.
fn card_width(cards: &[&Card]) -> f32 {
    let per_line: f32 = match cards.first().map(|card| &card.picture) {
        Some(Picture::None) => 2.0,
        Some(Picture::Habitat(_)) if cards.len() > 6 => 4.0,
        // Six badges abreast: the seven habitats and the milestones, on a page that scrolls.
        Some(Picture::Badge(_)) => 6.0,
        _ => 3.0,
    };
    GAP.mul_add(-(per_line - 1.0), PAGE_WIDTH) / per_line - 0.5
}

fn gallery(parent: &mut ChildSpawnerCommands, kit: &Kit, cards: &[&Card]) {
    let width = card_width(cards);
    let node = Node {
        flex_wrap: FlexWrap::Wrap,
        column_gap: Val::Px(GAP),
        row_gap: Val::Px(GAP - 8.0),
        width: Val::Px(PAGE_WIDTH),
        ..default()
    };
    parent.spawn(node).with_children(|node| {
        for shown in cards {
            card(node, kit, shown, width);
        }
    });
}

/// A whole page: back and title on top, then cards side by side and everything else in
/// a column. Buttons of a page of cards sit in the header.
fn page(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    let has_cards = panel.rows.iter().any(|row| matches!(row, Row::Card(_)));
    let first_card = panel.rows.iter().position(|row| matches!(row, Row::Card(_)));
    let in_header = |index: usize, row: &Row| match row {
        Row::Title(_) | Row::Progress { .. } => true,
        Row::Button(..) => is_back(row) || has_cards,
        Row::Text(_) => {
            has_cards
                && first_card.is_some_and(|card| index < card)
                && panel.rows.iter().any(|other| matches!(other, Row::Progress { .. }))
        }
        _ => false,
    };
    let screen = Node {
        padding: UiRect::axes(Val::Px(48.0), Val::Px(28.0)),
        align_items: AlignItems::Center,
        ..column(GAP)
    };
    commands.spawn((MenuRoot, full_screen(), BackgroundColor(ABYSS))).with_children(|root| {
        root.spawn(Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..screen })
            .with_children(|screen| {
                let header = Node { width: Val::Px(PAGE_WIDTH), ..line(GAP) };
                screen.spawn(header).with_children(|header| {
                    if panel.rows.iter().any(is_back) {
                        let back = (44.0, Tone::Panel);
                        icon_button(header, kit, Icon::Back, UiAction::Cancel, back);
                    }
                    for (index, row) in panel.rows.iter().enumerate() {
                        match row {
                            Row::Title(title) => {
                                let node = Node { flex_grow: 1.0, ..default() };
                                header.spawn(node).with_children(|node| {
                                    node.spawn(words(title, kit.fonts.display(32.0), SHELL));
                                });
                            }
                            Row::Text(text) if in_header(index, row) => {
                                header.spawn(words(text, kit.fonts.display(18.0), SHELL));
                            }
                            Row::Button(caption, action)
                                if in_header(index, row) && !is_back(row) =>
                            {
                                let shape = Shape::new(40.0, 16.0, Tone::Panel);
                                button(header, kit, caption, *action, shape);
                            }
                            Row::Progress { .. } => plain(header, kit, row, Tone::Panel),
                            _ => {}
                        }
                    }
                });
                let body: Vec<(usize, &Row)> = panel
                    .rows
                    .iter()
                    .enumerate()
                    .filter(|(index, row)| !in_header(*index, row))
                    .collect();
                // The title stays; what is below it scrolls when it is taller than the
                // window.
                let content = Node {
                    width: Val::Px(PAGE_WIDTH),
                    flex_shrink: 1.0,
                    min_height: Val::Px(0.0),
                    overflow: Overflow::scroll_y(),
                    ..column(10.0)
                };
                screen.spawn((PageBody, content)).with_children(|content| {
                    let is_card = |entry: &(usize, &Row)| matches!(entry.1, Row::Card(_));
                    for group in body.chunk_by(|left, right| is_card(left) && is_card(right)) {
                        let cards: Vec<&Card> = group
                            .iter()
                            .filter_map(|(_, row)| match row {
                                Row::Card(card) => Some(card),
                                _ => None,
                            })
                            .collect();
                        if cards.is_empty() {
                            for (_, row) in group {
                                plain(content, kit, row, Tone::Panel);
                            }
                        } else {
                            gallery(content, kit, &cards);
                        }
                    }
                });
            });
    });
}

/// A card in the middle of the window; what lies behind it is dimmed.
fn dialog(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    let screen = Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..full_screen()
    };
    commands.spawn((MenuRoot, screen, BackgroundColor(VEIL))).with_children(|screen| {
        let window = Node {
            width: Val::Px(440.0),
            padding: UiRect::all(Val::Px(26.0)),
            border_radius: rounded(RADIUS_PANEL),
            ..column(10.0)
        };
        let heads = panel.rows.iter().find_map(|row| match row {
            Row::Button(_, action) => head(*action),
            _ => None,
        });
        screen.spawn((window, BackgroundColor(HULL))).with_children(|window| {
            for row in &panel.rows {
                match row {
                    Row::Title(title) => {
                        window.spawn(line(10.0)).with_children(|title_line| {
                            if let Some(picture) = heads {
                                title_line.spawn(icon(kit, picture, 30.0, EMBER));
                            }
                            title_line.spawn(words(title, kit.fonts.display(26.0), SHELL));
                        });
                    }
                    Row::Text(text) => {
                        window.spawn(words(text, kit.fonts.text(16.0), SHELL));
                    }
                    Row::Button(caption, action) => {
                        let tone = match action {
                            UiAction::ResetAchievements => Tone::Danger,
                            _ if look(*action).1 => Tone::Primary,
                            _ => Tone::Raised,
                        };
                        let shape = Shape::new(46.0, 17.0, tone).centered();
                        button(window, kit, caption, *action, shape);
                    }
                    _ => plain(window, kit, row, Tone::Raised),
                }
            }
        });
    });
}

/// The creator's tools along the top edge, what it has to say below them.
fn top_bar(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    let bar = Node {
        position_type: PositionType::Absolute,
        top: Val::Px(0.0),
        left: Val::Px(0.0),
        width: Val::Percent(100.0),
        padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
        ..column(6.0)
    };
    commands.spawn((MenuRoot, bar, BackgroundColor(HULL))).with_children(|bar| {
        let buttons = Node { flex_wrap: FlexWrap::Wrap, row_gap: Val::Px(6.0), ..line(8.0) };
        bar.spawn(buttons).with_children(|buttons| {
            for row in &panel.rows {
                if let Row::Button(caption, action) = row {
                    button(buttons, kit, caption, *action, Shape::new(40.0, 16.0, Tone::Raised));
                }
            }
        });
        for row in &panel.rows {
            if let Row::Text(text) = row {
                bar.spawn(words(text, kit.fonts.text(15.0), SHELL));
            }
        }
    });
}

pub(crate) fn spawn(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    match panel.layout {
        Layout::Dialog => dialog(commands, kit, panel),
        Layout::Main => main_menu(commands, kit, panel),
        Layout::Page => page(commands, kit, panel),
        Layout::Setup => setup(commands, kit, panel),
        Layout::TopBar => top_bar(commands, kit, panel),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(picture: Picture) -> Card {
        Card {
            standing: None,
            picture,
            title: String::new(),
            lines: Vec::new(),
            action: None,
            chosen: false,
        }
    }

    #[test]
    fn cards_fill_their_lines_six_three_four_or_two_abreast() {
        let badge = card(Picture::Badge(None));
        let badges = vec![&badge; 25];
        let six = card_width(&badges);
        assert!(six.mul_add(6.0, GAP * 5.0) <= PAGE_WIDTH, "six badges fit a line: {six}");
        assert!(six.mul_add(7.0, GAP * 6.0) > PAGE_WIDTH, "a seventh does not: {six}");
        let three = GAP.mul_add(-2.0, PAGE_WIDTH) / 3.0 - 0.5;
        let save = card(Picture::None);
        let two = card_width(&[&save, &save, &save]);
        assert!(
            two.mul_add(2.0, GAP) <= PAGE_WIDTH && two * 3.0 > PAGE_WIDTH,
            "saves in two columns"
        );
        let habitat = card(Picture::Habitat(Box::new(domain_habitat::HabitatId::TheWall.build())));
        let few = vec![&habitat; 5];
        let many = vec![&habitat; 9];
        assert!((card_width(&few) - three).abs() < 0.01, "a few habitats are shown large");
        let four = card_width(&many);
        assert!(
            four.mul_add(4.0, GAP * 3.0) <= PAGE_WIDTH,
            "many habitats: four fit a line: {four}"
        );
        assert!(four < card_width(&few), "and each is smaller");
    }
}
