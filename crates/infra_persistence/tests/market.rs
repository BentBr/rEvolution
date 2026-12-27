//! Habitats and the store, against real files: laid out, named by the store, brought.

use std::fs;
use std::path::PathBuf;

use domain_habitat::HabitatId;
use domain_i18n::DateTime;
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

/// "My Wall" came in under another name, because that one was taken.
fn renamed(name: &str) -> Imported {
    Imported::Renamed { name: name.to_owned(), wanted: "My Wall".to_owned() }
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
        theirs.import_delivery(&staged.folder, 9)?,
        Imported::Added("My Wall".to_owned()),
        "what the store brought comes in"
    );
    let got = theirs.habitats()?;
    assert!(got[0].imported && !got[0].mastered, "from somebody else, and not mastered");
    assert_eq!(got[0].item, Some(9), "it remembers which item of the store it is");
    assert_eq!(
        theirs.import_delivery(&staged.folder, 9)?,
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
    assert!(library.import_delivery(&folder, 1).is_err(), "an empty folder");
    fs::write(folder.join("readme.txt"), b"hello").expect("file");
    assert!(library.import_delivery(&folder, 1).is_err(), "no habitat file in it");
    fs::write(folder.join("fake.json"), b"{\"format\":1,\"name\":\"x\"}").expect("file");
    assert!(library.import_delivery(&folder, 1).is_err(), "a file that is no habitat");
    assert!(library.import_delivery(&dir.join("nowhere"), 1).is_err(), "no folder at all");
    assert!(library.habitats().expect("list").is_empty(), "nothing came in");
    drop(fs::remove_dir_all(&dir));
}

#[test]
fn a_habitat_its_maker_changed_is_renewed_where_it_is() -> Result<(), PersistenceError> {
    let dir = scratch("renew");
    let (maker, theirs) = (Library::new(dir.join("maker")), Library::new(dir.join("theirs")));
    let (wall, mire) = (HabitatId::TheWall.build(), HabitatId::TheMire.build());
    maker.save_habitat("My Wall", "first", &wall)?;
    theirs.save_habitat("My Wall", "", &HabitatId::Chicane.build())?;
    let first = maker.stage_habitat("My Wall", &palette())?;
    let came = theirs.import_delivery(&first.folder, 9)?;
    assert_eq!(came, renamed("My Wall 2"), "the name was taken");
    theirs.note_mastered("My Wall 2", &wall)?;

    // The maker changes the habitat and shares it again: the same item, new content.
    maker.save_habitat("My Wall", "second", &mire)?;
    let second = maker.stage_habitat("My Wall", &palette())?;
    let renewed = theirs.import_delivery(&second.folder, 9)?;
    assert_eq!(renewed, Imported::Renewed("My Wall 2".to_owned()), "in place, under its name");
    let got = theirs.habitats()?;
    assert_eq!(got.len(), 2, "no second copy");
    let theirs_now = got.iter().find(|saved| saved.name == "My Wall 2").expect("still there");
    assert_eq!(theirs_now.habitat, mire, "what the maker made of it");
    assert_eq!(theirs_now.description, "second", "with what the maker says now");
    assert!(theirs_now.imported && !theirs_now.mastered, "foreign, and to be mastered again");
    assert_eq!(theirs_now.item, Some(9), "still that item");
    assert_eq!(
        theirs.import_delivery(&second.folder, 9)?,
        Imported::Known("My Wall 2".to_owned()),
        "unchanged, nothing happens"
    );

    // Which habitat it is, the store says - never the file. A file of the same name as
    // another item touches nothing that is there, and the player's own never.
    let forger = Library::new(dir.join("forger"));
    forger.save_habitat("My Wall", "", &HabitatId::TarFields.build())?;
    let fake = forger.stage_habitat("My Wall", &palette())?;
    assert_eq!(
        theirs.import_delivery(&fake.folder, 10)?,
        renamed("My Wall 3"),
        "another item is another habitat, whatever it calls itself"
    );
    let kept = theirs.habitats()?;
    let still = kept.iter().find(|saved| saved.name == "My Wall 2").expect("still there");
    assert_eq!(still.habitat, mire, "the maker's habitat is as the maker left it");
    let listed = theirs.habitats()?;
    let untouched = listed.iter().find(|saved| saved.name == "My Wall").expect("their own");
    assert_eq!(untouched.habitat, HabitatId::Chicane.build(), "the player's own was not touched");

    // Changed by the player, a habitat of somebody else is their own and no item.
    theirs.save_habitat("My Wall 2", "mine now", &wall)?;
    let own = theirs.habitats()?;
    let changed = own.iter().find(|saved| saved.name == "My Wall 2").expect("there");
    assert!(!changed.imported && changed.item.is_none(), "their own, and not at the store");
    assert_eq!(
        theirs.import_delivery(&second.folder, 9)?,
        renamed("My Wall 4"),
        "the maker's habitat comes again, beside it"
    );
    drop(fs::remove_dir_all(&dir));
    Ok(())
}

#[test]
fn a_habitat_knows_when_it_came_and_when_it_last_changed() -> Result<(), PersistenceError> {
    let at = |day| DateTime::new(2026, 12, day, 9, 30, 0);
    let dir = scratch("dates");
    let plain = Library::new(dir.join("mine"));
    let (wall, mire) = (HabitatId::TheWall.build(), HabitatId::TheMire.build());

    plain.save_habitat("Old", "", &wall)?;
    let undated = &plain.habitats()?[0];
    assert_eq!((undated.created, undated.updated), (None, None), "no moment told, no date");

    plain.dated(at(1)).save_habitat("Bog", "", &wall)?;
    let fresh = plain.habitats()?.into_iter().find(|saved| saved.name == "Bog").expect("saved");
    assert_eq!((fresh.created, fresh.updated), (at(1), at(1)), "new: created and updated");
    plain.dated(at(5)).save_habitat("Bog", "wetter", &mire)?;
    plain.dated(at(6)).note_mastered("Bog", &mire)?;
    plain.dated(at(7)).note_shared("Bog", 3)?;
    plain.save_habitat("Bog", "wettest", &mire)?;
    let later = plain.habitats()?.into_iter().find(|saved| saved.name == "Bog").expect("saved");
    assert_eq!(later.created, at(1), "created stays what it was");
    assert_eq!(later.updated, at(5), "only a save that knows the time moves updated");

    // What goes out carries no dates; what comes in is new here on the day it comes.
    let staged = plain.stage_habitat("Bog", &palette())?;
    let theirs = Library::new(dir.join("theirs"));
    theirs.dated(at(10)).import_delivery(&staged.folder, 3)?;
    let came = &theirs.habitats()?[0];
    assert_eq!((came.created, came.updated), (at(10), at(10)), "taken in on that day");
    plain.dated(at(11)).save_habitat("Bog", "", &wall)?;
    let again = plain.stage_habitat("Bog", &palette())?;
    theirs.dated(at(12)).import_delivery(&again.folder, 3)?;
    let renewed = &theirs.habitats()?[0];
    assert_eq!((renewed.created, renewed.updated), (at(10), at(12)), "renewed: updated only");
    drop(fs::remove_dir_all(&dir));
    Ok(())
}

#[test]
fn a_deleted_habitat_is_gone_and_the_others_stay() -> Result<(), PersistenceError> {
    let dir = scratch("delete");
    let library = Library::new(dir.join("mine"));
    library.save_habitat("Bog", "", &HabitatId::TheMire.build())?;
    library.save_habitat("My Wall", "", &HabitatId::TheWall.build())?;
    library.delete_habitat("Bog")?;
    let left: Vec<String> = library.habitats()?.into_iter().map(|saved| saved.name).collect();
    assert_eq!(left, ["My Wall"], "only the one that was named is gone");
    assert!(library.delete_habitat("Bog").is_err(), "what is not there cannot be deleted");
    assert!(library.delete_habitat("../settings").is_err(), "nor anything that is no habitat");
    assert_eq!(library.habitats()?.len(), 1, "and nothing else was touched");

    // A file copied by hand: the habitat "Reef" in a file the game would not call so,
    // beside a habitat whose own file has the name that "Reef" would get.
    library.save_habitat("Reef", "", &HabitatId::Chicane.build())?;
    let folder = dir.join("mine").join("habitats");
    fs::rename(folder.join("reef.json"), folder.join("reef copy.json"))?;
    library.delete_habitat("Reef")?;
    let kept: Vec<String> = library.habitats()?.into_iter().map(|saved| saved.name).collect();
    assert_eq!(kept, ["My Wall"], "it is deleted where it is, under whatever file name");
    assert!(!folder.join("reef copy.json").exists(), "its file is gone");
    drop(fs::remove_dir_all(&dir));
    Ok(())
}
