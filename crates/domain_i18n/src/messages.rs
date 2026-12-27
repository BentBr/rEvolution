//! The texts of the game by name. The wording lives in `i18n/<area>/<language>.toml`.
//!
//! Each area below is a folder; each [`Msg`] of an area is a key in that
//! folder's files, written in `snake_case` (`NewExperiment` -> `new_experiment`).

use crate::Locale;

/// One embedded file: the texts of `$area` in the language `$locale`, file `$code`.
macro_rules! source {
    ($area:literal, $locale:ident, $code:literal) => {
        Source {
            area: $area,
            locale: Locale::$locale,
            toml: include_str!(concat!("../i18n/", $area, "/", $code, ".toml")),
        }
    };
}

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
                source!($area, En, "en"), source!($area, De, "de"),
                source!($area, Fr, "fr"), source!($area, Es, "es"),
                source!($area, It, "it"), source!($area, Pt, "pt"),
                source!($area, Nl, "nl"), source!($area, Sv, "sv"),
                source!($area, Pl, "pl"), source!($area, Uk, "uk"),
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
        Title, Tagline, NewExperiment, LoadExperiment, HabitatCreator, Achievements,
        Version, Quit, Back, Settings, SettingsGraphics, SettingsDisplay, DisplayWindow,
        DisplayBorderless, DisplayFullScreen, SettingsResolution, ResolutionValue, SettingsScale,
        PercentValue, SettingsScaleHint, SettingsSound, SoundOverall, SoundMusic, SoundEffects,
        SettingsGame, OpenEverything, OpenEverythingHint,
        SoundSilent, Credits, CreditsMadeBy, CreditsBuiltWith, CreditsGraphics,
        CreditsFonts, CreditsMusic, CreditsLicence, CreditsLicenceText, CreditsFile, SettingsLanguage,
        SettingsLanguageSystem,
        SettingsLanguageFollow,
        SettingsAskUnsaved, SettingsAskUnsavedHint,
    ];
    "setup" => [
        SetupTitle, StartExperiment, FieldHabitat, FieldSeed, FieldFounders, FieldCapacity,
        FieldBrood, FieldLoci, FieldLociLimit, FieldGrowthChance, FieldGrowthBurst, GrowthRandom,
        FieldLifespan, FieldMutationRate, FieldMutationStep, FieldAncestry,
        AncestryOff, AncestryNote, AncestryTree,
        HabitatOpenPlain, HabitatTheMire, HabitatTheWall, HabitatChicane, HabitatTheIsland,
        HabitatTheMaze, HabitatTarFields, HabitatTheGauntlet, HabitatTheLabyrinth,
        HabitatTheWarren, HabitatTheCatacombs, HabitatTheMinotaur,
        HabitatPickTitle, HintHabitat, HintSeed, HintFounders, HintCapacity, HintBrood, HintLoci,
        HintLociLimit, HintGrowthChance, HintGrowthBurst, HintLifespan, HintMutationRate,
        HintMutationStep, HintAncestry, GroupPopulation, GroupLife, GroupGenome, GroupMutation,
        SeeAllHabitats, HabitatOpenPlainTake, HabitatTheMireTake, HabitatTheWallTake,
        HabitatChicaneTake, HabitatTheIslandTake, HabitatTheMazeTake, HabitatTarFieldsTake,
        HabitatTheGauntletTake, HabitatTheLabyrinthTake,
        HabitatTheWarrenTake, HabitatTheCatacombsTake, HabitatTheMinotaurTake,
        LevelEasy, LevelModerate, LevelMedium, LevelHard, LevelVeryHard, LevelUltra, LevelDeadly, HabitatOwn, SetupTypeHint, FieldOutOfRange, SeedInvalid,
        FieldDeletionChance, HintDeletionChance, CheckDeletion, FieldTopSpeed, HintTopSpeed,
        CheckRefugeSlow, FieldRefugeSlow, HintRefugeSlow, GroupMotion,
        FieldImpactVitality, FieldImpactErraticism, FieldImpactCommunity,
        FieldImpactAggression, HintImpactVitality, HintImpactErraticism, HintImpactCommunity,
        HintImpactAggression, GroupTraits,
        SettingsCode, SettingsCodeHint, CodeInvalid, CodeHabitat,
        HabitatLevel, HabitatMastered, HabitatLocked,
    ];
    "saves" => [
        NoSaves, SaveGenerations, SaveFile, PausedTitle, Resume, Restart, SaveExperiment, MainMenu, NameLabel, NameHint, DescriptionLabel, DescriptionHint,
        Save, Saved, SaveFailed, LoadFailed,
        FaultMissing, FaultDenied, FaultFull, FaultOutdated, FaultDamaged, FaultOther, NameRequired, DataFolder,
        ExperimentSettings, CopySeed, CopySettings, Copied,
    ];
    "achievements" => [
        AchievementsCount, AchievementLocked, AchievementUnlocked,
        AchievementsReset, AchievementsResetConfirm, AchievementsResetYes, AchievementsResetDone,
        AbiogenesisTitle, AbiogenesisText, FirstRefugeTitle, FirstRefugeText,
        MassExtinctionTitle, MassExtinctionText, BottleneckTitle, BottleneckText,
        LazarusTaxonTitle, LazarusTaxonText, TotalAdaptationTitle, TotalAdaptationText,
        StasisTitle, StasisText, PunctuatedTitle, PunctuatedText, CenturyTitle, CenturyText,
        MillenniumTitle, MillenniumText, DeepTimeTitle, DeepTimeText, HecatombTitle,
        HecatombText, EonTitle, EonText, SupereonTitle, SupereonText, MegadeathTitle,
        MegadeathText, GreatDyingTitle, GreatDyingText, CValueParadoxTitle, CValueParadoxText,
        TarPitTitle, TarPitText, NicheConstructionTitle, NicheConstructionText,
        AdaptiveRadiationTitle, AdaptiveRadiationText, CambrianExplosionTitle,
        CambrianExplosionText, LongTermExperimentTitle, LongTermExperimentText,
        TreeOfLifeTitle, TreeOfLifeText,
        AchievementsHabitats, AchievementsMilestones, MasteredText,
        CosmopolitanTitle, CosmopolitanText, OntogenyTitle, OntogenyText,
        ExtremophileTitle, ExtremophileText,
        PanspermiaTitle, PanspermiaText, InvasiveSpeciesTitle, InvasiveSpeciesText,
    ];
    "opening" => [
        CalloutNext,
        CalloutDone,
        CalloutCount,
        CalloutNurseryTitle,
        CalloutNurseryText,
        CalloutRefugeTitle,
        CalloutRefugeText,
        CalloutLifespanTitle,
        CalloutLifespanText,
        CalloutCullTitle,
        CalloutCullText,
        CalloutAchievementsTitle,
        CalloutAchievementsText,
        CalloutInspectTitle,
        CalloutInspectText,
        CalloutGenesTitle,
        CalloutGenesText,
        CalloutTimeTitle,
        CalloutTimeText,
        CalloutSeedTitle,
        CalloutSeedText,
        CalloutHabitatsTitle,
        CalloutHabitatsText,
        CalloutNextHabitatTitle,
        CalloutNextHabitatText,
        CalloutMutationTitle,
        CalloutMutationText,
        CalloutLineageTitle,
        CalloutLineageText,
        CalloutTraitsTitle,
        CalloutTraitsText,
        FoundersLabel,
        FoundersRandom,
        FoundersSaved,
        FoundersHint,
        FoundersPickTitle,
        FoundersNone,
        NextGenerationHeading,
        ChangeHabitat,
        NextHabitat,
                ApplyChanges,
        WasValue,
        FixedSettings,
        Preserve,
        BackToNature,
        PreserveHint,
        ExtinctTitle,
        ExtinctText,
        ExtinctRandom,
        ExtinctSaved,
        ExtinctAlways,
        ExtinctAlwaysHint,
                HistoryMoved,
        HistoryFounders,
        HistoryPreserved,
        HistoryChanged,
        PauseNow, PauseFoundersRandom, PauseNotChanged, PauseChanges, SettingsShort, FoundersChange, SettingsFrom, SettingsStaged, SettingsDiscard, HistoryShort, HistoryNone, StagedTitle, StagedText, StagedApply, StagedLeave, LoseTitle, LoseSince, LoseAll, LoseNever, LoseStay, LoseRestart, LoseSaveRestart, LoseLeave, LoseSaveLeave,
    ];
    "hud" => [
        Paused, HudLast, HudLastNone, HudBest, HudBestNone,
        HudAdaptation, HudAdaptationNone, HudGenes, TopSeed, TopGeneration, TopOverall, TopLife, TopRefuge,
        TopRefugeLabel, TopExtinctions, TopDeaths, ChartCaption, ChartLast, ControlUntil,
        ControlSkip, ControlStop, ControlSettings,
    ];
    "census" => [
        TraitVitality, TraitAggression, TraitCommunity, TraitErraticism, HintVitality,
        HintAggression, HintCommunity, HintErraticism, HintTraitOne, HintTraitAll, HintGene,
        HintGeneAll, LocusCarriers, SidePopulation, SideLegend, GeneName, GeneShare,
    ];
    "inspector" => [
        InspectHint, InspectTitle,         InspectImpeded, InspectFounder, InspectLineage, InspectBirthCopy,
        InspectBirthChanged, InspectChangedGene, InspectChangedTemperament,
        InspectGained, InspectLost, InspectAncestorsHint, InspectAncestor, InspectAncestorCopies, GeneActive, StateRefuge, StateRoaming, StateMired, StateSince,
        StateHeading, FamilyLine, HeadingRest, HeadingN, HeadingNE, HeadingE,
        HeadingSE, HeadingS, HeadingSW, HeadingW, HeadingNW, StateSlain, InspectEnergy,
    ];
    "fast_forward" => [
        FastTitle, FastGeneration, FastReached, FastTitleCounted, FastDone,
        FastEntry, FastEntryHint, FastEntryStart, FastEntryCancel,
    ];
    "creator" => [
        ToolNursery, ToolRefuge, ToolBarrier, ToolImpediment, ToolTarPit, ToolMove, ToolErase,
        CreatorClear, CreatorLoad, NameReserved, CreatorSave,
        CreatorValid, FlawOutside, FlawTooSmall, FlawOverlap, FlawWalledIn,
        FlawThin, HabitatSaved,
        CreatorShare, HabitatImported, HabitatKnown, HabitatDropHint, HabitatForeign, CreatorPublish, HabitatPublishing, HabitatPublished,         HabitatRefused, HabitatWorkshopHint, HabitatRenewed,
        CreatorEditingLabel, CreatorUnnamed, CreatorUnsaved, CreatorSaved, CreatorGroupDraw,
        CreatorGroupChange, ToolNurseryHint, ToolRefugeHint, ToolBarrierHint, ToolImpedimentHint,
        ToolTarPitHint, ToolMoveHint, ToolEraseHint,
        CreatorUndo, CreatorRedo, UnsavedTitle, UnsavedText, UnsavedSaveOpen, UnsavedOpen, UnsavedSaveLeave, UnsavedLeave, UnsavedStay,
        CreatorDelete, UnsavedDropText, HabitatDeleteTitle, HabitatDeleteText, HabitatDeleteShared, HabitatUnsubscribeTitle, HabitatUnsubscribeText, HabitatUnsubscribeYes, HabitatUnsubscribedMore, HabitatStillHere, HabitatStillHereMore, HabitatNotDeletedMore, HabitatDeleteYes, HabitatDeleteNo, HabitatDeleted, HabitatDeletedMore, HabitatPublishedMore, HabitatTermsMore, DropOpenTitle, DropAddTitle, DropText, HabitatsOwn, HabitatsBuiltIn, HabitatFindMore, HabitatOpenMore, HabitatRenamedMore, HabitatKnownMore, HabitatSharedTitle, HabitatSharedMore, HabitatSharedAsSaved, HabitatNotOne, HabitatNotOneMore, HabitatUnusable, HabitatUnusableMore, HabitatNotSaved, HabitatNotSavedMore,
        HabitatParting, HabitatPartingMore, DrawingKept,
        HabitatCreated, HabitatAdded, HabitatUpdated,
    ];
    "formats" => [
        DateTime, DecimalPoint, SizeBytes, SizeKilobytes, SizeMegabytes,
        Date,
    ];
}
