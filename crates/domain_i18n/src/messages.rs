//! The texts of the game by name. The wording lives in `i18n/<area>/<language>.toml`.
//!
//! Each area below is a folder; each [`Msg`] of an area is a key in that
//! folder's files, written in `snake_case` (`NewExperiment` -> `new_experiment`).

use crate::Locale;

macro_rules! messages {
    ($($area:literal => [$($name:ident),* $(,)?];)*) => {
        /// One text of the game. Its wording is in the TOML files of its area.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Msg {
            $($($name,)*)*
        }

        impl Msg {
            /// Every text, for exhaustive checks.
            pub const ALL: &'static [Self] = &[$($(Self::$name,)*)*];

            /// The name of the variant, as written in the code.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $($(Self::$name => stringify!($name),)*)*
                }
            }

            /// The area this text belongs to: the folder its wording is in.
            #[must_use]
            pub const fn area(self) -> &'static str {
                match self {
                    $($(Self::$name => $area,)*)*
                }
            }
        }

        /// Every translation file, embedded when the game is built.
        pub(crate) const SOURCES: &[Source] = &[
            $(
                Source {
                    area: $area,
                    locale: Locale::En,
                    toml: include_str!(concat!("../i18n/", $area, "/en.toml")),
                },
                Source {
                    area: $area,
                    locale: Locale::De,
                    toml: include_str!(concat!("../i18n/", $area, "/de.toml")),
                },
            )*
        ];
    };
}

/// One translation file: the texts of one area in one language.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Source {
    pub(crate) area: &'static str,
    pub(crate) locale: Locale,
    pub(crate) toml: &'static str,
}

messages! {
    "menu" => [
        Title, Tagline, NewExperiment, LoadExperiment, HabitatCreator, Language, Achievements,
        Version, Quit, Back, Settings, SettingsGraphics, SettingsDisplay, DisplayWindow,
        DisplayBorderless, DisplayFullScreen, SettingsResolution, ResolutionValue, SettingsScale,
        PercentValue, SettingsScaleHint, SettingsSound, SoundOverall, SoundMusic, SoundEffects,
        SoundSilent, Credits, CreditsMadeBy, CreditsBuiltWith, CreditsGraphics,
        CreditsFonts, CreditsLicence, CreditsLicenceText, CreditsFile,
    ];
    "setup" => [
        SetupTitle, StartExperiment, FieldHabitat, FieldSeed, FieldFounders, FieldCapacity,
        FieldBrood, FieldLoci, FieldLociLimit, FieldGrowthChance, FieldGrowthBurst, GrowthRandom,
        FieldLifespan, FieldMutationRate, FieldMutationStep, FieldAncestry,
        AncestryOff, AncestryNote, AncestryTree,
        HabitatOpenPlain, HabitatTheMire, HabitatTheWall, HabitatChicane,
        HabitatPickTitle, HintHabitat, HintSeed, HintFounders, HintCapacity, HintBrood, HintLoci,
        HintLociLimit, HintGrowthChance, HintGrowthBurst, HintLifespan, HintMutationRate,
        HintMutationStep, HintAncestry, GroupPopulation, GroupLife, GroupGenome, GroupMutation,
        SeeAllHabitats, HabitatOpenPlainTake, HabitatTheMireTake, HabitatTheWallTake,
        HabitatChicaneTake, HabitatOwn,
    ];
    "saves" => [
        NoSaves, SaveGenerations, SaveFile, PausedTitle, Resume, SaveExperiment, MainMenu, NameLabel, NameHint,
        Save, Saved, SaveFailed, LoadFailed, NameRequired, DataFolder,
    ];
    "achievements" => [
        AchievementsCount, AchievementLocked, AchievementUnlocked,
        AchievementsReset, AchievementsResetConfirm, AchievementsResetYes, AchievementsResetDone,
        AbiogenesisTitle, AbiogenesisText, FirstRefugeTitle, FirstRefugeText,
        MassExtinctionTitle, MassExtinctionText, BottleneckTitle, BottleneckText,
        LazarusTaxonTitle, LazarusTaxonText, TotalAdaptationTitle, TotalAdaptationText,
        StasisTitle, StasisText, PunctuatedTitle, PunctuatedText, CenturyTitle, CenturyText,
        MillenniumTitle, MillenniumText, DeepTimeTitle, DeepTimeText, HecatombTitle,
        HecatombText,
    ];
    "hud" => [
        Paused, HudLast, HudLastNone, HudBest, HudBestNone,
        HudAdaptation, HudAdaptationNone, TopSeed, TopGeneration, TopOverall, TopLife, TopRefuge,
        TopRefugeLabel, TopExtinctions, TopDeaths, ChartCaption, ChartLast, ControlUntil,
        ControlSkip, ControlStop,     ];
    "census" => [
        TraitVigor, TraitAggression,
        TraitAltruism, LocusCarriers, SidePopulation, SideLegend, GeneName, GeneShare,
    ];
    "inspector" => [
        InspectHint, InspectTitle,         InspectImpeded, InspectFounder, InspectLineage, InspectBirthCopy,
        InspectBirthChanged, InspectChangedGene, InspectChangedTemperament,
        InspectGained, InspectAncestorsHint, InspectAncestor, InspectAncestorCopies, GeneActive, StateRefuge, StateRoaming, StateSince,
        StateHeading, FamilyLine, HeadingRest, HeadingN, HeadingNE, HeadingE,
        HeadingSE, HeadingS, HeadingSW, HeadingW, HeadingNW,
    ];
    "fast_forward" => [
        FastTitle, FastGeneration, FastReached, FastTitleCounted, FastDone,
        FastEntry,
    ];
    "creator" => [
        ToolNursery, ToolRefuge, ToolBarrier, ToolImpediment, ToolMove, ToolErase, Selected,
        CreatorClear, CreatorLoad, CreatorEditing, BuiltIn, NameReserved, CreatorSave,
        CreatorHint, CreatorValid, FlawOutside, FlawTooSmall, FlawOverlap, FlawWalledIn,
        FlawThin, HabitatSaved,
    ];
    "formats" => [
        DateTime, DecimalPoint, SizeBytes, SizeKilobytes, SizeMegabytes,
    ];
}
