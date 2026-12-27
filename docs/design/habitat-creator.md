# The habitat creator: dropping, loading, deleting

Design of 27 December 2026. Playable: the page "Habitat creator" of
<https://claude.ai/artifact/49LBDZxiqKySSnHHMES2X8>. Sizes are for a window of 1280 x 720 at
100 % UI scale.

**Status:** built on 27 December 2026, in all ten languages. Where the game differs from this
page, and what has not been tried by hand: section 10. The rules as built are in
`docs/concept/04-generation.md` (the creator) and `docs/concept/06-experiment-and-playback.md`
(lists, dropping, deleting, the overlay).

## 1. The creator

Three areas, one job each. Files are at the top, drawing on the left, information at the bottom.

| Area | Place | Holds |
|---|---|---|
| Top bar | 66 px, `abyss`, 2 px `line` below | Back; "Editing" and the name; the state; Load, Share, Delete; Save |
| Tool rail | left, 120 px, `hull` | "Draw": nursery, refuge, barrier, impediment, tar pit. "Change": move, erase. Below them: undo and redo, then Reset |
| Habitat | 1056 x 594, centred in the rest | nothing but the habitat |
| Bottom bar | 60 px, `abyss` | left: the hint. Right, 350 px: the verdict |

- **What is open** (top left): "Editing" in `mist` 15 px, the name in Fredoka 22 px. Beside it the
  state: `unsaved` icon and "Unsaved changes" in `evoly`, or `check` and "Saved" in `kelp`. A new,
  untouched habitat shows no state.
- **Can it be used** (bottom right): the whole field changes. Usable: `#17523f` with `#d3f9dd` text and
  `check`. Not usable: `ember` with `ink` text, `warning` and the flaw. Save is then switched off
  (`hull` with `mist`).
- **What to do** (bottom left): icon, name and one sentence of the **chosen tool only**. The long
  text `creator_hint` goes away.
- **Tools:** 104 x 61 px, icon above the word, `lift`. The chosen one is `shell` with `ink`. Amber
  is left for Save, so there is one amber button on the screen.
- **Load, Share, Delete** are `lift` with icon and word, at least 44 px high; words may take two
  lines (`max-width` 170 px). Save stands apart, 24 px to the right. Share and Delete are
  there only when the open habitat is one of the player's own saved ones. At a store Share reads
  "Share in the Workshop", as today.
- **Delete says "Delete habitat", not "Delete":** in German the tool Erase is already called
  "Löschen". For a habitat the player is subscribed to it says "Delete & unsubscribe" (section 4).
- **Reset** belongs to drawing: in the rail, as an outline (2 px `edge`), not a tool. It
  empties the drawing and keeps the name; it can be undone, so it asks nothing.
- **Undo and redo:** two buttons side by side in the rail, 50 x 44 px each, icon only (`undo`, `redo`),
  with their names as tooltips. Nothing to undo: `water` with a dim icon, no click. Ctrl+Z
  (Cmd+Z on a Mac) undoes; Ctrl+Shift+Z, Cmd+Shift+Z and Ctrl+Y redo.
  - One step is one finished action: a piece drawn, moved or erased, or a reset. A click that changes
    nothing is no step. 50 steps are kept.
  - A new action empties redo. Loading, opening a dropped file and deleting empty both; saving empties
    neither.
  - Undone back to what was last saved, the state reads "Saved" again.
  - They work on the drawing only, never on a save, a deletion or a file.

## 2. Unsaved changes

Unsaved means: the drawing differs from what was last saved or loaded. The dialog
"Save your changes first?" comes before Back, Load and an opened drop.

- Three ways out: *Keep editing* (outline), *Open without saving* (`lift`), *Save and open* (amber).
  The last two name what happens: open or leave.
- Escape means *Keep editing*. A habitat without a name asks for the name first and then goes on.
- **Saving comes first.** After *Save and open* or *Save and leave* the player stays at the drawing
  until it is on disk. If it cannot be saved, they are still there, with the drawing and the
  overlay that says why. A name counts only once the habitat is saved under it.
- While the drawing has a flaw, the save button is switched off; the other two still work.
- **After a drop** the new habitat is among the player's habitats already, whatever is chosen. The
  dialog says so.

## 3. Dropping a file

The same on the load screen and in the creator. Bevy sends `FileDragAndDrop::HoveredFile`,
`HoveredFileCanceled` and `DroppedFile`. The position of the pointer is not known during a drag, so
nothing follows it: the file under the pointer is drawn by the system.

| Time | What happens |
|---|---|
| file enters the window | shade `#051216` at 72 % over everything; `assets/ui/drop_frame.png` 12 px inside the window; plate in the middle, 440 px wide, `hull`, 3 px `evoly`; `overlay_hover` loops at 128 px, 1.3 s a round |
| file leaves the window | all of it goes, at once |
| let go, 0 s | the words on the plate go, the picture moves to its middle, `overlay_import` plays once (0.95 s, 12 pictures); the plate's rim turns `kelp` |
| 1.2 s | shade and plate go; the habitat's picture flies to its place in 0.45 s, slow at both ends |
| 1.65 s | load screen: it is the first card of "Your habitats", with a 4 px `kelp` ring for 2.5 s. Creator: it fills the canvas and is open. The overlay appears, with the last picture of `overlay_import` (it has played already) |

- **The player has it already:** `overlay_known`, rim `spawn`, no flight; the ring goes round the
  card that exists.
- **Not a habitat, or damaged:** `overlay_refused`, rim `ember`, no flight, nothing changes.
- **Unsaved changes in the creator:** no flight; the dialog of section 2 comes at 1.2 s. After
  *Save and open* one overlay tells both: the new one is yours and open, and `drawing_kept` names
  the drawing that was saved.
- **Several files at once:** one after the other, on the load screen; the creator opens the last,
  also when the dialog of section 2 is already open for the first.
- **Scale and window:** the flight starts in the middle of the real window and lands on the card or
  the canvas at every UI scale and window shape.
- **At a store** no files are taken in: no shade, no frame, no plate.
- The film on the canvas flies from the plate's middle; the plate itself never moves.

## 4. The load screen

- **"Your habitats" comes first**, then "Built-in habitats". Newest first. No suffix "(built-in)" any more.
- Beside the first title: a dashed box with `drop_file` and the drop hint; at a store
  `from_others` and the Workshop hint. Without own habitats the first part is only this line.
- Cards stand four abreast, 277.5 px wide, with the whole habitat at 16:9 as their picture; name
  Fredoka 19 px, text at 16/20 px.
- **Delete:** a 44 x 44 px button with `delete` at the lower right of every own card, never on a
  built-in one. `lift`, `ember` with `ink` when pointed at. A click on it does not open the habitat.
- **The dialog** shows the habitat's picture and name, says what is lost and what is not, and has
  *Keep it* (outline, also Escape and Enter) and *Delete habitat* (`ember`).
- After it the card is gone, the rest closes up, and the overlay says so. Deleted in the creator, the
  canvas is a new, empty habitat.
- **A habitat the player is subscribed to** (Workshop): every delete button, the tooltip on the card
  and the dialog say **"Delete & unsubscribe"**. The game first ends the subscription at Steam and
  deletes the habitat only when Steam has confirmed it: so it cannot come back at the next
  start. While Steam has not answered (it has 15 seconds) the overlay says `habitat_parting` and
  stays; pressing the button again asks nothing twice. Without an answer nothing is deleted, and the overlay says `habitat_still_here`. The same
  when the game was started without Steam. If the player has already unsubscribed on Steam, it is an ordinary
  "Delete habitat".
- **A habitat the player shared:** the dialog adds `habitat_delete_shared`: it stays in the Workshop.
  If the player is subscribed to it as well, it is "Delete & unsubscribe" with that line, and does
  not come back as somebody else's.

## 5. The overlay

Every save, delete, import and export shows it, and every failure. It replaces the line of text under
the buttons and the one under the rows.

- 476 px wide, as high as its text; 14 px below the top bar, in the middle of the habitat (creator)
  or of the window (load screen). `abyss`, opaque, radius 18 px, rim 2 px in the colour of the outcome.
- Picture 96 x 96 px, title Fredoka 20/25 px, one sentence Atkinson 17/23 px, a close button.
- It slides in from 22 px above in 0.24 s. Good news stays 5 s; bad news stays until it is closed
  or something else happens. A new overlay replaces the old one.
- **Nothing is clicked through it.** A click on the overlay reaches only its close button, never the
  card below; the shade of a dropped file takes every click.
- **Never over a button of the top bar.** The achievement toast moves too: below the top bar, at
  the right edge, at most 300 px wide in the creator. Both fit side by side.
- **Without motion** (a later setting): last picture at once, no slide, no flight.

| What happened | Picture | Rim | Title | Sentence |
|---|---|---|---|---|
| Saved | `overlay_save` | `kelp` | `habitat_saved` | `habitat_find_more` |
| Taken in | `overlay_import` | `kelp` | `habitat_imported` | `habitat_find_more`, in the creator `habitat_open_more`; after *Save and open* also `drawing_kept` |
| Taken in, name was taken | `overlay_import` | `kelp` | `habitat_imported` | `habitat_renamed_more` |
| There already | `overlay_known` | `spawn` | `habitat_known` | `habitat_known_more` |
| Shared as a file | `overlay_export` | `kelp` | `habitat_shared_title` | `habitat_shared_more`; with unsaved changes `habitat_shared_as_saved` |
| On its way to the Workshop | `overlay_export`, stopped at picture 8 | `spawn` | `habitat_publishing` | none; stays until Steam answers |
| In the Workshop | `overlay_export`, last picture | `kelp` | `habitat_published` | `habitat_published_more` |
| In the Workshop, terms open | `overlay_known` | `spawn` | `habitat_published` | `habitat_terms_more`; stays until it is closed |
| Renewed by its maker | `overlay_import` | `kelp` | `habitat_renewed` | none |
| Workshop said no | `overlay_refused` | `ember` | `habitat_refused` | none |
| Deleted | `overlay_delete` | `mist` | `habitat_deleted` | `habitat_deleted_more` |
| Deleted and unsubscribed | `overlay_delete` | `mist` | `habitat_deleted` | `habitat_unsubscribed_more` |
| Steam is asked to end the subscription | `overlay_delete`, stopped at picture 8 | `spawn` | `habitat_parting` | `habitat_parting_more`; stays until Steam answers |
| Steam did not end the subscription | `overlay_refused` | `ember` | `habitat_still_here` | `habitat_still_here_more` |
| The file could not be removed | `overlay_refused` | `ember` | `habitat_still_here` | `habitat_not_deleted_more` |
| Not a habitat | `overlay_refused` | `ember` | `habitat_not_one` | `habitat_not_one_more` |
| Damaged or changed by hand | `overlay_refused` | `ember` | `habitat_unusable` | `habitat_unusable_more` |
| Could not be saved | `overlay_refused` | `ember` | `habitat_not_saved` | `habitat_not_saved_more`, or the other cause |

## 6. Graphics

- `assets/ui/overlay_hover.png`, `assets/ui/overlay_import.png`, `assets/ui/overlay_save.png`,
  `assets/ui/overlay_export.png`, `assets/ui/overlay_delete.png`, `assets/ui/overlay_refused.png`,
  `assets/ui/overlay_known.png`: 2304 x 192 px, 12 pictures of 192 px in a row, in full colour
  (no tint). Shown at 96 px, on the plate at 128 px. `overlay_hover` loops, the others play once and
  stop at the last picture.
- `assets/ui/drop_frame.png`: 192 x 192 px, white, tinted `evoly`. Nine-slice with a border of 48 px;
  the sides are **tiled**, not stretched, so that the dashes keep their length. Drawn at half size.
- `assets/icons/delete.png`, `assets/icons/share.png`, `assets/icons/from_others.png`,
  `assets/icons/drop_file.png`, `assets/icons/unsaved.png`,
  `assets/icons/redo.png` (`undo` exists): 96 px, white, tinted like every icon.
- Sources: `docs/design/svg/ui` and `docs/design/svg/icons`.

## 7. Easier to read, everywhere

These hold for the whole game, not only for the creator:

- **Text:** 17/23 px for reading, 18/26 px in dialogs, 16/20 px on cards, 15 px is the smallest.
  Titles: dialogs 26, sections 22, cards 19 px.
- **Contrast:** at least 4.5 : 1. The new pairs have 6 : 1 or more.
- **Four kinds of buttons:** amber (what the screen is for, one per screen), `lift` (everything
  else), outline (step back, cancel), `ember` (something is lost). At least 44 px high.
- **Chosen is `shell`**, not amber: the tool in the creator, the chosen option of a setting and the
  running speed. A switched-on checkbox and the sliders stay amber.
- **Dialogs:** a question (up to three answers) is 640 px wide, 660 px with three answers, 520 px
  with a text field; its answers stand in one row at the right, the way on last. A menu with more
  buttons (the pause menu) stays a 440 px column.
- **A colour never speaks alone:** an icon or a word goes with it.
- **Buttons name what happens:** "Delete habitat" and "Keep it", never "Yes" and "No".
- **A text field** has a frame (2 px `edge`, `evoly` while active), a label above it and a blinking
  caret instead of "Name: _".

## 8. Texts

New keys, English and German. All of them are written in the ten languages of the game
(`crates/domain_i18n/i18n/creator`). Existing keys stay, except that `creator_hint` and the
`built_in` suffix are no longer used on these screens, and `name_label` is the bare word ("Name")
above the text field.

| Key | English | German |
|---|---|---|
| `creator_editing_label` | Editing | In Arbeit |
| `creator_unnamed` | New habitat | Neues Habitat |
| `creator_unsaved` | Unsaved changes | Nicht gespeichert |
| `creator_saved` | Saved | Gespeichert |
| `creator_group_draw` | Draw | Zeichnen |
| `creator_group_change` | Change | Ändern |
| `creator_delete` | Delete habitat | Habitat löschen |
| `creator_undo` | Undo | Rückgängig |
| `creator_redo` | Redo | Wiederholen |
| `tool_nursery_hint` | Drag a rectangle. It replaces the nursery, where Evolies are born. | Ein Rechteck aufziehen. Es ersetzt die Kinderstube, in der Evolies geboren werden. |
| `tool_refuge_hint` | Drag a rectangle. It replaces the refuge, the only place that survives the cull. | Ein Rechteck aufziehen. Es ersetzt die Zuflucht, den einzigen Ort, der die Auslese übersteht. |
| `tool_barrier_hint` | Drag a rectangle of solid ground. Evolies slide along it. | Ein Rechteck aus festem Grund aufziehen. Evolies gleiten daran entlang. |
| `tool_impediment_hint` | Drag a rectangle of slow ground. Evolies crawl through it. | Ein Rechteck aus zähem Grund aufziehen. Evolies kommen darin nur langsam voran. |
| `tool_tar_pit_hint` | Drag a rectangle of tar. It slows, and kills after 2 seconds inside. | Ein Rechteck aus Teer aufziehen. Er bremst und tötet nach 2 Sekunden. |
| `tool_move_hint` | Drag a piece to another place. | Ein Stück an eine andere Stelle ziehen. |
| `tool_erase_hint` | Click a barrier, an impediment or a tar pit to remove it. | Eine Barriere, eine Bremszone oder eine Teergrube anklicken, um sie zu entfernen. |
| `unsaved_title` | Save your changes first? | Änderungen zuerst speichern? |
| `unsaved_text` | "{0}" has changes that are not saved. | „{0}“ hat Änderungen, die nicht gespeichert sind. |
| `unsaved_drop_text` | "{0}" is one of your habitats now, whatever you choose here. | „{0}“ gehört jetzt zu deinen Habitaten, egal was du hier wählst. |
| `unsaved_save_open` | Save and open | Speichern und öffnen |
| `unsaved_open` | Open without saving | Öffnen ohne Speichern |
| `unsaved_save_leave` | Save and leave | Speichern und verlassen |
| `unsaved_leave` | Leave without saving | Verlassen ohne Speichern |
| `unsaved_stay` | Keep editing | Weiter bearbeiten |
| `habitat_delete_title` | Delete "{0}"? | „{0}“ löschen? |
| `habitat_delete_text` | The habitat is gone for good. Experiments you saved in it keep working. | Das Habitat ist endgültig weg. Darin gespeicherte Experimente laufen weiter. |
| `habitat_delete_shared` | It stays in the Workshop, for everybody who has it. You can take it down on Steam. | Im Workshop bleibt es, für alle, die es haben. Entfernen kannst du es dort auf Steam. |
| `habitat_unsubscribe_title` | Delete "{0}" and unsubscribe? | „{0}“ löschen und deabonnieren? |
| `habitat_unsubscribe_text` | The habitat is gone for good, and changes by its maker no longer reach you. Experiments you saved in it keep working. | Das Habitat ist endgültig weg, und Änderungen seines Urhebers erreichen dich nicht mehr. Darin gespeicherte Experimente laufen weiter. |
| `habitat_unsubscribe_yes` | Delete & unsubscribe | Löschen & deabonnieren |
| `habitat_unsubscribed_more` | You are no longer subscribed to it in the Workshop. | Du hast es im Workshop nicht mehr abonniert. |
| `habitat_still_here` | "{0}" is still here | „{0}“ ist noch da |
| `habitat_still_here_more` | Steam could not be reached. Start the game through Steam and try again. | Steam war nicht erreichbar. Starte das Spiel über Steam und versuche es noch einmal. |
| `habitat_delete_yes` | Delete habitat | Habitat löschen |
| `habitat_delete_no` | Keep it | Behalten |
| `habitat_deleted` | "{0}" is deleted | „{0}“ ist gelöscht |
| `habitat_deleted_more` | Experiments you saved in it keep working. | Darin gespeicherte Experimente laufen weiter. |
| `habitat_published_more` | Everybody on Steam can subscribe to it. | Jeder auf Steam kann es abonnieren. |
| `drop_open_title` | Let go to open this habitat | Loslassen, um dieses Habitat zu öffnen |
| `drop_add_title` | Let go to add this habitat | Loslassen, um dieses Habitat hinzuzufügen |
| `drop_text` | It joins your habitats. | Es kommt zu deinen Habitaten. |
| `habitats_own` | Your habitats | Deine Habitate |
| `habitats_built_in` | Built-in habitats | Mitgelieferte Habitate |
| `habitat_find_more` | You find it under "Your habitats". | Du findest es unter „Deine Habitate“. |
| `habitat_open_more` | It is open in the creator. | Es ist im Editor geöffnet. |
| `habitat_renamed_more` | You had a "{0}" already, so it got a new name. | Du hattest schon ein „{0}“, darum heißt es jetzt anders. |
| `habitat_known_more` | Nothing was added. | Es wurde nichts hinzugefügt. |
| `habitat_shared_title` | "{0}" is ready to share | „{0}“ ist bereit zum Teilen |
| `habitat_shared_more` | The folder with the file and its picture is open. | Der Ordner mit der Datei und ihrem Bild ist geöffnet. |
| `habitat_shared_as_saved` | It is shared as you last saved it, without your latest changes. | Es wird so geteilt, wie du es zuletzt gespeichert hast, ohne die letzten Änderungen. |
| `habitat_not_one` | This file is not a habitat | Diese Datei ist kein Habitat |
| `habitat_not_one_more` | Drop a habitat file that rEvolution has written. | Zieh eine Habitat-Datei herein, die rEvolution geschrieben hat. |
| `habitat_unusable` | This habitat cannot be used | Dieses Habitat ist nicht benutzbar |
| `habitat_unusable_more` | The file is damaged or was changed by hand. Ask for a new one. | Die Datei ist beschädigt oder von Hand geändert. Lass dir eine neue schicken. |
| `habitat_not_saved` | "{0}" could not be saved | „{0}“ konnte nicht gespeichert werden |
| `habitat_not_saved_more` | The disk is full. Your drawing is still here. | Der Datenträger ist voll. Deine Zeichnung ist noch da. |
| `habitat_parting` | Ending your subscription to "{0}" | Das Abo von „{0}“ wird beendet |
| `habitat_parting_more` | It is deleted as soon as Steam has answered. | Es wird gelöscht, sobald Steam geantwortet hat. |
| `drawing_kept` | "{0}" is saved. | „{0}“ ist gespeichert. |

Two more were added while building: `habitat_not_deleted_more` (the file could not be removed) and
`habitat_terms_more` (the Workshop's terms are still to be accepted).

## 9. Decided on 27 December 2026

- Deleting a Workshop habitat also ends the subscription and is called that.
- The dialog says that a shared habitat stays in the Workshop.
- The creator gets undo and redo.

With the first of these, two known gaps of `docs/concept/16-steam.md` close: a deleted habitat that comes
back, and the player's own that comes back as somebody else's. Both are built; neither has run
against Steam yet, and that file says so.

## 10. As built

Where the game differs from the sections above:

- **Delete on a card:** the button turns `ember` when pointed at; its icon stays as it is.
- **Without Steam** only habitats that came from the Workshop count as subscribed, and for those
  nothing is deleted (`habitat_still_here`).
- **During the flight** the new card is already in the list; the flying picture lands on it.
- **Without motion** (section 5) is not built: there is no such setting yet.

Not tried by hand: a real drag from the file manager on macOS and Windows (the timeline was driven
by a test hook), undo and redo with the keyboard, anything against Steam, and the screens in the
eight languages other than English and German.

## 11. Dates on the cards

Added on 27 December 2026, built the same day. The file of a habitat has `created` and `updated` already, and the
list is sorted by them; now they are shown.

- **Where:** at the foot of every card of the player's own, on the load screen and wherever a habitat is
  chosen for an experiment. Built-in habitats have none.
- **Look:** a 2 px `line`, below it two columns of equal width: the word in `mist`, 15/18 px, and under it
  the date in `shell`, 15/18 px, semibold. The card grows by 50 px.
- **Left:** "Created"; for a habitat from somebody else "Added", because the game knows only when it came.
- **Right:** "Updated", only when it was saved again, or renewed by its maker, after that.
- **Only the day**, in the order of the language: `date_time` without its time. That needs a pattern of its
  own, `date`: `d/m/Y` in en, fr, es, it and pt, `d.m.Y` in de, pl and uk, `d-m-Y` in nl, `Y-m-d` in sv.
- **No date** (a file from before there were dates): line and columns are left out. The cards of
  one row stay equally high.
- **The question before deleting** shows both in one line under the name, `mist`, 16/21 px.

| Key | English | German |
|---|---|---|
| `habitat_created` | Created | Erstellt |
| `habitat_added` | Added | Hinzugefügt |
| `habitat_updated` | Updated | Geändert |
