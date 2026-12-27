# 06 — Experiment and playback

How an experiment is set up, and the three ways to move through its generations.
Implemented in `crates/domain_experiment/src/lib.rs` and `crates/game_app/src/lab.rs`.

## Experiment settings

An experiment is fully defined by these values. Same values → same history.

| Setting | Default | Range | Status |
|---|---|---|---|
| **Seed** | a random one for every new experiment (headless: `0000000001`) | 10 characters, digits and the letters A-Z | [built] |
| **Habitat** | The Wall | the twelve built-in habitats ([levels](15-the-game.md)), any saved custom habitat | [built] |
| **Lifespan** | 20 s | 5–120 s in the setup screen | [built] |
| **Locus count at start** (degrees of freedom) | 4 | 1–100 | [built] |
| **Locus count at most** | same as at start (no growth) | start–100 | [built] |
| **Chance of a new gene per birth** | 5 % | 0–100 %; only matters when genomes may grow | [built] |
| **Genes can be lost** / chance per birth | off / 1 % | a checkbox; while ticked 0–100 % ([gene deletion](05-selection-and-reproduction.md)) | [built] |
| **Top speed** | 100 % | 25–400 % of the standard stride of 6 units per tick; where vitality counts, the least vital reach half of it and the most vital one and a half times | [built] |
| **Slow down in the refuge** / by | off / 50 % | a checkbox; while ticked 0–100 % of the pace is given up inside the refuge | [built] |
| **Genes gained at once** | 1 | 1, 2, 3, or a random number from 1 to 3 | [built] |
| **Founders** | 100 | 10–1000 in the setup screen | [built] |
| **Carrying capacity K** | 100 | 10–2000; never below the founders | [built] |
| **Fecundity cap** (max brood) | 4 | 1–8: how fast a population grows back | [built] |
| **Mutation rate** | 10 % | 0–100 % | [built] |
| **Mutation step** | 5 % | 0–50 % | [built] |
| **Ancestry** | note per Evoly | off / note per Evoly / family tree ([heredity](05-selection-and-reproduction.md)) | [built] |
| **On extinction** | recolonise | recolonise / end | recolonise [built], end [planned M5] |
| **Vitality counts** | 100 % | 0–100 %: speed, strength in fights, time in tar - and the energy that burns | [built] |
| **Erraticism counts** | 100 % | 0–100 %: the limit on turning from one motor gene to the next, and the reach of the children's mutations | [built] |
| **Community counts** | 100 % | 0–100 %: sparing others and being defended | [built] |
| **Aggression counts** | 100 % | 0–100 %: attacks on Evolies that are touched; at 0 nobody is ever attacked | [built] |
| Crowding | off | off / on | [planned M3] |

By default the population starts at its ceiling: 100 founders, never more than 100.

The four **trait weights** (group "Traits" in the form) say how much each trait of the
temperament does ([03](03-evoly.md), [04](04-generation.md)). At 0 a trait is inherited and
mutated but changes nothing. There is no separate switch for killing: it is on by default
and off where aggression counts 0 %.

Every setting is chosen in the **setup screen** when a new experiment is started [built].
Each line explains itself in a **tooltip** while the pointer rests on it [built]. A click on
the habitat's name opens **all habitats as small pictures** - the built-in ones, then the
saved ones, the chosen one marked; a click on a picture chooses it [built].
Under the picture of the chosen habitat stand, in this order: its name, **what it asks of
the Evolies**, then how values are typed and the box for a settings code, a thin line
between the three [built]. A habitat
of the player's own shows **the description its maker gave it** (optional, one or two
sentences, at most 120 characters, typed in the dialog that asks for its name: a click on
the box starts it, Enter or Esc ends it) - or "Your own habitat" when there is none [built].
A **number can be typed** [built]: a click on the value starts it, Enter takes it over, Esc
drops it; whatever is done next takes it over first. A number outside its range is refused
with a message that names the range - it is not silently corrected; the value is shown in
the warning colour, ring and digits, until it is typed on, and on the settings page of a
running experiment the bar at the foot says the message in that colour. Every **percentage**
takes a whole number or up to two decimals, with a point or a comma (`5`, `0.25`, `0,25`);
it is written with the decimal sign of the language - a typed point becomes a comma in
German -, and a sign typed first gets a nought before it (`.5` becomes `0.5`);
its buttons step it by one percent (the top speed by ten, a trait weight by five). A setting with a **checkbox**
shows its value only while the box is ticked, and only then does the value count; unticking
keeps it for later. The **seed** is written
as ten characters (digits and A-Z, the number in base 36); it can be typed in any case or
pasted (Cmd/Ctrl+V). Opening the setup from the main menu draws a new random seed from the
clock - the only thing the clock decides; a seed given with `--seed` is kept. The seed has
no "less" and "more": one button with a die beside it draws another random seed.

A **settings code** [built] is every line of the form as one base64 string. Codes are of
version 4 (17 typed lines, the four trait weights last, with the game version that wrote
the code and a checksum over all of it); a code of an earlier version is refused like
anything that is no code. A box below the
habitat takes it: click, paste (Cmd/Ctrl+V), Enter - and all settings are taken over at
once. Each value passes the same check as a typed one; what is no code, or holds a value no
experiment can have, is refused with a message and changes nothing. A habitat of the
player's own travels by its name only: the code works where a habitat of that name is
saved, and says which one is missing where it is not.
The command-line flags (`game_app --help`) preset that screen, and define the experiment for
headless runs; `--traits V,E,C,A` sets the four trait weights in percent (vitality,
erraticism, community, aggression; `--traits 0,0,0,0` switches them all off). Fecundity and
mutation have no flags.

## Menus [built]

- **Main menu**: new experiment, load experiment, habitat creator, achievements (with how
  many are unlocked of how many there are, e.g. "3/38"), settings, quit; in a corner the
  version of the game. Behind it lies the open plain with a few
  Evolies drifting east: decoration, not an experiment.
- **Settings** [built]: the language - a button with flag and name that opens the list of
  all ten; **graphics** - the display (window, borderless, full
  screen), the window size and the interface scale (70 to 120 %); the window size is one of
  four, or - when the window was resized by hand - its own size as a fifth, which is stored
  like the others (640 x 360 at least); borderless and full screen show the size of the
  screen instead; **sound** -
  three levels (overall, music, effects), each with a button that silences it without
  losing the level. Everything is stored the moment it changes. The interface always fits
  the window; the scale is a share of that size. A menu fills the window at 100 %, so
  above 100 % only the panels around a running experiment grow - the habitat takes what
  they leave. **Music** [built]: one looping track per place - the main menu and its
  pages; setup and habitat creator; watching an experiment (one of two tracks, by whether
  the seed is even or odd); fast-forward; standing still (paused, or a page open over the
  experiment). A change of track fades over five seconds, and a track that is already
  playing is never restarted. Its loudness is the overall level times the music level.
  **Sounds** [built]: a button clicks, going back, a step of a value, a switch and a
  start or confirmation each have a short sound of their own, as loud as the overall
  level times the effects level; typing and dragging a slider are silent. Sounds for
  what happens in an experiment (the cull, total adaptation) are [planned, see the
  roadmap]. The tracks and their licences are in `CREDITS.md` and on the credits page.
- **Credits**: who made the game, everything it is built with, and its licence. The same
  list with links is in `CREDITS.md`. A button with the address of the game's repository
  opens it in the browser: the licence and every credit are there to read.
- A page of the menu that is taller than the window scrolls with the mouse wheel; its
  title stays in place.
- **Achievements**: every achievement in a fixed order as a card with its badge. Unlocked
  ones show what they were given for and when; the others show their name and a padlock.
  A bar shows how many are unlocked.
- **Language**: English, German, French, Spanish, Italian, Portuguese, Dutch, Swedish, Polish and Ukrainian,
  chosen in the settings and remembered. Until the player chooses one, the game speaks the
  language of the operating system (the first of its preferred languages the game has,
  English otherwise), looked up at every start, and the settings say "(system)" behind its
  name. The list of languages begins with "System": the way back from a chosen language
  [built]. No word of the window is left untranslated: the game holds no text outside its
  translation files, and a failure of saving or loading is told in the player's language
  (file missing, no permission, disk full, other format, damaged), never in the words of
  the operating system [built]. The translations other than English and German are
  machine-made and not yet read by native speakers. Polish and Ukrainian are set in another
  font (Nunito), because the design's fonts lack their letters. Every text of
  the window comes from the translation files (`crates/domain_i18n/i18n/`, one folder per
  area, one TOML file per language); the
  command-line output is English only.
- **Esc** in a running experiment opens the pause menu [built]. It has two sides. The game:
  resume, save, restart (the experiment anew with the settings it has now and the same
  seed), main menu. The experiment, "From the next generation on": change habitat, next
  habitat (once this one is mastered), settings, change founders - each a line that says
  how it is now ("Now: The Wall", "Changes so far: 3", "Now: random"), each once it is open
  ([15](15-the-game.md)). Before anything of the experiment is open, only the game's side
  is there.
- **Before generations are lost** [built]: restart and main menu ask "Save this experiment
  first?" when the experiment has moved on since it was last saved, loaded or started - a
  generation has ended, or something was done to it - and saving is open to the player.
  The question says how many generations would be lost (since the last save, or all of
  them) and has three answers: cancel (also Escape), go on without saving, save and go on
  (also Enter). Saving goes under the name the experiment was saved or loaded under;
  without one the save dialog asks for it first. Only a save that worked goes on: one that
  failed leaves the pause menu open and says why. "Never ask again", ticked, counts with
  an answer that goes on and switches the question off for every experiment; the switch
  "Ask before unsaved generations are lost" in the settings of the game (on at first,
  stored in the settings file) brings it back.
- **Settings of this experiment** [built]: one page for reading and changing, opened by
  "Settings" in the pause menu or "All settings" below the habitat; leaving the
  experiment's screen counts as a pause. On the west side the habitat, the ways to another
  habitat and to other founders, and a box "Fixed for this experiment": seed (with a button
  that copies it), founders, motor genes at the start, ancestry. On the east side every
  setting that can change, under its heading, with its buttons; the two switches stand in
  place of the name. A changed value is ringed and says what it was; nothing counts until
  "Apply changes", which goes back to where the page was opened from. The bar at the foot
  says from which generation a change counts and how many values are changed, and has
  "Discard". Leaving with changes that are not applied - back, Escape, change habitat,
  change founders - asks "Apply your changes first?": keep editing, leave without
  applying, apply and leave. The other side of the page, "History", lists what was done to
  the experiment in the order it happened. "Copy all settings as a code" is in the top
  bar; "Copied" is said in the bar at the foot for three seconds. A player for whom
  changing is not open yet (step 7) reads the values, without buttons and without the bar.

## The life of an experiment [built]

```
new(settings)            founders are drawn from the seed
 └─ repeat:
     begin()             the waiting population is born into the nursery
     step() × lifespan   every Evoly lives one tick at a time
     conclude()          cull → record in the chronicle → breed the next population
```

`advance()` does begin + all steps + conclude in one call. The window uses the three-part
form so it can draw between ticks; the fast-forward uses `advance()`. A test asserts both
leave the experiment in exactly the same state.

## Three ways to play

### 1. Watch [built]

Real time and faster: **1×, 3×, 5×, 10×, 20×, 50×, 100×**. The simulation always ticks 30 times per
simulated second; the speed is how many ticks are computed per rendered step. Evolies are
drawn every frame. Pause with Space; speeds 1x, 3x, 5x, 10x, 20x on keys 1–5, 50x and 100x on 8 and 9.
Every key of the run has a button
below the habitat that does the same: pause, the seven speeds, "until all survive" (6) and
"skip generations" (7).

**The survival chart** [built] below the habitat shows the whole history, however long:
every generation stands in exactly one column, so a plateau stays a plateau and the climb
before it stays visible. A column of several generations is as high as their average and
solid only up to its worst generation; one extinction among them colours it red.

**What an Evoly shows** [built]: it faces the way its active motor gene pushes, and keeps its
last heading while it rests. It hatches from an egg, is amber while roaming and green in the
refuge. Its build - slim, medium or stout - shows its vitality. An Evoly killed by another stays where it
died, pale red and half see-through.

**Click an Evoly** to inspect it [built]: its number, position, whether it is roaming or in
the refuge (and since when), what it is doing right now (which gene is expressed, its heading
and pace, whether an impediment slows it), its energy in percent and its kills, its four
traits and its whole motor programme. A dead Evoly says what killed it - the tar, or
"Killed by another Evoly" - and since when.
With ancestry recorded it also shows where the Evoly comes from: the founder of its line, how
many generations the line is long, how many of those births mutated, and what its own birth
changed (which genes, the temperament, or nothing: an exact copy). With the family tree kept,
arrow up and down step back through its ancestors one by one, each with its whole genome and
what its birth changed, down to the founder.

The **overall state** is shown next to the counters [built]: for the living population, and
for the survivors of the last cull, the average and the lowest and highest value of every
trait and of every motor gene - the range of genomes that made it. Where genomes differ in
length, a gene's line says how many have it, and its numbers describe those only.

Every gene row and every trait in the sidebar **explains itself in a tooltip** [built]: what
the gene or trait does, and what its bar shows - one Evoly's own value, or the average of
the living population with the green line of the last survivors below it.

The counters [built]: generation of the current lineage, seconds lived of the lifespan, population, how many are in
the refuge now, the last result, the **highest survivor count so far**, extinctions,
generations overall, deaths, and when total adaptation was reached.

Planned for watching: step one tick, restart the generation, colour Evolies by lineage or by
a trait.

### 2. Fast-forward in the window [built]

Key **6** simulates whole generations without drawing them. The window then shows only
counters and the survival chart: the generation being calculated, the survivor count of the
latest one, the best so far, the totals, and a Stop button. It **stops by itself at the next total adaptation** (every Evoly of a full population survives),
pauses, and says in which generation that was. A population that is adapted already runs on:
it stops at the first total adaptation that follows a generation which was not one. 6, Space
or a speed key stop it earlier; the experiment is always left at a generation boundary.

Key **7** fast-forwards **a number of generations** instead. A small window over the habitat
asks how many; the simulation holds still while it is open. The number is typed (Backspace
corrects, at most 1 000 000); Enter or its Start button starts, Esc or Cancel closes it. The
display counts the remaining generations down; when they are done it pauses and names the
generation reached, whoever survived.

Fast-forward runs **on its own thread** [built]: the window hands the experiment over, keeps
drawing, and only shows the counters the worker reports. Stopping (6, Space, a speed key, or
leaving the screen with Esc) waits for the generation being simulated to end and takes the
experiment back - always at a generation boundary. Achievements earned on the way are
announced when it returns. The worker sums the history up for the screen only when the
window has shown the previous summary, and less often the longer the history is, so a
million generations run at the speed of a headless run.

### 3. Headless on the command line [built]

`game_app --headless 10000` runs without any window, prints about twenty progress lines
(generation number, survivors of how many, `killed N, tar N`, and the survivors' average
vitality, aggression, community and erraticism), then the summary: total deaths with those
killed by others and those in tar named, extinctions, when total
adaptation was reached, achievements earned. `--until-adapted` stops as soon as every Evoly of a full
population survives; the number is then the most generations to try. `--save file.revo`
writes the experiment as a save file. Useful for long runs, for comparing settings in a script, and it is how the
integration tests exercise the whole stack.

## Performance budget

| Scale | Evoly-ticks | Target |
|---|---|---|
| One generation, K = 1000, 20 s | 600 000 | far below one frame at 1× |
| 1 000 generations | 6 × 10⁸ | a few seconds |
| 10 000 generations | 6 × 10⁹ | under a minute |

**Several cores** [built]: generations cannot be parallelised (each needs the previous), but
the Evolies of one generation can **while nobody attacks anybody** (aggression counts 0 %) -
they then do not affect each other within a lifespan, so each
lives out its lifespan on whichever core picks it up, and the result is identical to the
single-thread run on every machine. With attacks - the default - who touches whom depends on
everybody, and a generation is stepped tick by tick on one core. A generation with fewer than 40 000 Evoly-ticks left
(about 65 Evolies at 20 s) stays on one core: handing the work over would cost more than
doing it. Measured on the development machine (10 cores), 300 generations on The Wall:
100 Evolies 0.08 s (one core, measured with the earlier threshold of 250 000; with 40 000
200 Evolies at 20 s run 2.7 times as fast on all cores, 100 Evolies 1.6 times), 1 000 Evolies 1.10 s -> 0.21 s, 5 000 Evolies 6.05 s -> 0.79 s.
This applies to fast-forward and to headless runs; watching at 1x-100x steps tick by tick.
The numbers above were measured before attacks existed; they hold for experiments in which
aggression counts 0 %. Runs with attacks have not been timed for this table.

Attacks sort the Evolies outside the refuge from west to east each tick and compare
neighbours within reach; there is no spatial grid yet. Crowding [planned M3] adds one, and
the tick then becomes two steps so several cores can still be used - see the [crowding plan](14-crowding-plan.md). *Replicate experiments* with different
seeds can always run side by side — see [measurement](07-measurement.md).

## Saving [built]

- **Save** from the pause menu, under a name typed in. Saving again under the same name
  replaces that save. The whole experiment is written, including the generation on screen at
  its current tick and the position of the random stream: a loaded experiment continues
  exactly as the unsaved one would have.
- **Load** from the main menu: the list shows name, generations, the game version that
  wrote the save and the size of the file on disk. Saving reports the size as well.
- **Format**: saved experiments, achievements and the career are binary files (`.revo`): a
  short header (kind of file, format number), then the data, compressed. Each kind has its
  own format number.
  Compact and fast, but tied to the exact layout of what is stored: any change to it makes
  older files unreadable. Saved experiments are of format 10 (`SAVE_FORMAT`): the
  founders an experiment has chosen are part of it, and the answer "always random founders"
  after an extinction is stored with the experiment it was given for.
- **Sealed and checked** [built]: every file the game writes carries a checksum over its
  content (binary files as their last 8 bytes, a habitat file as `seal` beside the game
  version that wrote it, a settings code as its second part). A file or code that was cut
  short or changed is refused. The checksum guards against accidents and casual edits; it
  is not a signature - an offline game holds no secret a signature would need. What makes a
  save, a habitat or a code from somebody else harmless is that everything read is checked
  before it is used: every setting within the bounds of the setup, every habitat valid, no
  population or genome larger than the game makes them, no file larger than the game
  writes. Files written before the seal existed are still read, and checked the
  same way; a settings code from before it is refused.
- **Written safely** [built]: a file is first written beside the one it replaces, read
  back and checked; only then does it take its place. A save that fails leaves the old
  save untouched.
- **Versioning**: the format number of a kind is raised with every such change to it. A file
  in another format is not migrated but **removed** when the game starts. Losing them on an
  update is accepted for now. Because the kinds count separately, a change to what a save
  holds does not remove the unlocked achievements.
- **Career** (`career.revo`): which experiments reached total adaptation, each remembered as
  a fingerprint of its seed and settings - what *Adaptive Radiation* and *Cambrian Explosion*
  count. Resetting the achievements empties it.
- Custom habitats and the settings are the exception: they are JSON (`habitats/name.json`,
  `settings.json`) for simplicity, with their own format numbers, and are never removed.
- **When a habitat was made** [built]: its file says when it was first saved and when it
  was last changed. The lists of habitats show the player's own first, newest first, then
  the built-in ones - in the creator's list and in the picker of a new experiment alike.
  The card of a habitat of the player's own shows both at its foot, the day only, as the
  language writes it: "Created" - "Added" for one somebody else made - and "Updated" when
  it was saved again or renewed after that. A file without dates shows none. The question
  before a habitat is removed shows them under its name.
- **What happened to a habitat** [built]: saving, sharing, taking in, deleting and their
  failures are said in an overlay below the top bar, with a short film and a rim in the
  colour of the outcome (survival, birth, a note, loss) - never by the colour alone. Good
  news goes by itself after 5 s; anything else stays until it is closed. What is under
  way - a habitat on its way to the Workshop, a subscription Steam is asked to end - is
  said too, until the answer comes. A click on the overlay never reaches what is below
  it. The achievement pop-up stands aside at the east edge on these screens.
- **A habitat for somebody else** [built]: "Share habitat" in the creator puts the saved
  habitat on its canvas - as it was saved, not as it is being changed - into `shared/` in
  the data folder, with a picture of it (PNG, 640 x 360), and shows that folder. The file
  says of nobody that they mastered it.
- **Habitats at a store** [built, in the build for Steam; not yet run against Steam]: when
  the game was started from Steam, habitats travel through the Workshop and not as files.
  The creator's button reads "Share in the Workshop": the saved habitat is laid out alone
  in a folder under `market/` with its picture beside it, and Steam fetches both. Shared
  again, the same Workshop item is renewed - the habitat's file keeps the item's number.
  A habitat the player subscribes to in the Workshop appears among their habitats by
  itself, at the start and whenever a list of habitats opens; it comes in exactly as a dropped file
  does, with every check. When its maker shares a changed version, it is renewed where
  it is ([Steam](16-steam.md)). Dropped files are not looked at then. The player's own shared
  habitat does not come back as somebody else's. Started without Steam, the same build
  behaves like the one without a store.
- **A habitat from somebody else** [built]: its file is dropped on the window, in the
  creator or its list of habitats. It comes in not mastered, under a name no habitat of
  the player has ("Bog 2"), marked as from somebody else - which it stays until the player
  changes it - and does not count as a habitat the player built. The very same habitat is
  not taken in twice. A file from elsewhere is trusted in nothing: only a plain file of at
  most 1 MiB with a seal that fits, a valid habitat of the standard size whose every zone
  and piece is a real rectangle inside it, texts of the lengths the game gives and without
  invisible signs. What comes in is written anew by the game; anything else is refused
  and the player is told. A habitat file made by hand can still be put into `habitats/`.
  While a file hangs over the window, the window is shaded, framed in dashes and says what
  letting go does; let go, a film shows what came of it (1.2 s) and a new habitat flies to
  its place (0.45 s): to its card, which is ringed for a moment, or onto the creator's
  canvas, where it is opened. A creator with unsaved changes asks first - the habitat is
  the player's whatever the answer; after "save and open" the overlay also names the
  drawing that was saved. Several files come one after the other, and the creator opens
  the last. The flight is laid out in the window as it is, at every interface scale. The pointer's
  place is not known during a drag, so nothing follows it. Not checked by hand yet: a real
  drag on macOS and Windows.
- Files live in `~/.rEvolution` on macOS, in `C:\Users\<name>\Saved Games\rEvolution` on
  Windows and in `~/.local/share/rEvolution` on Linux - or in the folder given with
  `--data-dir`. Inside: `saves/`, `habitats/`, `shared/`, `market/` (only at a store), `settings.json`, `achievements.revo`,
  `career.revo`. The load
  screen names the folder.
- `--headless N --save file.revo` writes the same kind of file; it can be loaded in the game.

Planned [M4]: migrating old formats instead of removing them, settings presets, personal bests.
