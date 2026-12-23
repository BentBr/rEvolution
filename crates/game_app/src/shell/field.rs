//! The lines of the new-experiment form: what each is called and what it means.

use domain_habitat::HabitatId;
use domain_i18n::Msg;

/// One line of the form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Habitat,
    Seed,
    Founders,
    Capacity,
    Brood,
    Loci,
    LociLimit,
    GrowthChance,
    GrowthBurst,
    Lifespan,
    MutationRate,
    MutationStep,
    Ancestry,
    DeletionChance,
    TopSpeed,
    RefugeSlow,
}

/// Something of the form that is on or off. While it is off, the line it belongs
/// to is not shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Switch {
    /// Whether children can lose a motor gene.
    Deletion,
    /// Whether Evolies slow down inside the refuge.
    RefugeSlow,
}

impl Switch {
    pub(crate) const fn label(self) -> Msg {
        match self {
            Self::Deletion => Msg::CheckDeletion,
            Self::RefugeSlow => Msg::CheckRefugeSlow,
        }
    }
}

impl Field {
    /// Every line, in the order of the enum. Only the tests need the whole list.
    #[cfg(test)]
    pub(crate) const ALL: [Self; 16] = [
        Self::Habitat,
        Self::Seed,
        Self::Founders,
        Self::Capacity,
        Self::Brood,
        Self::Loci,
        Self::LociLimit,
        Self::GrowthChance,
        Self::GrowthBurst,
        Self::Lifespan,
        Self::MutationRate,
        Self::MutationStep,
        Self::Ancestry,
        Self::DeletionChance,
        Self::TopSpeed,
        Self::RefugeSlow,
    ];

    /// What switches this line on and off, if anything does.
    pub(crate) const fn switch(self) -> Option<Switch> {
        match self {
            Self::DeletionChance => Some(Switch::Deletion),
            Self::RefugeSlow => Some(Switch::RefugeSlow),
            _ => None,
        }
    }

    pub(crate) const fn label(self) -> Msg {
        match self {
            Self::Habitat => Msg::FieldHabitat,
            Self::Seed => Msg::FieldSeed,
            Self::Founders => Msg::FieldFounders,
            Self::Capacity => Msg::FieldCapacity,
            Self::Brood => Msg::FieldBrood,
            Self::Loci => Msg::FieldLoci,
            Self::LociLimit => Msg::FieldLociLimit,
            Self::GrowthChance => Msg::FieldGrowthChance,
            Self::GrowthBurst => Msg::FieldGrowthBurst,
            Self::Lifespan => Msg::FieldLifespan,
            Self::MutationRate => Msg::FieldMutationRate,
            Self::MutationStep => Msg::FieldMutationStep,
            Self::Ancestry => Msg::FieldAncestry,
            Self::DeletionChance => Msg::FieldDeletionChance,
            Self::TopSpeed => Msg::FieldTopSpeed,
            Self::RefugeSlow => Msg::FieldRefugeSlow,
        }
    }
}

impl Field {
    /// What the tooltip of this line explains.
    pub(crate) const fn hint(self) -> Msg {
        match self {
            Self::Habitat => Msg::HintHabitat,
            Self::Seed => Msg::HintSeed,
            Self::Founders => Msg::HintFounders,
            Self::Capacity => Msg::HintCapacity,
            Self::Brood => Msg::HintBrood,
            Self::Loci => Msg::HintLoci,
            Self::LociLimit => Msg::HintLociLimit,
            Self::GrowthChance => Msg::HintGrowthChance,
            Self::GrowthBurst => Msg::HintGrowthBurst,
            Self::Lifespan => Msg::HintLifespan,
            Self::MutationRate => Msg::HintMutationRate,
            Self::MutationStep => Msg::HintMutationStep,
            Self::Ancestry => Msg::HintAncestry,
            Self::DeletionChance => Msg::HintDeletionChance,
            Self::TopSpeed => Msg::HintTopSpeed,
            Self::RefugeSlow => Msg::HintRefugeSlow,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Down,
    Up,
}

/// The translated name of a built-in habitat.
pub(crate) const fn preset_name(id: HabitatId) -> Msg {
    match id {
        HabitatId::OpenPlain => Msg::HabitatOpenPlain,
        HabitatId::TheMire => Msg::HabitatTheMire,
        HabitatId::TheWall => Msg::HabitatTheWall,
        HabitatId::Chicane => Msg::HabitatChicane,
    }
}
