//! The achievement pop-up: a small window that slides in from the top when
//! something was unlocked, stays a moment and slides out again.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use std::collections::VecDeque;

use bevy::prelude::*;
use domain_achievements::AchievementId;
use domain_i18n::{Locale, Msg};

use super::cards::badge_path;
use super::theme::{ABYSS, EVOLY, Fonts, RADIUS_CARD, SHELL};
use super::widgets::rounded;
use super::workbench::TOP;
use crate::shell::{Screen, Shell, achievement_texts};

/// Seconds the pop-up takes to slide in, and again to slide out.
const SLIDE: f32 = 0.35;
/// Seconds it stays when nothing else is waiting, and when something is.
const HOLD: f32 = 4.0;
const HOLD_BUSY: f32 = 1.6;
/// Where its top edge rests, and how far above the window it starts.
const SHOWN: f32 = 14.0;
const HIDDEN: f32 = -110.0;
const TITLE_SIZE: f32 = 19.0;
const BADGE_SIZE: f32 = 56.0;

/// The achievements still to be shown, and the one on screen with its age in seconds.
#[derive(Debug, Default, Resource)]
pub(crate) struct Toasts {
    waiting: VecDeque<AchievementId>,
    showing: Option<(AchievementId, f32)>,
}

impl Toasts {
    /// Queues freshly unlocked achievements, in the order they were earned.
    pub(crate) fn announce(&mut self, unlocked: &[AchievementId]) {
        self.waiting.extend(unlocked);
    }

    const fn hold(&self) -> f32 {
        if self.waiting.is_empty() { HOLD } else { HOLD_BUSY }
    }

    /// Lets `seconds` pass: the pop-up ages, leaves, and the next one comes. `true`
    /// in the moment a pop-up comes in: that is when its sound plays.
    fn advance(&mut self, seconds: f32) -> bool {
        let end = SLIDE + self.hold() + SLIDE;
        if let Some((id, age)) = self.showing
            && age + seconds < end
        {
            self.showing = Some((id, age + seconds));
            return false;
        }
        self.showing = self.waiting.pop_front().map(|id| (id, 0.0));
        self.showing.is_some()
    }

    /// The achievement on screen and where the top edge of its pop-up is.
    fn view(&self) -> Option<(AchievementId, f32)> {
        let (id, age) = self.showing?;
        let leaving = age - SLIDE - self.hold();
        let shown = if leaving > 0.0 { 1.0 - leaving / SLIDE } else { age / SLIDE };
        Some((id, ease(shown).mul_add(SHOWN - HIDDEN, HIDDEN)))
    }
}

/// Smooth start and stop for a share of the way in `0..=1`.
fn ease(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * 2.0f32.mul_add(-share, 3.0)
}

/// What the pop-up says: that something was unlocked, and what it took.
fn text(id: AchievementId, locale: Locale) -> String {
    let (title, condition) = achievement_texts(id);
    format!(
        "{}\n{}",
        Msg::AchievementUnlocked.with(locale, &[title.text(locale)]),
        condition.text(locale)
    )
}

#[derive(Debug, Component)]
pub(crate) struct ToastBox;

/// The window of the pop-up, inside its row.
#[derive(Debug, Component)]
pub(crate) struct ToastWindow;

/// How wide the pop-up may be where it stands aside, and how far from the east edge.
const ASIDE_WIDTH: f32 = 300.0;
const ASIDE_MARGIN: f32 = 14.0;

/// Whether the pop-up stands aside: where habitats are made and kept, the middle
/// below the top bar belongs to the overlay, and the top bar to its buttons. There it
/// comes in at the east edge, below the bar.
pub(crate) const fn stands_aside(screen: Screen) -> bool {
    matches!(
        screen,
        Screen::Creator
            | Screen::HabitatList
            | Screen::HabitatNameDialog
            | Screen::Unsaved(_)
            | Screen::DeleteHabitat
    )
}

/// The badge of the achievement being announced.
#[derive(Debug, Component)]
pub(crate) struct ToastBadge;

pub(crate) fn setup(mut commands: Commands, fonts: Res<Fonts>) {
    // A full-width row keeps the pop-up centred whatever its text is.
    let row = Node {
        position_type: PositionType::Absolute,
        top: Val::Px(HIDDEN),
        width: Val::Percent(100.0),
        justify_content: JustifyContent::Center,
        ..default()
    };
    commands.spawn((ToastBox, row, GlobalZIndex(90), Visibility::Hidden)).with_children(|row| {
        // The text comes first for the system that writes it; the badge is drawn west of it.
        let window = Node {
            padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
            border: UiRect::all(Val::Px(2.0)),
            border_radius: rounded(RADIUS_CARD),
            flex_direction: FlexDirection::RowReverse,
            align_items: AlignItems::Center,
            column_gap: Val::Px(14.0),
            ..default()
        };
        row.spawn((ToastWindow, window, BackgroundColor(ABYSS), BorderColor::all(EVOLY)))
            .with_children(|window| {
                window.spawn((Text::default(), fonts.display(TITLE_SIZE), TextColor(SHELL)));
                let badge = Node {
                    width: Val::Px(BADGE_SIZE),
                    height: Val::Px(BADGE_SIZE),
                    flex_shrink: 0.0,
                    ..default()
                };
                window.spawn((ToastBadge, badge, ImageNode::default()));
            });
    });
}

/// Moves the pop-up along and writes what it says.
pub(crate) fn show(
    time: Res<Time>,
    shell: Res<Shell>,
    (mut toasts, mut cues): (ResMut<Toasts>, ResMut<super::music::Cues>),
    mut boxes: Query<(&mut Node, &mut Visibility, &Children), With<ToastBox>>,
    mut frames: Query<&mut Node, (With<ToastWindow>, Without<ToastBox>)>,
    windows: Query<&Children>,
    mut texts: Query<&mut Text>,
) {
    if toasts.showing.is_none() && toasts.waiting.is_empty() {
        return;
    }
    if toasts.advance(time.delta_secs()) {
        cues.push(crate::soundtrack::Cue::Award);
    }
    let view = toasts.view();
    for (mut node, mut visibility, children) in &mut boxes {
        let wanted = if view.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *visibility != wanted {
            *visibility = wanted;
        }
        let Some((id, top)) = view else { continue };
        let aside = stands_aside(shell.screen);
        node.top = Val::Px(if aside { top + TOP } else { top });
        let (side, margin, most) = if aside {
            (JustifyContent::FlexEnd, Val::Px(ASIDE_MARGIN), Val::Px(ASIDE_WIDTH))
        } else {
            (JustifyContent::Center, Val::Px(0.0), Val::Auto)
        };
        if node.justify_content != side {
            node.justify_content = side;
            node.padding.right = margin;
            for mut frame in &mut frames {
                frame.max_width = most;
            }
        }
        let label = children
            .first()
            .and_then(|window| windows.get(*window).ok())
            .and_then(|inside| inside.first());
        let wording = text(id, shell.locale);
        if let Some(mut shown) = label.and_then(|label| texts.get_mut(*label).ok())
            && **shown != wording
        {
            **shown = wording;
        }
    }
}

/// Shows the badge of the achievement being announced.
pub(crate) fn badge(
    toasts: Res<Toasts>,
    server: Res<AssetServer>,
    mut badges: Query<&mut ImageNode, With<ToastBadge>>,
    mut pictured: Local<Option<AchievementId>>,
) {
    let Some((id, _)) = toasts.view() else { return };
    if *pictured == Some(id) {
        return;
    }
    *pictured = Some(id);
    for mut picture in &mut badges {
        picture.image = server.load(badge_path(Some(id)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn top(toasts: &Toasts) -> f32 {
        toasts.view().expect("a pop-up on screen").1
    }

    #[test]
    fn a_pop_up_slides_in_stays_and_slides_out() {
        let mut toasts = Toasts::default();
        assert_eq!(toasts.view(), None, "nothing unlocked, nothing shown");
        toasts.announce(&[AchievementId::Century]);
        toasts.advance(0.0);
        assert_eq!(toasts.view(), Some((AchievementId::Century, HIDDEN)), "it starts above");
        toasts.advance(SLIDE / 2.0);
        assert!(top(&toasts) > HIDDEN && top(&toasts) < SHOWN, "on its way in: {}", top(&toasts));
        toasts.advance(SLIDE);
        assert!((top(&toasts) - SHOWN).abs() < 1e-3, "resting in view: {}", top(&toasts));
        toasts.advance(HOLD - SLIDE);
        assert!((top(&toasts) - SHOWN).abs() < 1e-3, "still there after four seconds");
        toasts.advance(SLIDE);
        assert!(top(&toasts) < SHOWN && top(&toasts) > HIDDEN, "on its way out");
        toasts.advance(SLIDE);
        assert_eq!(toasts.view(), None, "gone");
    }

    #[test]
    fn every_pop_up_rings_once_when_it_comes_in() {
        let mut toasts = Toasts::default();
        assert!(!toasts.advance(1.0), "nothing unlocked, nothing to hear");
        toasts.announce(&[AchievementId::Abiogenesis, AchievementId::FirstRefuge]);
        let mut rings = 0_u8;
        for _ in 0..1200_u16 {
            if toasts.advance(0.05) {
                rings = rings.saturating_add(1);
                assert_eq!(toasts.view().map(|(_, top)| top), Some(HIDDEN), "as it comes in");
            }
        }
        assert_eq!(rings, 2, "once for each achievement, not once per frame");
        assert_eq!(toasts.view(), None, "and both are gone");
    }

    #[test]
    fn several_unlocks_are_shown_one_after_the_other_and_faster() {
        let mut toasts = Toasts::default();
        toasts.announce(&[AchievementId::Abiogenesis, AchievementId::FirstRefuge]);
        toasts.announce(&[AchievementId::Century]);
        let mut seen = Vec::new();
        let mut steps = 0_u16;
        for step in 1..=1200_u16 {
            toasts.advance(0.05);
            steps = step;
            match toasts.view() {
                Some((id, _)) if seen.last() != Some(&id) => seen.push(id),
                Some(_) => {}
                None => break,
            }
        }
        assert_eq!(
            seen,
            [AchievementId::Abiogenesis, AchievementId::FirstRefuge, AchievementId::Century],
            "in the order they were earned"
        );
        // Unhurried, three pop-ups take 3 x 4.7 s = 282 steps of a twentieth of a second.
        assert!(steps < 220, "the first two make room sooner: {steps} steps");
    }

    #[test]
    fn the_pop_up_names_the_achievement_and_what_it_took() {
        assert_eq!(
            text(AchievementId::Abiogenesis, Locale::En),
            "Achievement unlocked: Abiogenesis\nFinish the first generation",
            "English"
        );
        assert!(
            text(AchievementId::DeepTime, Locale::De)
                .starts_with("Erfolg freigeschaltet: Tiefenzeit\n"),
            "in the language of the window"
        );
        assert!(
            (ease(0.0), ease(1.0), ease(7.0)) == (0.0, 1.0, 1.0),
            "easing ends where it should"
        );
        assert!((ease(0.5) - 0.5).abs() < 1e-6, "and is half way at half time");
    }

    #[test]
    fn where_habitats_are_made_the_pop_up_stands_aside() {
        for screen in [Screen::Creator, Screen::HabitatList, Screen::DeleteHabitat] {
            assert!(stands_aside(screen), "{screen:?}: the middle belongs to the overlay");
        }
        for screen in [Screen::Lab, Screen::MainMenu, Screen::Setup, Screen::Achievements] {
            assert!(!stands_aside(screen), "{screen:?}: the pop-up keeps the middle");
        }
    }
}
