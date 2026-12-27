//! Habitats and the store, against real files: laid out, named by the store, brought.

use std::fs;
use std::path::PathBuf;

use domain_habitat::HabitatId;
use infra_persistence::{Imported, Library, MARKET, Palette, PersistenceError};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("revolution-market-{}-{tag}", std::process::id()));
    drop(fs::remove_dir_all(&dir));
    dir
}

const fn palette() -> Palette {
    Palette {
        around: [0, 0, 0],
        ground: [10, 60, 70],
        impediment: [90, 70, 40],
        tar_pit: [20, 20, 20],
        nursery: [60, 90, 200],
        refuge: [60, 200, 90],
        barrier: [150, 150, 150],
    }
}

#[test]
fn a_habitat_is_laid_out_alone_in_a_folder_and_comes_in_from_one() -> Result<(), PersistenceError> {
    let dir = scratch("stage");
    let mine = Library::new(dir.join("mine"));
    let wall = HabitatId::TheWall.build();
    mine.save_habitat("My Wall", "mind the gap", &wall)?;
    mine.note_mastered("My Wall", &wall)?;

    let staged = mine.stage_habitat("My Wall", &palette())?;
    assert_eq!(staged.name, "My Wall", "by its name");
    assert_eq!(staged.description, "mind the gap", "with what was written about it");
    assert_eq!(staged.item, None, "the store has not seen it yet");
    assert!(staged.folder.starts_with(mine.root().join(MARKET)), "in the folder for the store");
    let inside: Vec<_> = fs::read_dir(&staged.folder)?.collect();
    assert_eq!(inside.len(), 1, "the folder holds the file and nothing else");
    assert!(!staged.picture.starts_with(&staged.folder), "the picture lies beside it");
    assert!(fs::read(&staged.picture)?.starts_with(b"\x89PNG"), "and is a picture");

    // What an earlier try left in the folder does not go along.
    fs::write(staged.folder.join("left-over.json"), b"{}")?;
    let again = mine.stage_habitat("My Wall", &palette())?;
    assert_eq!(fs::read_dir(&again.folder)?.count(), 1, "laid out anew");

    let theirs = Library::new(dir.join("theirs"));
    assert_eq!(
        theirs.import_delivery(&staged.folder)?,
        Imported::Added("My Wall".to_owned()),
        "what the store brought comes in"
    );
    let got = theirs.habitats()?;
    assert!(got[0].imported && !got[0].mastered, "from somebody else, and not mastered");
    assert_eq!(got[0].item, None, "it is not theirs to share");
    assert_eq!(
        theirs.import_delivery(&staged.folder)?,
        Imported::Known("My Wall".to_owned()),
        "and not twice"
    );
    drop(fs::remove_dir_all(&dir));
    Ok(())
}

#[test]
fn the_name_of_the_store_stays_with_the_habitat() -> Result<(), PersistenceError> {
    let dir = scratch("item");
    let mine = Library::new(dir.clone());
    let wall = HabitatId::TheWall.build();
    mine.save_habitat("My Wall", "", &wall)?;
    mine.note_mastered("My Wall", &wall)?;
    mine.note_shared("My Wall", 4_711)?;
    let noted = mine.habitats()?;
    assert_eq!(noted[0].item, Some(4_711), "noted");
    assert!(noted[0].mastered, "and nothing else about it changed");
    assert_eq!(mine.stage_habitat("My Wall", &palette())?.item, Some(4_711), "renewed, not new");

    // Changed, it is another habitat - but the same item at the store.
    mine.save_habitat("My Wall", "", &HabitatId::TheMire.build())?;
    let changed = mine.habitats()?;
    assert_eq!(changed[0].item, Some(4_711), "the store's name stays");
    assert!(!changed[0].mastered, "mastering does not");

    assert!(mine.note_shared("No Such", 1).is_err(), "nothing saved under that name");
    assert!(mine.stage_habitat("No Such", &palette()).is_err(), "and nothing to lay out");
    drop(fs::remove_dir_all(&dir));
    Ok(())
}

#[test]
fn a_delivery_without_a_habitat_file_is_refused() {
    let dir = scratch("empty");
    let library = Library::new(dir.join("library"));
    let folder = dir.join("delivery");
    fs::create_dir_all(&folder).expect("folder");
    assert!(library.import_delivery(&folder).is_err(), "an empty folder");
    fs::write(folder.join("readme.txt"), b"hello").expect("file");
    assert!(library.import_delivery(&folder).is_err(), "no habitat file in it");
    fs::write(folder.join("fake.json"), b"{\"format\":1,\"name\":\"x\"}").expect("file");
    assert!(library.import_delivery(&folder).is_err(), "a file that is no habitat");
    assert!(library.import_delivery(&dir.join("nowhere")).is_err(), "no folder at all");
    assert!(library.habitats().expect("list").is_empty(), "nothing came in");
    drop(fs::remove_dir_all(&dir));
}
