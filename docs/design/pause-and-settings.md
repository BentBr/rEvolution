# Paused, and the settings of a running experiment

Design of 27 December 2026. Playable: the page "Pause and settings" of
<https://claude.ai/artifact/49LBDZxiqKySSnHHMES2X8>. Sizes are for a window of 1280 x 720 at
100 % UI scale. Built on 27 December 2026, with the differences of section 7; the concept
(`docs/concept/06-experiment-and-playback.md`, `docs/concept/15-the-game.md`) describes it. Colours, buttons, text sizes and the bars follow `docs/design/habitat-creator.md`.

## 1. What changes

- **The pause menu** had nine buttons of the same size, one below the other. Now it has two sides:
  the game on the left, the experiment on the right.
- **Two pages become one.** "Settings of this experiment" (to read) and "Change settings" showed nearly
  the same list. The new page shows every value once: what can change has its buttons, what cannot
  is in a box of its own. It needs no scrolling.
- **"They can no longer be changed." goes away.** It is no longer true.

## 2. The pause menu

A dialog, 800 px wide, `hull`, radius 22 px, padding 26 to 28 px, over the shaded run (`#051216`, 70 %).

**Left, 268 px, the game:** "Paused" (Fredoka 28 px); Resume, amber, 58 px high; Save experiment and
Restart, `lift`, 48 px; at the bottom, set apart, Main menu as an outline. Icon and word start at the
left edge, so that the icons stand in one line.

**Right, the experiment:** a box in `abyss` with "From the next generation on" in `mist`. Below it, 10 px
apart, one row for each thing that can change: at least 62 px high, `lift`, with a picture or icon, the
name (Fredoka 18 px), **how it is now** (16 px), and `next` at the right edge.

| Row | Picture | Second line | Leads to |
|---|---|---|---|
| Change habitat | the present habitat, 80 x 45 px | "Now: The Wall" | the habitats |
| Next habitat | the next habitat | its name | moves there, as today |
| Settings | `change_settings` | "Changes so far: 3", or "Nothing changed so far" | the page of section 3 |
| Change founders | `founders_random` or `founders_saved` | "Now: random", or the name of the save | the founders |

- "Next habitat" is there only when there is one to go to, as today. The box gets as high as its rows.
- **Early in the game** entries that are not open yet are left out, as today. Without any row the
  box on the right is gone and the dialog is 324 px wide.
- Escape means Resume.

## 3. Settings of this experiment

Opened by "Settings" in the pause menu and by "All settings" below the habitat. Four parts:

- **Top bar**, 64 px, as in the creator: back, title, a switch "Settings" and "History (3)" (the chosen
  one `shell` with `ink`), and "Copy all settings as a code".
- **Left, 312 px:** the picture of the habitat (150 px high); "Change habitat" and "Change founders" as the
  same rows as in the pause menu; below them a box with a 2 px `hull` outline, "Fixed for this
  experiment": seed with a 36 px button to copy it, founders, motor genes at the start, ancestry.
- **Right, two panels** in `hull`, 446 px each, 16 px apart. First: Population, Life and record,
  Mutation, Movement. Second: Genome, Traits. A group title is Fredoka 19 px in `shell` (no longer
  amber), a line is 46 px high: the name at 17 px, may take two lines, then minus, value, plus
  (40 px, 62 px, 40 px) on `abyss`.
- **Bottom bar**, 64 px: on the left what will happen, on the right Discard (outline) and "Apply changes"
  (amber).

How it behaves:

- **A changed value** gets a 3 px `evoly` outline, and "was 10" in `evoly` stands after its name.
- **Nothing changed:** "Apply changes" is switched off, Discard is not there, the bar says from
  which generation on a change would count. **Something changed:** the bar says how many and
  from when. Changed back by hand is not changed.
- "Apply changes" applies and goes back to where the page was opened from.
- **Leaving with changes not applied** (back, Escape, Change habitat, Change founders) asks "Apply your
  changes first?": *Keep editing*, *Leave without applying*, *Apply and leave*. Until now they were
  lost without a word.
- **Copying** answers in the bottom bar with `copied` for 3 seconds.
- Values can still be typed, the tooltips stay, and so do the two check boxes: "Genes can be lost" and "Slow
  down in the refuge" take the place of the name, and the value is there while the box is ticked.
- **Before changing is open** (step 7) the values stand there without minus and plus, and the bottom bar
  is not there. Groups that are not open yet are left out.

**History:** the changes in the order they happened, one line of 60 px each: generation (Fredoka 18 px),
icon, what was done. Icons: `change_habitat`, `change_settings`, `founders_saved`, `founders_random`, `preserve`,
`nature`. The list scrolls, the bars stay. Empty, it says so.

## 4. Graphics

None are new. Every icon named here is in `assets/icons` already.

## 5. Texts

New keys, English and a German draft; the other eight languages are still to be written. No longer used:
`experiment_settings_note`. Check where else `change_settings` is used before it goes.

| Key | English | German |
|---|---|---|
| `pause_now` | Now: {0} | Jetzt: {0} |
| `pause_not_changed` | Nothing changed so far | Bisher nichts geändert |
| `pause_changes` | Changes so far: {0} | Bisherige Änderungen: {0} |
| `settings_short` | Settings | Einstellungen |
| `founders_change` | Change founders | Gründer wechseln |
| `settings_from` | What you change here counts from generation {0} on. | Was du hier änderst, zählt ab Generation {0}. |
| `settings_staged` | Changed: {0}. Counts from generation {1} on. | Geändert: {0}. Gilt ab Generation {1}. |
| `settings_discard` | Discard | Verwerfen |
| `history_short` | History ({0}) | Verlauf ({0}) |
| `history_none` | Nothing has been changed yet. The experiment runs as it was started. | Noch wurde nichts geändert. Das Experiment läuft, wie es gestartet wurde. |
| `staged_title` | Apply your changes first? | Änderungen zuerst übernehmen? |
| `staged_text` | You changed settings of this experiment, but have not applied them. | Du hast Einstellungen dieses Experiments geändert, aber nicht übernommen. |
| `staged_apply` | Apply and leave | Übernehmen und verlassen |
| `staged_leave` | Leave without applying | Verlassen ohne Übernehmen |
| `lose_title` | Save this experiment first? | Dieses Experiment zuerst speichern? |
| `lose_since` | Generations since your last save that would be lost: {0}. | Generationen seit dem letzten Speichern, die verloren gingen: {0}. |
| `lose_all` | It has never been saved. Generations that would be lost: {0}. | Es wurde noch nie gespeichert. Generationen, die verloren gingen: {0}. |
| `lose_never` | Never ask again | Nicht mehr fragen |
| `lose_stay` | Cancel | Abbrechen |
| `lose_restart` | Restart without saving | Neu starten ohne Speichern |
| `lose_save_restart` | Save and restart | Speichern und neu starten |
| `lose_leave` | Leave without saving | Verlassen ohne Speichern |
| `lose_save_leave` | Save and leave | Speichern und verlassen |
| `settings_ask_unsaved` | Ask before unsaved generations are lost | Fragen, bevor ungespeicherte Generationen verloren gehen |

## 6. Before generations are lost

Decided on 27 December 2026. Restart and Main menu ask first when the experiment has moved on since it was
last saved or loaded.

- **When:** at least one generation has ended, or something of section 3 was changed, since then.
  Otherwise nothing is lost and nothing is asked. As long as saving is not open to the player
  (early in the game), nothing is asked either.
- **The dialog** lies over the pause menu, 740 px wide, `hull`: `save` on an `evoly` tile, "Save this
  experiment first?", and how many generations would be lost: since the last save (`lose_since`),
  or all of them when it was never saved (`lose_all`).
- **Three buttons:** *Cancel* (outline, also Escape: back to the pause menu), *Restart without saving*
  or *Leave without saving* (`ember`), *Save and restart* or *Save and leave* (amber, also Enter).
- **Saving** goes under the name the experiment has. Without one the save dialog asks for it, then
  the game goes on with what was asked for. If saving fails, nothing is lost: the pause menu stays
  open and says why.
- **"Never ask again"**, a check box of 26 px, 44 px high to click, not ticked at first. Ticked, it is a
  `shell` box with an `ink` check. It counts only with one of the two buttons that go on, not with
  Cancel. It holds for both, Restart and Main menu, and for every experiment.
- **The way back:** a switch in the settings of the game, "Ask before unsaved generations are lost",
  on at first. "Never ask again" switches it off. It is stored in the settings, and a settings file
  from before counts as on.
- With the switch off, one click loses what was not saved, as today.

## 7. As built

Built as described, with these differences:

- **Values are 104 px wide**, not 62: "random, 1 to 3" has to fit. A long name takes two lines.
- **The picture of the habitat** on the settings page shows the middle of the habitat, 150 px high.
- **"Settings" in the pause menu** is there once changing is open (step 7). Before that the page is
  reached with "All settings" below the habitat, to read.
- **The fixed box always shows its four lines**, also early in the game.
- **"Counts from generation n"** names the generation after the one under way.
- **The two questions** ("Apply your changes first?", "Save this experiment first?") lie over the
  shaded experiment. The page or the pause menu they came from is not drawn beneath them.
- **The check box of "Never ask again"** looks like every check box of the game (`evoly` when ticked),
  not `shell` with `ink`.
- **The switch in the settings of the game** has a line of explanation, `settings_ask_unsaved_hint`,
  and is there once saving is open. "Now: random" is a text of its own, `pause_founders_random`.
- **A settings file from before** has no `ask_unsaved` and counts as on.
- **To look at them:** `--start pause`, `overview`, `lose` and `staged` open the menu, the page and
  the two questions from the command line.
- No longer used and removed: `experiment_settings_note`, `change_settings`, `history_title`.
