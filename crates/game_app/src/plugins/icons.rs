//! The icons of the interface and where their pictures are.

/// The pictures of `assets/icons`: white, 24 px, tinted by whoever shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Icon {
    Back,
    Barrier,
    Check,
    Erase,
    Impediment,
    TarPit,
    Language,
    Move,
    Nursery,
    Open,
    Play,
    Plus,
    Minus,
    Quit,
    Refuge,
    Reset,
    Save,
    Trophy,
    Undo,
    Menu,
    Settings,
    Info,
    Next,
    Pause,
    Close,
    Until,
    /// A jar: the generation is preserved.
    Preserve,
    /// A leaf: back to nature.
    Nature,
    Sound,
    Muted,
    Dice,
    Locked,
    Mastered,
    FoundersRandom,
    FoundersSaved,
    Extinct,
    ChangeHabitat,
    /// Sliders and a pencil: the settings of the running experiment.
    ChangeSettings,
    /// Two sheets, the die of the seed on the front one.
    CopySeed,
    /// Two sheets, brackets on the front one: every setting as a code.
    CopyCode,
    Population,
    Ancestry,
    Warning,
    Description,
    /// A sheet with a dot: changes that are not on disk.
    Unsaved,
    /// A sheet going out: to others.
    Share,
    Redo,
    /// A bin: gone for good.
    Delete,
    /// A sheet coming down: a file dropped on the window.
    DropFile,
    /// A sheet coming in from others, by itself.
    FromOthers,
}

impl Icon {
    /// Where the picture is, below `assets/`.
    pub(crate) const fn path(self) -> &'static str {
        match self {
            Self::Back => "icons/back.png",
            Self::Barrier => "icons/barrier.png",
            Self::Check => "icons/check.png",
            Self::Erase => "icons/erase.png",
            Self::Impediment => "icons/impediment.png",
            Self::TarPit => "icons/tar_pit.png",
            Self::Language => "icons/language.png",
            Self::Move => "icons/move.png",
            Self::Nursery => "icons/nursery.png",
            Self::Open => "icons/open.png",
            Self::Play => "icons/play.png",
            Self::Plus => "icons/plus.png",
            Self::Minus => "icons/minus.png",
            Self::Quit => "icons/quit.png",
            Self::Refuge => "icons/refuge.png",
            Self::Reset => "icons/reset.png",
            Self::Save => "icons/save.png",
            Self::Trophy => "icons/trophy.png",
            Self::Undo => "icons/undo.png",
            Self::Menu => "icons/menu.png",
            Self::Settings => "icons/settings.png",
            Self::Info => "icons/info.png",
            Self::Next => "icons/next.png",
            Self::Pause => "icons/pause.png",
            Self::Close => "icons/close.png",
            Self::Until => "icons/until.png",
            Self::Preserve => "icons/preserve.png",
            Self::Nature => "icons/nature.png",
            Self::Sound => "icons/sound.png",
            Self::Muted => "icons/muted.png",
            Self::Dice => "icons/dice.png",
            Self::Locked => "icons/habitat_locked.png",
            Self::Mastered => "icons/mastered.png",
            Self::FoundersRandom => "icons/founders_random.png",
            Self::FoundersSaved => "icons/founders_saved.png",
            Self::Extinct => "icons/extinct.png",
            Self::ChangeHabitat => "icons/change_habitat.png",
            Self::ChangeSettings => "icons/change_settings.png",
            Self::CopySeed => "icons/copy_seed.png",
            Self::CopyCode => "icons/copy_code.png",
            Self::Population => "icons/population.png",
            Self::Ancestry => "icons/ancestry.png",
            Self::Warning => "icons/warning.png",
            Self::Description => "icons/description.png",
            Self::Unsaved => "icons/unsaved.png",
            Self::Share => "icons/share.png",
            Self::Redo => "icons/redo.png",
            Self::Delete => "icons/delete.png",
            Self::DropFile => "icons/drop_file.png",
            Self::FromOthers => "icons/from_others.png",
        }
    }
}
