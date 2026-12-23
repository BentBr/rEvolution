//! The translation table. One line per text: `Name => "English", "Deutsch";`.

use crate::Locale;

macro_rules! messages {
    ($($name:ident => $en:literal, $de:literal;)*) => {
        /// One text of the game. See the table in this file for the wording.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Msg {
            $($name,)*
        }

        impl Msg {
            /// Every text, for exhaustive checks.
            pub const ALL: &'static [Self] = &[$(Self::$name,)*];

            /// This text in `locale`, placeholders still in place.
            #[must_use]
            pub const fn text(self, locale: Locale) -> &'static str {
                match (self, locale) {
                    $(
                        (Self::$name, Locale::En) => $en,
                        (Self::$name, Locale::De) => $de,
                    )*
                }
            }
        }
    };
}

messages! {
    // Main menu
    Title => "rEvolution", "rEvolution";
    Tagline => "An evolution simulator", "Ein Evolutionssimulator";
    NewExperiment => "New experiment", "Neues Experiment";
    LoadExperiment => "Load experiment", "Experiment laden";
    HabitatCreator => "Habitat creator", "Habitat-Editor";
    Language => "Language: {0}", "Sprache: {0}";
    Achievements => "Achievements", "Erfolge";
    Version => "Version {0}", "Version {0}";
    Quit => "Quit", "Beenden";
    Back => "Back", "Zurück";

    // Experiment setup
    SetupTitle => "Set up the experiment", "Experiment einrichten";
    StartExperiment => "Start experiment", "Experiment starten";
    FieldHabitat => "Habitat", "Lebensraum";
    FieldSeed => "Seed", "Startwert (Seed)";
    FieldFounders => "Founders", "Gründer";
    FieldCapacity => "Carrying capacity", "Kapazität";
    FieldBrood => "Offspring per survivor (max)", "Nachkommen je Überlebendem (max.)";
    FieldLoci => "Motor genes (loci)", "Motor-Gene (Genorte)";
    FieldLifespan => "Lifespan (seconds)", "Lebensspanne (Sekunden)";
    FieldMutationRate => "Mutation rate (%)", "Mutationsrate (%)";
    FieldMutationStep => "Mutation step (%)", "Mutationsschritt (%)";
    HabitatOpenPlain => "Open Plain", "Offene Ebene";
    HabitatTheMire => "The Mire", "Der Morast";
    HabitatTheWall => "The Wall", "Die Mauer";
    HabitatChicane => "Chicane", "Schikane";

    // Load, pause, save
    NoSaves => "No saved experiments yet", "Noch keine gespeicherten Experimente";
    SaveEntry => "{0} - generation {1} (v{2})", "{0} - Generation {1} (v{2})";
    PausedTitle => "Paused", "Pausiert";
    Resume => "Resume", "Weiter";
    SaveExperiment => "Save experiment", "Experiment speichern";
    MainMenu => "Main menu", "Hauptmenü";
    NameLabel => "Name: {0}_", "Name: {0}_";
    NameHint => "Type a name, Enter saves, Esc cancels", "Namen eingeben, Enter speichert, Esc bricht ab";
    Save => "Save", "Speichern";
    Saved => "Saved as \"{0}\"", "Gespeichert als \"{0}\"";
    SaveFailed => "Saving failed: {0}", "Speichern fehlgeschlagen: {0}";
    LoadFailed => "Loading failed: {0}", "Laden fehlgeschlagen: {0}";
    NameRequired => "A name is needed", "Ein Name wird benötigt";

    DataFolder => "Files are stored in {0}", "Dateien liegen in {0}";

    // Achievements
    AchievementsCount => "{0} of {1} unlocked", "{0} von {1} freigeschaltet";
    AchievementEntry => "{0} - {1}", "{0} - {1}";
    AchievementHidden => "??? - not unlocked yet", "??? - noch nicht freigeschaltet";
    AchievementUnlocked => "Achievement unlocked: {0}", "Erfolg freigeschaltet: {0}";
    AbiogenesisTitle => "Abiogenesis", "Abiogenese";
    AbiogenesisText => "Finish the first generation", "Die erste Generation abschließen";
    FirstRefugeTitle => "First Refuge", "Erste Zuflucht";
    FirstRefugeText => "An Evoly reaches the refuge", "Ein Evoly erreicht die Zuflucht";
    MassExtinctionTitle => "Mass Extinction", "Massenaussterben";
    MassExtinctionText => "A generation ends without a single survivor", "Eine Generation endet ohne Überlebende";
    BottleneckTitle => "Bottleneck", "Flaschenhals";
    BottleneckText => "Fewer than 5% survive, but at least one does", "Weniger als 5% überleben, aber mindestens eines";
    LazarusTaxonTitle => "Lazarus Taxon", "Lazarus-Taxon";
    LazarusTaxonText => "Total adaptation after a bottleneck or an extinction", "Vollständige Anpassung nach Flaschenhals oder Aussterben";
    TotalAdaptationTitle => "Total Adaptation", "Vollständige Anpassung";
    TotalAdaptationText => "Every Evoly of a full population reaches the refuge", "Jedes Evoly einer vollen Population erreicht die Zuflucht";
    StasisTitle => "Stasis", "Stasis";
    StasisText => "Ten generations of total adaptation in a row", "Zehn Generationen vollständiger Anpassung in Folge";
    PunctuatedTitle => "Punctuated Equilibrium", "Unterbrochenes Gleichgewicht";
    PunctuatedText => "Total adaptation within the first 25 generations", "Vollständige Anpassung in den ersten 25 Generationen";
    CenturyTitle => "Century", "Jahrhundert";
    CenturyText => "Simulate 100 generations", "100 Generationen simulieren";
    MillenniumTitle => "Millennium", "Jahrtausend";
    MillenniumText => "Simulate 1,000 generations", "1.000 Generationen simulieren";
    DeepTimeTitle => "Deep Time", "Tiefenzeit";
    DeepTimeText => "Simulate 10,000 generations", "10.000 Generationen simulieren";
    HecatombTitle => "Hecatomb", "Hekatombe";
    HecatombText => "100,000 Evolies have died", "100.000 Evolies sind gestorben";

    // Heads-up display
    HudGeneration => "generation {0} | tick {1}/{2} | {3}", "Generation {0} | Tick {1}/{2} | {3}";
    Paused => "paused", "pausiert";
    HudPopulation => "population {0} | in refuge {1}", "Population {0} | in der Zuflucht {1}";
    HudLast => "last generation: {0} of {1} survived", "letzte Generation: {0} von {1} überlebten";
    HudLastNone => "last generation: -", "letzte Generation: -";
    HudBest => "most survivors: {0} of {1} (generation {2} overall)", "meiste Überlebende: {0} von {1} (Generation {2} gesamt)";
    HudBestNone => "most survivors: -", "meiste Überlebende: -";
    HudTotals => "extinctions {0} | generations overall {1} | deaths {2}", "Aussterben {0} | Generationen gesamt {1} | Tode {2}";
    HudAdaptation => "total adaptation: generation {0} overall, after {1} deaths", "vollständige Anpassung: Generation {0} gesamt, nach {1} Toden";
    HudAdaptationNone => "total adaptation: not yet", "vollständige Anpassung: noch nicht";
    KeysHint => "Space pause | 1-5 speed | 6 fast-forward until all survive | click an Evoly | Esc menu", "Leertaste Pause | 1-5 Tempo | 6 Vorspulen bis alle überleben | Evoly anklicken | Esc Menü";

    // Census
    CensusPopulation => "Population now: average (lowest - highest)", "Population jetzt: Mittel (niedrigster - höchster Wert)";
    CensusSurvivors => "Survivors of the last generation ({0})", "Überlebende der letzten Generation ({0})";
    CensusNoSurvivors => "Survivors of the last generation: none", "Überlebende der letzten Generation: keine";
    TraitVigor => "vigor", "Vitalität";
    TraitAggression => "aggression", "Aggression";
    TraitAltruism => "altruism", "Altruismus";
    TraitLine => "{0} {1} ({2} - {3})", "{0} {1} ({2} - {3})";
    LocusLine => "gene {0} {1}: {2} | {3} | {4}% of life", "Gen {0} {1}: {2} | {3} | {4}% des Lebens";

    // Evoly inspector
    InspectHint => "Click an Evoly to inspect it", "Evoly anklicken, um es zu untersuchen";
    InspectTitle => "Evoly #{0}", "Evoly Nr. {0}";
    InspectPosition => "position {0}, {1}", "Position {0}, {1}";
    StatusRoaming => "status: roaming", "Status: unterwegs";
    StatusSheltered => "status: in the refuge since tick {0}", "Status: in der Zuflucht seit Tick {0}";
    InspectAction => "now: gene {0} of {1}, heading {2}, {3} units per tick", "jetzt: Gen {0} von {1}, Richtung {2}, {3} Einheiten je Tick";
    InspectImpeded => "slowed down by an impediment", "von einer Bremszone gebremst";
    InspectGene => "{0} gene {1} {7}: ← {2} → {3} ↑ {4} ↓ {5} | {6}% of life", "{0} Gen {1} {7}: ← {2} → {3} ↑ {4} ↓ {5} | {6}% des Lebens";
    HeadingRest => "nowhere", "nirgendwohin";
    HeadingN => "N", "N";
    HeadingNE => "NE", "NO";
    HeadingE => "E", "O";
    HeadingSE => "SE", "SO";
    HeadingS => "S", "S";
    HeadingSW => "SW", "SW";
    HeadingW => "W", "W";
    HeadingNW => "NW", "NW";

    // Fast-forward
    FastTitle => "Fast-forward: stops when every Evoly survives (6 or Space stops)", "Vorspulen: stoppt, wenn jedes Evoly überlebt (6 oder Leertaste stoppt)";
    FastGeneration => "generation {0}", "Generation {0}";
    FastSurvivors => "survivors: {0} of {1}", "Überlebende: {0} von {1}";
    FastReached => "Every Evoly survived generation {0}", "Jedes Evoly hat Generation {0} überlebt";

    // Habitat creator
    ToolNursery => "Nursery", "Kinderstube";
    ToolRefuge => "Refuge", "Zuflucht";
    ToolBarrier => "Barrier", "Barriere";
    ToolImpediment => "Impediment", "Bremszone";
    ToolMove => "Move", "Verschieben";
    ToolErase => "Erase", "Löschen";
    Selected => "[{0}]", "[{0}]";
    CreatorClear => "Reset", "Zurücksetzen";
    CreatorLoad => "Load habitat", "Habitat laden";
    CreatorEditing => "Editing \"{0}\"", "Bearbeite \"{0}\"";
    BuiltIn => "{0} (built-in)", "{0} (eingebaut)";
    NameReserved => "Built-in habitats cannot be overwritten: choose another name", "Eingebaute Habitate können nicht überschrieben werden: bitte einen anderen Namen wählen";
    CreatorSave => "Save habitat", "Habitat speichern";
    CreatorHint => "Drag to draw the selected piece. Move drags a piece, Erase removes a barrier or impediment.", "Ziehen zeichnet das gewählte Element. Verschieben bewegt ein Element, Löschen entfernt Barriere oder Bremszone.";
    CreatorValid => "This habitat can be used", "Dieses Habitat ist verwendbar";
    FlawOutside => "Nursery and refuge must lie inside the habitat", "Kinderstube und Zuflucht müssen im Habitat liegen";
    FlawTooSmall => "Nursery and refuge must be at least 40 wide and high", "Kinderstube und Zuflucht müssen mindestens 40 breit und hoch sein";
    FlawOverlap => "Nursery and refuge must not overlap", "Kinderstube und Zuflucht dürfen sich nicht überlappen";
    FlawWalledIn => "A barrier covers the middle of the nursery or refuge", "Eine Barriere verdeckt die Mitte von Kinderstube oder Zuflucht";
    FlawThin => "Barriers must be at least 40 thick", "Barrieren müssen mindestens 40 dick sein";
    HabitatSaved => "Habitat saved as \"{0}\"", "Habitat gespeichert als \"{0}\"";
}
