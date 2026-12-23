//! Saving and loading the lab through the library: the file work behind the menu entries.

use std::fs;
use std::path::Path;

use domain_achievements::{AchievementId, earned};
use domain_chronicle::Chronicle;
use domain_habitat::Habitat;
use domain_i18n::DateTime;
use infra_persistence::{Library, SaveGame, Unlocked, load};

use crate::lab::Lab;
use crate::shell::Notice;

/// Saves the lab under `name` exactly as it stands, mid-lifespan included.
pub(crate) fn save_lab(library: &Library, name: &str, lab: &Lab) -> Notice {
    let achievements = earned(lab.experiment().chronicle());
    let game =
        SaveGame::new(name, lab.experiment().clone(), Some(lab.generation().clone()), achievements);
    match library.save_game(&game) {
        Ok(path) => {
            let bytes = fs::metadata(path).map_or(0, |file| file.len());
            Notice::Saved(name.to_owned(), bytes)
        }
        Err(error) => Notice::SaveFailed(error.to_string()),
    }
}

/// Loads the save at `path` into a lab with the given id.
pub(crate) fn load_lab(path: &Path, id: u32) -> Result<Lab, Notice> {
    match load(path) {
        Ok(Some(game)) => Ok(Lab::restore(id, game.experiment, game.in_progress)),
        Ok(None) => Err(Notice::LoadFailed(path.display().to_string())),
        Err(error) => Err(Notice::LoadFailed(error.to_string())),
    }
}

/// Saves a habitat from the creator under `name`.
pub(crate) fn save_habitat(library: &Library, name: &str, habitat: &Habitat) -> Notice {
    match library.save_habitat(name, habitat) {
        Ok(_) => Notice::HabitatSaved(name.to_owned()),
        Err(error) => Notice::SaveFailed(error.to_string()),
    }
}

/// Adds what `chronicle` has earned to the achievements `known` so far, each stamped
/// with `now`, and stores them. Returns the newly unlocked ones; when storing fails
/// they still count for this session.
pub(crate) fn unlock(
    library: &Library,
    known: &mut Unlocked,
    chronicle: &Chronicle,
    now: Option<DateTime>,
) -> Vec<AchievementId> {
    if known.len() >= AchievementId::ALL.len() {
        return Vec::new();
    }
    let fresh: Vec<AchievementId> =
        earned(chronicle).into_iter().filter(|id| !known.contains_key(id)).collect();
    if !fresh.is_empty() {
        known.extend(fresh.iter().map(|id| (*id, now)));
        // Best effort: a full disk must not stop the experiment; the next unlock retries.
        drop(library.save_achievements(known));
    }
    fresh
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use domain_experiment::ExperimentConfig;
    use domain_habitat::HabitatId;

    use super::*;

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
            lifespan_seconds: 1,
            ..ExperimentConfig::default()
        };
        let mut lab = Lab::new(1, config);
        for _ in 0..45 {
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
        let on_disk = fs::metadata(scratch.0.join("saves/plain-run.json.gz")).unwrap().len();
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
            matches!(save_habitat(&library, "x", &habitat), Notice::SaveFailed(_)),
            "habitat failure is shown"
        );
    }

    #[test]
    fn a_saved_habitat_is_offered_by_the_library() {
        let scratch = Scratch::new("habitat");
        let library = Library::new(&scratch.0);
        let mire = HabitatId::TheMire.build();
        assert_eq!(
            save_habitat(&library, "My Bog", &mire),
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
        assert_eq!(
            unlock(&library, &mut known, lab.experiment().chronicle(), first),
            Vec::new(),
            "nothing is earned before the first cull"
        );
        assert_eq!(library.achievements(), Unlocked::new(), "and nothing is written");
        lab.fast_forward(1);
        let fresh = unlock(&library, &mut known, lab.experiment().chronicle(), first);
        assert!(fresh.contains(&AchievementId::Abiogenesis), "the first generation: {fresh:?}");
        assert_eq!(
            known.get(&AchievementId::Abiogenesis),
            Some(&first),
            "stamped with the moment it was unlocked"
        );
        assert_eq!(library.achievements(), known, "stored for the next session");
        assert_eq!(
            unlock(&library, &mut known, lab.experiment().chronicle(), later),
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
    fn nothing_is_checked_once_everything_is_unlocked() {
        let scratch = Scratch::new("complete");
        let library = Library::new(&scratch.0);
        let mut known: Unlocked = AchievementId::ALL.into_iter().map(|id| (id, None)).collect();
        let mut lab = lab();
        lab.fast_forward(1);
        assert_eq!(
            unlock(&library, &mut known, lab.experiment().chronicle(), None),
            Vec::new(),
            "nothing left to unlock"
        );
        assert!(!scratch.0.join("achievements.json").exists(), "and no file is touched");
    }
}
