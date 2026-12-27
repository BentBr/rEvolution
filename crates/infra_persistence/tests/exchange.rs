//! A habitat goes out to somebody else and comes in from somebody else.

use std::fs;
use std::path::PathBuf;

use domain_habitat::HabitatId;
use infra_persistence::{Imported, Library, Palette, PersistenceError, SHARED};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("revolution-exchange-{name}-{}", std::process::id()));
        drop(fs::remove_dir_all(&dir));
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.0));
    }
}

const PALETTE: Palette = Palette {
    around: [0, 0, 0],
    ground: [10, 20, 30],
    impediment: [40, 40, 40],
    tar_pit: [50, 50, 50],
    nursery: [60, 60, 60],
    refuge: [70, 70, 70],
    barrier: [80, 80, 80],
};

#[test]
fn a_shared_habitat_reaches_another_player_unmastered_with_its_picture() {
    let scratch = Scratch::new("share");
    let (mine, theirs) =
        (Library::new(scratch.0.join("mine")), Library::new(scratch.0.join("theirs")));
    let wall = HabitatId::TheWall.build();
    mine.save_habitat("My Wall", "Find the gap.", &wall).expect("save");
    assert!(mine.note_mastered("My Wall", &wall).expect("note"), "mastered at home");

    let folder = mine.share_habitat("My Wall", &PALETTE).expect("share");
    assert_eq!(folder, scratch.0.join("mine").join(SHARED), "the folder for others");
    let picture = fs::read(folder.join("my-wall.png")).expect("the picture");
    assert_eq!(&picture[..8], b"\x89PNG\r\n\x1a\n", "a PNG file beside the habitat");
    assert!(mine.habitats().expect("list")[0].mastered, "the player's own stays mastered");

    let taken = theirs.import_habitat(&folder.join("my-wall.json")).expect("import");
    assert_eq!(taken, Imported::Added("My Wall".to_owned()), "under its name");
    let got = theirs.habitats().expect("list");
    assert_eq!(got.len(), 1, "one habitat came in");
    assert_eq!(
        (got[0].name.as_str(), got[0].description.as_str()),
        ("My Wall", "Find the gap."),
        "as written"
    );
    assert_eq!(got[0].habitat, wall, "the very habitat");
    assert!(!got[0].mastered, "nobody has mastered it here");
    assert!(got[0].imported, "and it is known to come from elsewhere");
    assert!(!mine.habitats().expect("list")[0].imported, "the maker's own does not");

    let again = theirs.import_habitat(&folder.join("my-wall.json")).expect("import");
    assert_eq!(again, Imported::Known("My Wall".to_owned()), "not taken in twice");
    assert_eq!(theirs.habitats().expect("list").len(), 1, "still one");
}

#[test]
fn a_habitat_from_elsewhere_gets_a_name_of_its_own_and_keeps_where_it_came_from() {
    let scratch = Scratch::new("names");
    let (mine, theirs) =
        (Library::new(scratch.0.join("mine")), Library::new(scratch.0.join("theirs")));
    let (wall, bog) = (HabitatId::TheWall.build(), HabitatId::TheMire.build());
    mine.save_habitat("Home", "", &wall).expect("save");
    theirs.save_habitat("home!", "", &bog).expect("save");
    let folder = mine.share_habitat("Home", &PALETTE).expect("share");

    let taken = theirs.import_habitat(&folder.join("home.json")).expect("import");
    let renamed = Imported::Renamed { name: "Home 2".to_owned(), wanted: "Home".to_owned() };
    assert_eq!(taken, renamed, "the file name was taken, and it says so");
    let got = theirs.habitats().expect("list");
    assert_eq!(got.len(), 2, "the player's own was not replaced");
    let foreign = got.iter().find(|saved| saved.name == "Home 2").expect("the new one");
    assert_eq!(foreign.habitat, wall, "the habitat that came in");

    // Mastered and saved again as it is: still mastered, still from elsewhere.
    assert!(theirs.note_mastered("Home 2", &wall).expect("note"), "mastered");
    theirs.save_habitat("Home 2", "Mine now?", &wall).expect("save");
    let kept = theirs.habitats().expect("list");
    let kept = kept.iter().find(|saved| saved.name == "Home 2").expect("still there");
    assert!(kept.mastered && kept.imported, "unchanged, it stays what it was");
    // Changed, it is the player's own habitat.
    theirs.save_habitat("Home 2", "", &bog).expect("save");
    let changed = theirs.habitats().expect("list");
    let changed = changed.iter().find(|saved| saved.name == "Home 2").expect("still there");
    assert!(!changed.mastered && !changed.imported, "another habitat: the player's own");
}

#[test]
fn what_is_no_habitat_of_the_game_does_not_come_in() {
    let scratch = Scratch::new("refused");
    let library = Library::new(scratch.0.join("mine"));
    fs::create_dir_all(&scratch.0).expect("folder");
    let file = |name: &str, content: &str| {
        let path = scratch.0.join(name);
        fs::write(&path, content).expect("write");
        path
    };
    let missing = library.import_habitat(&scratch.0.join("nothing.json"));
    assert!(matches!(missing, Err(PersistenceError::Io(_))), "no such file: {missing:?}");
    let text = library.import_habitat(&file("notes.txt", "hello"));
    assert!(matches!(text, Err(PersistenceError::Format(_))), "not JSON: {text:?}");
    let other = library.import_habitat(&file("other.json", r#"{"format":99,"name":"x"}"#));
    assert!(
        matches!(other, Err(PersistenceError::Incompatible { .. })),
        "another format: {other:?}"
    );
    let huge = library.import_habitat(&file("huge.json", &" ".repeat(2 * 1024 * 1024)));
    assert!(matches!(huge, Err(PersistenceError::Damaged(_))), "too large to be read: {huge:?}");

    // A real file, changed after it was sealed: a refuge moved by hand.
    let maker = Library::new(scratch.0.join("maker"));
    maker.save_habitat("Wall", "", &HabitatId::TheWall.build()).expect("save");
    let folder = maker.share_habitat("Wall", &PALETTE).expect("share");
    let sealed = fs::read_to_string(folder.join("wall.json")).expect("read");
    let changed = sealed.replacen("\"name\":\"Wall\"", "\"name\":\"Walls\"", 1);
    assert_ne!(sealed, changed, "the name was found and changed");
    let edited = library.import_habitat(&file("edited.json", &changed));
    assert!(
        matches!(edited, Err(PersistenceError::Damaged(_))),
        "the seal no longer fits: {edited:?}"
    );
    // The same file without its seal: made by hand, or by somebody who took it off.
    let (before, rest) = sealed.split_once("\"seal\":\"").expect("a seal");
    let (_, after) = rest.split_once("\",").expect("its end");
    let unsealed = format!("{before}{after}");
    assert!(!unsealed.contains("seal"), "the seal is gone: {unsealed}");
    let bare = library.import_habitat(&file("bare.json", &unsealed));
    assert!(matches!(bare, Err(PersistenceError::Damaged(_))), "no seal, no entry: {bare:?}");
    let not_a_file = library.import_habitat(&folder);
    assert!(matches!(not_a_file, Err(PersistenceError::Damaged(_))), "a folder: {not_a_file:?}");
    assert!(library.habitats().expect("list").is_empty(), "nothing of all this came in");
    let unknown = library.share_habitat("Nowhere", &PALETTE);
    assert!(matches!(unknown, Err(PersistenceError::Io(_))), "nothing to share: {unknown:?}");
}

#[test]
fn a_file_sealed_before_habitats_could_come_in_is_still_read() {
    // Written by the build before this one: no word about where it came from, and a
    // seal that does not cover one.
    let scratch = Scratch::new("old");
    let library = Library::new(scratch.0.join("mine"));
    library.save_habitat("Old", "", &HabitatId::TheWall.build()).expect("save");
    let path = scratch.0.join("mine/habitats/old.json");
    let stored = fs::read_to_string(&path).expect("read");
    assert!(stored.contains("\"imported\":false"), "the file says where it is from: {stored}");
    let before = stored.replacen(",\"imported\":false", "", 1);
    assert_ne!(stored, before, "the line was there and is gone");
    fs::write(&path, before).expect("write");
    let got = library.habitats().expect("list");
    assert_eq!(got.len(), 1, "the seal of an own habitat is the one it always was");
    assert!(!got[0].imported, "and it is the player's own");
}
