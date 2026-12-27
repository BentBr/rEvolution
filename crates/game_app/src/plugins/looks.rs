//! What an action looks like on its button: its icon, and whether it is what its
//! screen is for.

use super::theme::Icon;
use crate::shell::{Copied, Screen, Tool, UiAction};

/// The icon of an action and whether it is the main one of its screen.
pub(crate) const fn look(action: UiAction) -> (Option<Icon>, bool) {
    match action {
        UiAction::Start | UiAction::Open(Screen::Setup | Screen::Lab) => (Some(Icon::Play), true),
        // Applying is what the page of an experiment's settings is for.
        UiAction::Confirm | UiAction::Retune => (Some(Icon::Check), true),
        UiAction::ResetAchievements
        | UiAction::Restart
        | UiAction::ClearDraft
        | UiAction::Open(Screen::AchievementsReset) => (Some(Icon::Reset), false),
        UiAction::Open(Screen::Load | Screen::HabitatList) => (Some(Icon::Open), false),
        UiAction::ShareHabitat => (Some(Icon::Share), false),
        UiAction::Open(Screen::Creator) => (Some(Icon::Barrier), false),
        UiAction::Open(Screen::Achievements) => (Some(Icon::Trophy), false),
        UiAction::Open(Screen::Settings | Screen::ExperimentSettings) => {
            (Some(Icon::Settings), false)
        }
        UiAction::Open(Screen::Credits) => (Some(Icon::Info), false),
        UiAction::Open(Screen::SaveDialog) => (Some(Icon::Save), false),
        // Saving is what the creator is for, and the answer its question on the way
        // out is for.
        UiAction::Open(Screen::HabitatNameDialog) | UiAction::SaveAnd => (Some(Icon::Save), true),
        UiAction::Open(Screen::MainMenu) => (Some(Icon::Menu), false),
        UiAction::Open(Screen::HabitatChange) => (Some(Icon::ChangeHabitat), false),
        UiAction::Copy(Copied::Seed) => (Some(Icon::CopySeed), false),
        UiAction::Copy(Copied::Settings) => (Some(Icon::CopyCode), false),
        UiAction::Open(Screen::Refound) | UiAction::Recolonise(true) => {
            (Some(Icon::FoundersSaved), false)
        }
        UiAction::Founders(None) | UiAction::RefoundRandom | UiAction::Recolonise(false) => {
            (Some(Icon::FoundersRandom), false)
        }
        UiAction::Describe => (Some(Icon::Description), false),
        UiAction::Languages | UiAction::Locale(_) | UiAction::LocaleOfSystem => {
            (Some(Icon::Language), false)
        }
        UiAction::Quit => (Some(Icon::Quit), false),
        UiAction::OpenLink(_) | UiAction::NextHabitat => (Some(Icon::Next), false),
        UiAction::Cancel => (Some(Icon::Back), false),
        UiAction::Undo => (Some(Icon::Undo), false),
        UiAction::Redo => (Some(Icon::Redo), false),
        UiAction::AskDelete(_) | UiAction::DeleteHabitat => (Some(Icon::Delete), false),
        UiAction::CloseNotice => (Some(Icon::Close), false),
        UiAction::Tool(tool) => (
            Some(match tool {
                Tool::Nursery => Icon::Nursery,
                Tool::Refuge => Icon::Refuge,
                Tool::Barrier => Icon::Barrier,
                Tool::Impediment => Icon::Impediment,
                Tool::TarPit => Icon::TarPit,
                Tool::Move => Icon::Move,
                Tool::Erase => Icon::Erase,
            }),
            false,
        ),
        UiAction::Open(_)
        | UiAction::Adjust(..)
        | UiAction::Edit(_)
        | UiAction::EditCode
        | UiAction::Reseed
        | UiAction::Toggle(_)
        | UiAction::OpenEverything
        | UiAction::CalloutNext
        | UiAction::Founders(Some(_))
        | UiAction::MoveTo(_)
        | UiAction::Unasked
        | UiAction::Unstage
        | UiAction::History(_)
        | UiAction::Abandon
        | UiAction::Never
        | UiAction::AskUnsaved
        | UiAction::RefoundFrom(_)
        | UiAction::Load(_)
        | UiAction::LoadHabitat(_)
        | UiAction::PickHabitat(_)
        | UiAction::Type(_)
        | UiAction::Display(_)
        | UiAction::Resolution(_)
        | UiAction::Sized(..)
        | UiAction::Dial(..)
        | UiAction::Mute(_)
        | UiAction::Discard
        | UiAction::NameIt
        | UiAction::Erase => (None, false),
    }
}

/// The picture at the head of a dialog that holds a button for `action`.
pub(crate) const fn head(action: UiAction) -> Option<Icon> {
    match action {
        UiAction::Recolonise(_) => Some(Icon::Extinct),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_screen_has_one_main_action_and_every_entry_its_icon() {
        assert_eq!(look(UiAction::Start), (Some(Icon::Play), true), "starting is the main action");
        assert_eq!(
            look(UiAction::Open(Screen::Setup)),
            (Some(Icon::Play), true),
            "a new experiment is the main entry of the menu"
        );
        assert_eq!(look(UiAction::Confirm), (Some(Icon::Check), true), "saving under a name");
        assert_eq!(
            look(UiAction::Open(Screen::HabitatNameDialog)),
            (Some(Icon::Save), true),
            "saving the habitat is what the creator is for"
        );
        assert_eq!(
            look(UiAction::Open(Screen::SaveDialog)),
            (Some(Icon::Save), false),
            "saving an experiment is one entry of the pause menu"
        );
        assert_eq!(look(UiAction::Cancel), (Some(Icon::Back), false), "back is never the main one");
        assert_eq!(look(UiAction::SaveAnd), (Some(Icon::Save), true), "save, then go on");
        assert_eq!(look(UiAction::Discard), (None, false), "giving up is not what it is for");
        let pictured = [
            (UiAction::Founders(None), Icon::FoundersRandom, "random founders in the setup"),
            (UiAction::RefoundRandom, Icon::FoundersRandom, "and in a running experiment"),
            (UiAction::Recolonise(false), Icon::FoundersRandom, "and after an extinction"),
            (UiAction::Recolonise(true), Icon::FoundersSaved, "those of the last save"),
            (UiAction::Open(Screen::Refound), Icon::FoundersSaved, "the way to choose them"),
            (UiAction::Open(Screen::HabitatChange), Icon::ChangeHabitat, "another habitat"),
            (UiAction::Copy(Copied::Seed), Icon::CopySeed, "the seed to the clipboard"),
            (UiAction::Copy(Copied::Settings), Icon::CopyCode, "every setting as a code"),
            (UiAction::Describe, Icon::Description, "the description of a habitat"),
            (UiAction::ShareHabitat, Icon::Share, "a habitat going out to others"),
            (UiAction::Undo, Icon::Undo, "a step back in the drawing"),
            (UiAction::Redo, Icon::Redo, "and forward again"),
            (UiAction::ClearDraft, Icon::Reset, "an empty drawing"),
            (UiAction::Open(Screen::HabitatList), Icon::Open, "a habitat to load"),
        ];
        for (action, picture, what) in pictured {
            assert_eq!(look(action), (Some(picture), false), "{what}");
        }
        assert_eq!(look(UiAction::Founders(Some(0))).0, None, "a save has no picture of its own");
        assert_eq!(head(UiAction::Recolonise(true)), Some(Icon::Extinct), "the question");
        assert_eq!(head(UiAction::Confirm), None, "other dialogs have a plain head");
        assert_eq!(look(UiAction::NextHabitat), (Some(Icon::Next), false), "on to the next");
        assert_eq!(look(UiAction::Restart), (Some(Icon::Reset), false), "from the start again");
        assert_eq!(
            look(UiAction::ResetAchievements),
            (Some(Icon::Reset), false),
            "removing something is not what a screen is for"
        );
        assert_eq!(
            look(UiAction::Tool(Tool::Erase)),
            (Some(Icon::Erase), false),
            "a tool shows what it does"
        );
        assert_eq!(look(UiAction::PickHabitat(2)), (None, false), "a card needs no icon");
    }
}
