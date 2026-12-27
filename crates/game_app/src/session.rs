//! Saving and loading the lab through the library: the file work behind the menu entries.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use domain_achievements::{AchievementId, Player, Progress, earned, earned_by_player};
use domain_chronicle::Chronicle;
use domain_experiment::{Experiment, ExperimentConfig, HabitatChoice};
use domain_genetics::Genome;
use domain_habitat::Habitat;
use domain_i18n::DateTime;
use domain_opening::PATIENCE;
use infra_persistence::{
    Career, Imported, Library, Palette, PersistenceError, SaveGame, SavedHabitat, Unlocked,
    fingerprint, load,
};

use crate::lab::Lab;
use crate::shell::{Fault, Notice};

/// Saves the lab under `name` exactly as it stands, mid-lifespan included.
pub(crate) fn save_lab(library: &Library, name: &str, lab: &Lab) -> Notice {
    let achievements = earned(lab.experiment().chronicle());
    let game = SaveGame {
        random_for_good: lab.quiet,
        ..SaveGame::new(
            name,
            lab.experiment().clone(),
            Some(lab.generation().clone()),
            achievements,
        )
    };
    match library.save_game(&game) {
        Ok(path) => {
            let bytes = fs::metadata(path).map_or(0, |file| file.len());
            Notice::Saved(name.to_owned(), bytes)
        }
        Err(error) => Notice::SaveFailed(Fault::from(&error)),
    }
}

/// Loads the save at `path` into a lab with the given id.
pub(crate) fn load_lab(path: &Path, id: u32) -> Result<Lab, Notice> {
    match load(path) {
        Ok(Some(game)) => {
            let mut lab = Lab::restore(id, game.experiment, game.in_progress);
            // What the player answered after an extinction holds for this experiment.
            if game.random_for_good {
                lab.ask_no_more();
            }
            Ok(lab)
        }
        Ok(None) => Err(Notice::LoadFailed(Fault::Missing)),
        Err(error) => Err(Notice::LoadFailed(Fault::from(&error))),
    }
}

/// A fresh experiment with these settings, founded by the population of the saved
/// experiment at `path`.
pub(crate) fn found_lab(path: &Path, id: u32, config: ExperimentConfig) -> Result<Lab, Notice> {
    match load(path) {
        Ok(Some(game)) => Ok(Lab::founded(id, config, game.experiment.genomes().to_vec())),
        Ok(None) => Err(Notice::LoadFailed(Fault::Missing)),
        Err(error) => Err(Notice::LoadFailed(Fault::from(&error))),
    }
}

/// Settles the habitat of `lab` anew with the population of the saved experiment at
/// `path`. If that cannot be read, the founders on screen stay.
pub(crate) fn refound_lab(lab: &mut Lab, path: &Path) -> Result<(), Notice> {
    let (name, founders) = founders_of(path)?;
    lab.refound(&name, founders);
    Ok(())
}

/// From the next generation on the population of the saved experiment at `path` lives
/// in the habitat of `lab`. If that cannot be read, nothing changes.
pub(crate) fn resettle_lab(lab: &mut Lab, path: &Path) -> Result<(), Notice> {
    let (name, founders) = founders_of(path)?;
    lab.resettle(&name, founders);
    Ok(())
}

/// The saved experiment at `path`: its name and the population that waits in it.
pub(crate) fn founders_of(path: &Path) -> Result<(String, Vec<Genome>), Notice> {
    match load(path) {
        Ok(Some(game)) => Ok((game.name, game.experiment.genomes().to_vec())),
        Ok(None) => Err(Notice::LoadFailed(Fault::Missing)),
        Err(error) => Err(Notice::LoadFailed(Fault::from(&error))),
    }
}

/// Saves a habitat from the creator under `name`.
pub(crate) fn save_habitat(
    library: &Library,
    name: &str,
    description: &str,
    habitat: &Habitat,
) -> Notice {
    match library.save_habitat(name, description, habitat) {
        Ok(_) => Notice::HabitatSaved(name.to_owned()),
        Err(error) => Notice::HabitatNotSaved(name.to_owned(), Fault::from(&error)),
    }
}

/// Puts the saved habitat `name` out for others. Says what happened, and where the
/// file and its picture are. `stale` says that the drawing has changes that are not
/// saved: they do not go out.
pub(crate) fn share_habitat(
    library: &Library,
    name: &str,
    palette: &Palette,
    stale: bool,
) -> (Notice, Option<PathBuf>) {
    match library.share_habitat(name, palette) {
        Ok(folder) => (Notice::HabitatShared(name.to_owned(), stale), Some(folder)),
        Err(error) => (Notice::HabitatNotSaved(name.to_owned(), Fault::from(&error)), None),
    }
}

/// Removes the saved habitat `name` for good. `unsubscribed` says that the store has
/// just stopped bringing it.
pub(crate) fn delete_habitat(library: &Library, name: &str, unsubscribed: bool) -> Notice {
    match library.delete_habitat(name) {
        Ok(()) if unsubscribed => Notice::HabitatUnsubscribed(name.to_owned()),
        Ok(()) => Notice::HabitatDeleted(name.to_owned()),
        Err(error) => Notice::HabitatStillHere(name.to_owned(), Some(Fault::from(&error))),
    }
}

/// What a habitat that came in says.
pub(crate) fn taken_in(imported: Imported) -> Notice {
    match imported {
        Imported::Added(name) => Notice::HabitatImported(name),
        Imported::Renamed { name, wanted } => Notice::HabitatRenamed { name, wanted },
        Imported::Known(name) => Notice::HabitatKnown(name),
        Imported::Renewed(name) => Notice::HabitatRenewed(name),
    }
}

/// Why a file was not taken in as a habitat: it is none, it is one the game cannot
/// use, or it could not be read at all.
pub(crate) fn refusal(error: &PersistenceError) -> Notice {
    match error {
        // No text, or text that is not what the game writes.
        PersistenceError::Format(_) | PersistenceError::Encoding(_) => Notice::HabitatNotOne,
        PersistenceError::Io(io) if io.kind() == std::io::ErrorKind::InvalidData => {
            Notice::HabitatNotOne
        }
        PersistenceError::Damaged(_) | PersistenceError::Incompatible { .. } => {
            Notice::HabitatUnusable(None)
        }
        PersistenceError::Io(_) => Notice::HabitatUnusable(Some(Fault::from(error))),
    }
}

/// Takes the habitat file at `path` in among the player's habitats.
pub(crate) fn import_habitat(library: &Library, path: &Path) -> Notice {
    library.import_habitat(path).map_or_else(|error| refusal(&error), taken_in)
}

/// What the experiment on screen has shown so far, kept up to date generation by
/// generation: a long chronicle is read once, not again after each new generation.
#[derive(Debug, Default)]
pub(crate) struct Watch {
    lab: Option<u32>,
    seen: usize,
    progress: Progress,
}

impl Watch {
    /// Takes in what the chronicle of lab `id` holds beyond what was seen already.
    pub(crate) fn follow(&mut self, id: u32, chronicle: &Chronicle) -> Progress {
        let records = chronicle.records();
        if self.lab != Some(id) || records.len() < self.seen {
            *self = Self { lab: Some(id), ..Self::default() };
        }
        for record in records.get(self.seen..).unwrap_or_default() {
            self.progress.observe(record);
        }
        self.seen = records.len();
        self.progress
    }
}

/// Notes that the habitat of the player's own the experiment lives in was mastered:
/// in its file, and in `customs`, the list the menus show. Says whether that was news.
pub(crate) fn note_own(
    library: &Library,
    customs: &mut [SavedHabitat],
    experiment: &Experiment,
) -> bool {
    let HabitatChoice::Custom { name, habitat } = &experiment.config().habitat else {
        return false;
    };
    let lived_in = |saved: &&mut SavedHabitat| {
        saved.name == *name && saved.habitat == *habitat && !saved.mastered
    };
    // A population that moved has to adapt again: where it came from does not count.
    let Some(saved) = customs.iter_mut().find(lived_in).filter(|_| experiment.adapted_here())
    else {
        return false;
    };
    // Best effort, like the career: a mark that cannot be written is earned again.
    saved.mastered = library.note_mastered(name, habitat).unwrap_or(false);
    saved.mastered
}

/// Notes in `career` what the experiment on screen has shown (`progress`) that the game
/// remembers beyond it: total adaptation, the built-in habitat it was reached in, ten
/// generations, half of a full population at home. Stores the career if any of it is
/// news, and says so.
pub(crate) fn note_progress(
    library: &Library,
    career: &mut Career,
    experiment: &Experiment,
    progress: &Progress,
) -> bool {
    let before = career.clone();
    if progress.is_adapted() {
        career.adapted.insert(fingerprint(experiment.config()));
    }
    // A population that moved has to adapt again: where it came from does not count.
    if let HabitatChoice::Preset(habitat) = experiment.config().habitat
        && !career.mastered.contains(&habitat)
        && experiment.adapted_here()
    {
        career.mastered.insert(habitat);
    }
    career.patience |= progress.generations() >= PATIENCE;
    career.half_home |= progress.half_home();
    let news = *career != before;
    if news {
        // Best effort, like the achievements themselves.
        drop(library.save_career(career));
    }
    news
}

/// Everything earned right now: by the experiment on screen (`progress`, if there is
/// one) and by the `player`, who has `known` already.
pub(crate) fn earned_now(
    progress: Option<&Progress>,
    player: &Player,
    known: &Unlocked,
) -> BTreeSet<AchievementId> {
    let mut all: BTreeSet<AchievementId> = known.keys().copied().collect();
    all.extend(progress.map_or_default(Progress::earned));
    let of_player = earned_by_player(player, &all);
    all.extend(of_player);
    all
}

/// Adds what was `earned` to the achievements `known` so far, each stamped with `now`,
/// and stores them. Returns the newly unlocked ones; when storing fails they still
/// count for this session.
pub(crate) fn unlock(
    library: &Library,
    known: &mut Unlocked,
    earned: &BTreeSet<AchievementId>,
    now: Option<DateTime>,
) -> Vec<AchievementId> {
    let fresh: Vec<AchievementId> =
        earned.iter().copied().filter(|id| !known.contains_key(id)).collect();
    if !fresh.is_empty() {
        known.extend(fresh.iter().map(|id| (*id, now)));
        // Best effort: a full disk must not stop the experiment; the next unlock retries.
        drop(library.save_achievements(known));
    }
    fresh
}

/// Spreads a moment over all the bits of a number (the finishing steps of splitmix64),
/// so that two moments close together give seeds that have nothing in common.
pub(crate) fn stirred(seconds: u64, nanos: u32) -> u64 {
    let mut mixed = seconds.wrapping_mul(1_000_000_007).wrapping_add(u64::from(nanos));
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use domain_experiment::ExperimentConfig;
    use domain_habitat::HabitatId;
    use domain_i18n::Locale;

    use super::*;
    use crate::shell::Shell;

    /// A unique scratch folder per test, removed when the guard drops.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            Self(
                std::env::temp_dir()
                    .join(format!("revolution-session-{}-{name}", std::process::id())),
            )
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.0));
        }
    }

    fn lab() -> Lab {
        let config = ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            founders: 10,
            lifespan_seconds: 5,
            ..ExperimentConfig::default()
        };
        let mut lab = Lab::new(1, config);
        // One lifespan of five seconds, and half a second of the next.
        for _ in 0..165 {
            lab.tick();
        }
        lab
    }

    #[test]
    fn a_saved_lab_loads_back_at_the_same_tick_and_evolves_identically() {
        let scratch = Scratch::new("round-trip");
        let library = Library::new(&scratch.0);
        let mut original = lab();
        let saved = save_lab(&library, "Plain run", &original);
        let on_disk = fs::metadata(scratch.0.join("saves/plain-run.revo")).unwrap().len();
        assert!(on_disk > 0, "a compressed file was written");
        assert_eq!(saved, Notice::Saved("Plain run".to_owned(), on_disk), "saved, with its size");
        let (path, summary) = library.games().unwrap().into_iter().next().expect("one save listed");
        assert_eq!(
            (summary.name.as_str(), summary.generations),
            ("Plain run", 1),
            "listed with its progress"
        );
        let mut loaded = load_lab(&path, 7).expect("loads");
        assert_eq!(loaded.id(), 7, "a new lab for the view");
        assert_eq!(
            loaded.generation().tick(),
            original.generation().tick(),
            "mid-lifespan, same tick"
        );
        for _ in 0..100 {
            original.tick();
            loaded.tick();
        }
        assert_eq!(
            loaded.experiment(),
            original.experiment(),
            "the loaded experiment evolves identically"
        );
    }

    #[test]
    fn loading_reports_missing_and_broken_files() {
        let scratch = Scratch::new("broken");
        fs::create_dir_all(&scratch.0).unwrap();
        let missing = load_lab(&scratch.0.join("nope.json"), 1).unwrap_err();
        assert!(matches!(missing, Notice::LoadFailed(_)), "missing file: {missing:?}");
        fs::write(scratch.0.join("bad.json"), "{").unwrap();
        let broken = load_lab(&scratch.0.join("bad.json"), 1).unwrap_err();
        assert!(matches!(broken, Notice::LoadFailed(_)), "broken file: {broken:?}");
    }

    #[test]
    fn saving_into_an_unusable_folder_is_reported() {
        let scratch = Scratch::new("blocked");
        fs::create_dir_all(&scratch.0).unwrap();
        // A file where the library folder should be: nothing can be created below it.
        fs::write(scratch.0.join("library"), "in the way").unwrap();
        let library = Library::new(scratch.0.join("library"));
        assert!(
            matches!(save_lab(&library, "x", &lab()), Notice::SaveFailed(_)),
            "save failure is shown"
        );
        let habitat = HabitatId::TheMire.build();
        assert!(
            matches!(save_habitat(&library, "x", "", &habitat), Notice::HabitatNotSaved(..)),
            "habitat failure is shown"
        );
    }

    #[test]
    fn a_habitat_goes_out_with_its_picture_and_comes_in_from_a_file() {
        let scratch = Scratch::new("exchange");
        let palette = Palette {
            around: [0; 3],
            ground: [1; 3],
            impediment: [2; 3],
            tar_pit: [3; 3],
            nursery: [4; 3],
            refuge: [5; 3],
            barrier: [6; 3],
        };
        let maker = Library::new(scratch.0.join("maker"));
        let nothing = share_habitat(&maker, "My Bog", &palette, false);
        let unsaved = matches!(nothing, (Notice::HabitatNotSaved(..), None));
        assert!(unsaved, "nothing saved: {nothing:?}");
        save_habitat(&maker, "My Bog", "Slow going", &HabitatId::TheMire.build());
        let (said, folder) = share_habitat(&maker, "My Bog", &palette, false);
        assert_eq!(said, Notice::HabitatShared("My Bog".to_owned(), false), "the player is told");
        let folder = folder.expect("where it lies");
        assert!(folder.join("my-bog.png").is_file(), "the picture is there to show");

        let other = Library::new(scratch.0.join("other"));
        let file = folder.join("my-bog.json");
        let taken = import_habitat(&other, &file);
        assert_eq!(taken, Notice::HabitatImported("My Bog".to_owned()), "it came in");
        let again = import_habitat(&other, &file);
        assert_eq!(again, Notice::HabitatKnown("My Bog".to_owned()), "once is enough");
        let picture = import_habitat(&other, &folder.join("my-bog.png"));
        assert_eq!(picture, Notice::HabitatNotOne, "a picture is no habitat");
        let notes = scratch.0.join("notes.json");
        fs::write(&notes, "remember the milk").unwrap();
        assert_eq!(import_habitat(&other, &notes), Notice::HabitatNotOne, "nor is any text");
        let forged = scratch.0.join("forged.json");
        fs::write(&forged, fs::read_to_string(&file).unwrap().replace("My Bog", "My Fog")).unwrap();
        assert_eq!(
            import_habitat(&other, &forged),
            Notice::HabitatUnusable(None),
            "a habitat file changed by hand is one, but not one to use"
        );
        let missing = import_habitat(&other, &folder.join("nothing.json"));
        assert_eq!(
            missing,
            Notice::HabitatUnusable(Some(Fault::Missing)),
            "and a file that cannot be read says why"
        );
        assert_eq!(other.habitats().unwrap().len(), 1, "one habitat came of all this");

        let renamed = Library::new(scratch.0.join("renamed"));
        save_habitat(&renamed, "My Bog", "", &HabitatId::TheWall.build());
        assert_eq!(
            import_habitat(&renamed, &file),
            Notice::HabitatRenamed { name: "My Bog 2".to_owned(), wanted: "My Bog".to_owned() },
            "where the name is taken it comes in under another one, and says so"
        );
        assert_eq!(
            delete_habitat(&renamed, "My Bog 2", false),
            Notice::HabitatDeleted("My Bog 2".to_owned()),
            "a habitat can be removed again"
        );
        assert_eq!(
            delete_habitat(&renamed, "My Bog", true),
            Notice::HabitatUnsubscribed("My Bog".to_owned()),
            "also one the store has just stopped bringing"
        );
        assert_eq!(
            delete_habitat(&renamed, "My Bog", false),
            Notice::HabitatStillHere("My Bog".to_owned(), Some(Fault::Missing)),
            "what is not there cannot be removed, and that is said"
        );
        assert_eq!(renamed.habitats().unwrap().len(), 0, "nothing is left");
    }

    #[test]
    fn the_answer_after_an_extinction_is_saved_with_the_experiment() {
        // It lasted only until the experiment was loaded again: then the game asked anew.
        let scratch = Scratch::new("answer");
        let library = Library::new(&scratch.0);
        let mut decided = lab();
        decided.ask_no_more();
        save_lab(&library, "Decided", &decided);
        save_lab(&library, "Open", &lab());
        let path = |name: &str| scratch.0.join("saves").join(name);
        assert!(load_lab(&path("decided.revo"), 1).expect("loads").quiet, "kept");
        assert!(!load_lab(&path("open.revo"), 2).expect("loads").quiet, "not made up");
    }

    #[test]
    fn a_saved_habitat_is_offered_by_the_library() {
        let scratch = Scratch::new("habitat");
        let library = Library::new(&scratch.0);
        let mire = HabitatId::TheMire.build();
        assert_eq!(
            save_habitat(&library, "My Bog", "A slow start", &mire),
            Notice::HabitatSaved("My Bog".to_owned()),
            "saved"
        );
        let habitats = library.habitats().unwrap();
        assert_eq!(habitats.len(), 1, "listed");
        assert_eq!(habitats[0].habitat, mire, "with its geometry");
    }

    #[test]
    fn achievements_are_unlocked_once_and_stored() {
        let scratch = Scratch::new("unlock");
        let library = Library::new(&scratch.0);
        let mut lab = Lab::new(1, ExperimentConfig::default());
        let mut known = Unlocked::new();
        let first = DateTime::new(2026, 12, 23, 18, 4, 11);
        let later = DateTime::new(2027, 1, 1, 9, 0, 0);
        let earned = |seen: &Lab| earned(seen.experiment().chronicle());
        assert_eq!(
            unlock(&library, &mut known, &earned(&lab), first),
            Vec::new(),
            "nothing is earned before the first cull"
        );
        assert_eq!(library.achievements(), Unlocked::new(), "and nothing is written");
        lab.skip(1);
        let fresh = unlock(&library, &mut known, &earned(&lab), first);
        assert!(fresh.contains(&AchievementId::Abiogenesis), "the first generation: {fresh:?}");
        assert_eq!(
            known.get(&AchievementId::Abiogenesis),
            Some(&first),
            "stamped with the moment it was unlocked"
        );
        assert_eq!(library.achievements(), known, "stored for the next session");
        assert_eq!(
            unlock(&library, &mut known, &earned(&lab), later),
            Vec::new(),
            "the same achievement is not announced twice"
        );
        assert_eq!(
            known.get(&AchievementId::Abiogenesis),
            Some(&first),
            "and keeps the moment of its first unlock"
        );
    }

    #[test]
    fn nothing_is_announced_once_everything_is_unlocked() {
        let scratch = Scratch::new("complete");
        let library = Library::new(&scratch.0);
        let mut known: Unlocked = AchievementId::ALL.into_iter().map(|id| (id, None)).collect();
        let mut lab = lab();
        lab.skip(1);
        let progress = Progress::of(lab.experiment().chronicle());
        let all = earned_now(Some(&progress), &Player::default(), &known);
        assert_eq!(unlock(&library, &mut known, &all, None), Vec::new(), "nothing left to unlock");
        assert!(!scratch.0.join("achievements.revo").exists(), "and no file is touched");
    }

    #[test]
    fn a_watch_reads_each_generation_once_and_starts_over_for_another_lab() {
        let mut lab = lab();
        let mut watch = Watch::default();
        assert_eq!(
            watch.follow(1, Lab::new(1, ExperimentConfig::default()).experiment().chronicle()),
            Progress::default(),
            "nothing before the first cull"
        );
        assert_eq!(watch.seen, 0, "nothing was taken in");
        for _ in 0..4 {
            lab.skip(1);
            assert_eq!(
                watch.follow(1, lab.experiment().chronicle()),
                Progress::of(lab.experiment().chronicle()),
                "the same as reading the whole chronicle"
            );
        }
        assert_eq!(watch.seen, 5, "five generations were taken in, each once");
        let mut other = self::lab();
        other.skip(1);
        assert_eq!(
            watch.follow(2, other.experiment().chronicle()),
            Progress::of(other.experiment().chronicle()),
            "another lab: nothing of the first one is left"
        );
        assert_eq!(watch.seen, 2, "it started over: the two generations of the other lab");
    }

    #[test]
    fn the_first_experiment_goes_as_the_game_explains_it_and_the_career_remembers() {
        // The seed every player starts with, as the shell stages it for a new player.
        let shell = Shell::new(Locale::En, &ExperimentConfig::default());
        let first = shell.staged(ExperimentConfig::default());
        let mut lab = Lab::new(1, first.clone());
        lab.skip(32);
        let records = lab.experiment().chronicle().records();
        let outcome = |generation: usize| {
            records.get(generation - 1).map(|record| (record.survivors, record.population))
        };
        assert_eq!(outcome(1), Some((1, 100)), "generation 1: one finds the refuge");
        assert_eq!(outcome(10), Some((74, 100)), "generation 10: most of them do");
        assert_eq!(outcome(32), Some((100, 100)), "generation 32: the Open Plain is mastered");
        assert!(
            records.iter().take(31).all(|record| !record.is_total_adaptation()),
            "and not before"
        );

        let scratch = Scratch::new("career");
        let library = Library::new(&scratch.0);
        let mut career = Career::default();
        let mut watch = Watch::default();
        let mut young = Lab::new(2, first.clone());
        young.skip(9);
        let early = Progress::of(young.experiment().chronicle());
        assert!(!note_progress(&library, &mut career, young.experiment(), &early), "nine: no news");
        let progress = watch.follow(1, lab.experiment().chronicle());
        assert!(note_progress(&library, &mut career, lab.experiment(), &progress), "news");
        assert!(career.patience && career.half_home, "ten generations, half of them home");
        assert_eq!(career.mastered, BTreeSet::from([HabitatId::OpenPlain]), "the habitat");
        assert_eq!(career.adapted.len(), 1, "one adapted experiment");
        assert!(!note_progress(&library, &mut career, lab.experiment(), &progress), "once");
        assert_eq!(library.career(), career, "stored for the next session");

        // Another seed counts as another experiment; a habitat of one's own masters nothing.
        let custom = HabitatChoice::Custom {
            name: "Mine".to_owned(),
            habitat: lab.experiment().habitat().clone(),
        };
        let other = Lab::new(3, ExperimentConfig { seed: 99, habitat: custom, ..first });
        assert!(note_progress(&library, &mut career, other.experiment(), &progress), "another");
        assert_eq!(career.adapted.len(), 2, "two experiments");
        assert_eq!(career.mastered.len(), 1, "still one built-in habitat");

        // The population moves on: what it reached on the plain masters no other habitat.
        lab.move_to(HabitatId::TheMaze.into());
        lab.skip(2);
        let moved = watch.follow(1, lab.experiment().chronicle());
        assert!(moved.is_adapted(), "the experiment did reach total adaptation once");
        note_progress(&library, &mut career, lab.experiment(), &moved);
        assert_eq!(career.mastered, BTreeSet::from([HabitatId::OpenPlain]), "not the maze");
    }

    #[test]
    fn the_player_earns_beyond_the_experiment_and_the_tree_comes_last() {
        let known = Unlocked::new();
        let builder = Player { habitats: 1, ..Player::default() };
        assert_eq!(
            earned_now(None, &builder, &known),
            BTreeSet::from([AchievementId::NicheConstruction]),
            "without an experiment on screen: a saved habitat counts"
        );
        let mut lab = lab();
        lab.skip(1);
        let progress = Progress::of(lab.experiment().chronicle());
        let both = earned_now(Some(&progress), &builder, &known);
        assert!(
            both.contains(&AchievementId::Abiogenesis)
                && both.contains(&AchievementId::NicheConstruction),
            "experiment and player together: {both:?}"
        );
        let nearly: Unlocked = AchievementId::ALL
            .into_iter()
            .filter(|id| {
                !matches!(id, AchievementId::TreeOfLife | AchievementId::NicheConstruction)
            })
            .map(|id| (id, None))
            .collect();
        assert!(
            !earned_now(None, &Player::default(), &nearly).contains(&AchievementId::TreeOfLife),
            "one is missing"
        );
        assert!(
            earned_now(None, &builder, &nearly).contains(&AchievementId::TreeOfLife),
            "the last one brings the tree of life with it"
        );
    }

    #[test]
    fn two_moments_close_together_give_seeds_far_apart() {
        let (first, second) = (stirred(1_800_000_000, 1), stirred(1_800_000_000, 2));
        assert_ne!(first, second, "another moment, another seed");
        assert!((first ^ second).count_ones() > 8, "and not just the last bit: {first} {second}");
        assert_eq!(stirred(5, 7), stirred(5, 7), "the same moment gives the same number");
    }

    #[test]
    fn a_habitat_of_ones_own_is_marked_once_a_full_population_got_home_in_it() {
        let scratch = Scratch::new("own-mastered");
        let library = Library::new(&scratch.0);
        let plain = HabitatId::OpenPlain.build();
        library.save_habitat("My Plain", "", &plain).unwrap();
        let mut customs = library.habitats().unwrap();
        let own = HabitatChoice::Custom { name: "My Plain".to_owned(), habitat: plain };
        let config = ExperimentConfig {
            habitat: own,
            traits: domain_genetics::TraitImpact::NONE,
            ..ExperimentConfig::default()
        };
        let mut lab = Lab::new(1, config);
        lab.skip(3);
        assert!(!note_own(&library, &mut customs, lab.experiment()), "nobody adapted yet");
        let full = (0..400).filter_map(|_| lab.skip(1)).any(|record| record.is_total_adaptation());
        assert!(full, "the plain is learnt");
        assert!(note_own(&library, &mut customs, lab.experiment()), "news");
        assert!(customs[0].mastered, "the list of the menus knows");
        assert!(library.habitats().unwrap()[0].mastered, "and so does the file");
        assert!(!note_own(&library, &mut customs, lab.experiment()), "once");
        // A built-in habitat is not one of the player's own.
        let built_in = Lab::new(2, ExperimentConfig::default());
        assert!(!note_own(&library, &mut customs, built_in.experiment()), "not a custom one");
    }
}
