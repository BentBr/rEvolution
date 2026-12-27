# 15 — From simulator to game

Today rEvolution is a laboratory: everything is available from the first second, and nothing
asks the player to come back. This file is the plan for making a game of it: a beginning that
opens up bit by bit, a population the player keeps and takes further, habitats that build on
each other, and achievements that are proven to be reachable.

Everything here is **[planned M7]** unless marked otherwise. What has to be decided first is
collected at the end and in [12 — Open questions](12-open-questions.md).

## The idea in one paragraph

The player is a researcher. **The Evolies are the experiment**: one population, a *lineage*,
that the player raises on an easy habitat, saves, and then carries into harder ones. A hard
habitat is not solved by clever settings alone but by bringing Evolies that already learnt
something elsewhere. The game starts with one button and one habitat; every step forward
adds one thing to see or to set, and says why.

## 1. The lineage: a population the player keeps

| Rule | Status |
|---|---|
| **Founding from a save.** A new experiment can take its founders from a saved experiment instead of random genomes: the population of that save as it stands. Setup gets a line "Founders: random / from a saved experiment". | [built]: `Experiment::founded_by`; in the setup the line "Founders are" under Population opens the list of saved experiments; headless: `--from <FILE>` |
| **Changing the habitat of a running experiment.** Between two generations the player can move the population to another unlocked habitat. The move happens at the next birth: the running generation finishes where it is. The chronicle goes on; a habitat counts as mastered only by a total adaptation reached after the move (`Experiment::adapted_here`). In the window: "Change habitat" in the pause menu, open from step 7. The move is noted in the history of the experiment. | [built] |
| **Extinction** recolonises with the founders of the experiment: random ones as today - or, once the player has chosen the Evolies of a saved experiment as founders (at the start, in the pause menu or by the question after an extinction), the children of those very Evolies, after every extinction: always of the founders as they were chosen, never of the generation that failed, and mutated by the rules of every birth (a founder with two children has one mutated child and its exact heir). So a player can start from what a lineage has reached and come closer to a hard habitat by chance and mutation, extinction after extinction, until one Evoly gets home. Only an experiment without chosen founders starts from random ones. | [built]: `Experiment::founders` |
| **Other founders for a running experiment.** The Evolies of a saved experiment take the place of the population, from the next birth on, and stay the founders from then on: "Founders from a saved experiment" in the pause menu and on the page "All settings", open from step 7. | [built]: `Experiment::resettle` |
| **Changing the settings of a running experiment.** Reproduction, lifespan, mutation, top speed, the limit and gain of genes and what the traits count for can be changed, from the next birth on. What an experiment is stays: seed, habitat (it has its own page), founders, motor genes at the start, ancestry. On the page "Settings of this experiment" ("Settings" in the pause menu, "All settings" below the habitat; [06](06-experiment-and-playback.md)), open for changing from step 7. | [built]: `Experiment::retune` |
| **The history of an experiment.** Every such deed is kept with the number of the generation born under it - a move, changed settings (before and after), other founders (the name of the save), preserving and back to nature - stored in the save and listed on the page "All settings" under "Changes to this experiment". | [built]: `Experiment::history` |
| **Same seed, same history** still holds: a history is seed + settings + founders + the list of moves (generation, habitat). A founding population is part of the save. | [built]: the moves and the preserve switch are deterministic and stored in the save, like the chosen founders (format 10); they are not part of the settings code, which describes a start |
| Genomes of different lengths, and settings that differ from those the lineage grew up with, are allowed: that is the experiment. | [built] |

What this changes in the code: `Experiment` gets founders that can be given, and a habitat
that can change; `ExperimentConfig` no longer says everything about a history, so the save
carries the moves. The save format rises. Total adaptation, stasis and the per-habitat
achievements are counted per stay in a habitat, not over the whole chronicle.

**Preserving a population [built].** A total adaptation does not repeat by itself: the
next generation mutates and is placed anew. A switch at the foot of the sidebar ("Preserve" /
"Back to nature", with a tooltip; open from step 7) freezes it. Preserved is the last
generation everyone survived, however many generations have mutated away from it since - as
long as habitat, settings and lineage are the ones it lived with (a move, changed settings
or other founders forget it). Where there is none, it is the generation culled last - the
one whose result the player has just seen - or, before the first cull, the running one. From the next birth on that very generation is born again and again: the
same genomes, the same places, the same chances, so a 100 % stays a 100 %. A preserved
generation is shown, not recorded: the chronicle and the count of generations stand still,
nothing is bred, and no achievement can be earned by waiting. Back to nature, the next cull
counts again and its survivors breed with mutation as before. The switch is part of the
history (generation and state), so a seed still replays. The experiment stores what the
last generations were born from.

## 2. Habitats that build on each other

Every built-in habitat gets a **complexity** - one of seven fixed levels (Easy, Moderate,
Medium, Hard, Very hard, Ultra, Deadly), each with a translated name and an icon on the habitat's
card - and, like custom habitats since this change, a short description.

**A habitat of the player's own can be mastered too [built].** It has no level, but once a
full population got home completely in it, its card carries the same medal and "Mastered" as
a built-in one. The mark is kept in the habitat's file for as long as the habitat stays as it
is: a changed habitat has to be mastered again. It opens nothing and earns no achievement -
it tells the player which of their training grounds their Evolies have learnt.

The seventh level, **Deadly**, is **[built]**: its icon is a skull, it opens when an Ultra
habitat is mastered, and mastering one earns *Extremophile*. Its habitats, The Catacombs and The Minotaur, are
filed by a test like the others (`crates/domain_experiment/tests/training.rs`): random
founders bring nobody home, a trained lineage masters them.

**Trained for, not adapted to [built].** The Warren and the Catacombs are *corridor mazes*
(`domain_habitat::corridor`): a narrow way east, crossed by walls that leave a gap at one
end - south, north, south, north - each from the second on with a dead end before it. They
ask for more turns than the four motor genes of a founder hold, and survival has no
half-way: random founders got nobody through the Catacombs in 1500 generations, with four
genes or with eight, and through the Warren three of a hundred at best, never all. Evolies
of another built-in habitat do not help either. What works is what the game is about from
here on: the player builds easier grounds in the habitat creator, lets a lineage learn them
one after the other, and brings it over. The finding of the search: **a lineage learns in
gentle steps only**. A whole new wall, or a whole dead end, makes the first generation
extinct; a new wall with a wide gap, then a narrower one, then its dead end growing bit by
bit, is survived. `domain_habitat::lessons` holds the way that is known to work (22 grounds
for the Catacombs); with it, up to twelve motor genes and far less mutation at the end, the
proof masters the Warren after 507 and the Catacombs after 669 generations. A player finds
their own way - and after an extinction lets the Evolies saved last take over.

**A real maze [built].** The Minotaur is a grid of five by four chambers with one way
through - east, south, east, north, back west, north, east, south, east - and a dead end
beside almost every turn. The way is about twice as long as the habitat is wide: with the
usual lifespan of 20 seconds nobody can walk it, a longer life is part of what the player
has to find. Its training grounds (`domain_habitat::minotaur_lessons`, 33 of them) put the
walls up one by one, each growing from a stub; one wall stands only for a while, as a
scaffold that teaches the way north before the dead end beside it opens. The wall that
forces the way back west is the hard one: at a third of its length at once every seed
tried died out, in nine steps one of 24 seeds got through. The proof (seed 1, 40 seconds,
up to twelve motor genes) learns the maze itself like every ground, then lowers the
mutation, and masters it after 1815 generations; with 30 seconds no seed of 24 did.

| Complexity | Habitat | What it asks for | Status |
|---|---|---|---|
| Easy | Open Plain | move east at all | [built] |
| Easy | The Mire | take the fast lane, or be patient | [built] |
| Moderate | The Wall | one detour: two motor genes in the right order | [built] |
| Medium | Chicane | a weave: north, then south | [built] |
| Medium | The Island | a free-standing refuge: stop in time | [built] |
| Hard | The Maze | the Chicane with a third wall before the refuge: made for Evolies that know the Chicane | [built] |
| Hard | Tar Fields | around two fields of tar, south and then north: precision | [built] |
| Very hard | The Gauntlet | the Tar Fields with a third field of tar right before the refuge; made for Evolies that know the Tar Fields | [built] |
| Ultra | The Labyrinth | the Maze with a fourth wall right at the refuge; made for Evolies that know the Maze | [built] |
| Ultra | The Warren | a corridor with three walls and two dead ends; made for a lineage trained on habitats of the player's own | [built] |
| Deadly | The Catacombs | the Warren with a fourth wall; nobody gets through untrained | [built] |
| Deadly | The Minotaur | a real maze of twenty chambers, one way through and back west once; asks for a long life and a trained lineage | [built] |

- **Levels [built].** `domain_habitat::Level`; a habitat's card in the picker shows the
  level's picture and name, a medal once it is mastered, and a padlock with what opens it
  while it is locked. The setup shows the same medal on the picture of the chosen habitat.
- **The way on [built].** While the built-in habitat of the running experiment is mastered,
  "Next habitat" stands at the foot of the sidebar and in the pause menu. It leaves the
  experiment for the setup of the next habitat in line that is open and not mastered yet,
  going on at the start after the last one. With every habitat mastered, or in a habitat of
  the player's own, there is no such button.
- **Unlocking [built].** A complexity opens when one habitat of the complexity below is
  *mastered*: total adaptation reached there once. The career remembers the mastered
  habitats (`career.revo`).
- **Every built-in habitat is proven masterable [built].** A test runs a real experiment
  per habitat until every Evoly of a full population survives (`crates/game_app/src/reachable.rs`,
  `mastery`; no catch-all arm, so a new habitat needs its proof). The seeds are chosen, the
  rules are not bent. Temperament at 0 % throughout, as it is before step 8:

  | Habitat | Seed | Mutation (rate, step) | Founders | Mastered within |
  |---|---|---|---|---|
  | Open Plain | `TIDEPOOL74` | 10 %, 5 % | random | 40 generations |
  | The Mire, The Wall | `C3` | 10 %, 5 % | random | 25 |
  | Chicane | `B2` | 10 %, 5 % | random | 80 |
  | The Island | `A1` | 3 %, 1 % | random | 10 |
  | Tar Fields | `A1` | 2 %, 2 % | random | 60 |
  | The Maze | `A1` | 3 %, 1 % | the Evolies of the Chicane run above | 150 |

- **Findings from filing them (2026-12-26).** With the usual mutation (10 %, 5 %) The
  Island and Tar Fields stay at 55 to 90 % for thousands of generations: what was learnt
  does not last. They are mastered once children differ less - which is what step 6 hands
  the player. The first Maze (three walls of its own and a dead end) had no survivor at
  all in 400 generations, whatever the genome length: without a first survivor the cull
  has nothing to select. It was redrawn as the Chicane plus one wall, so that a lineage
  from the Chicane gets as far as the last turn; random founders still practically never
  master it.
- **The hardest ones need an ancestry.** For Very hard and Ultra the claim is that random
  founders practically never get anybody home, while a lineage raised on an easier habitat
  does. That is a claim about the simulation, so it is **to be shown by tests** before a
  habitat gets its complexity: random founders stay without survivors over a set number of
  generations and seeds, and a transplanted lineage has survivors. A habitat that fails
  this is easier than it looks and is filed lower. No hidden help: the cull stays binary.
- **Evolies look their part [built].** The picture of an Evoly follows the number of its motor
  genes (new designs by the author): ten forms, a new one every ten genes (1-10, 11-20, ...
  91-100), each more elaborate than the one before, with slight changes within a form as
  the genes are added: a spot on the back per gene above the first of a form. Beyond 100
  genes nothing changes any more. Vitality keeps showing in the build. The slain and the
  ones stuck in tar have pictures of their own per form; a tar pit has its own tile.
  Dropped for now, with hunger: the pictures for exhausted, dazed and attacking, the
  effects on top, the ring around siblings.

## 3. A beginning that opens up bit by bit

**[built]** the steps as a pure function (`domain_opening`), and what follows them: the
main menu, the setup, the habitat picker, the speeds and buttons of a running experiment,
the sidebar, the click on an Evoly, saving, the switch "Everything open from the start" in
the settings (and `--unlocked` on the command line), and what the game says at each step.
Changing the habitat of a running experiment is described in section 1.

**The callouts [built].** Each step is explained once, by a tour of one to four callouts
over the paused experiment (the first experiment begins with nursery, refuge, lifespan and
cull). A tour begins at the start of a generation, at most one per generation, and the
career remembers the explained steps (`career.revo`, format 3). Enter, Space or the button
go on; nothing else answers meanwhile. Different from the designer's table: every tour is
told in the running experiment, where its step is earned - the tours of steps 4 to 8 name
what is new in the setup instead of pointing at it there, so that the player learns at once
that going back to the setup is worth it. The callout of step 6 also says what mutation
rate and mutation step mean, and that the harder habitats are mastered with less of both.
The tour of step 5 - the Open Plain is mastered - has a second callout at the sidebar: there
the button "Next habitat" stands for the first time, and the callout says that it leads to
the next habitat not yet mastered, until every habitat carries its medal.
Who opens everything in the settings is told nothing.

Nothing of this is stored on its own: what is open is a pure function of what the player
has earned (achievements and career), like the achievements themselves. A player who
already has achievements finds everything open that they have earned the right to; a switch
in the settings opens everything at once for those who do not want to be led.

| Step | Opens when | What appears | What the game says |
|---|---|---|---|
| 0 | first start | Main menu: New experiment, Settings, Quit. Setup: the Open Plain and "Start". Experiment: pause, 1x to 5x. | nursery, refuge, lifespan, the cull |
| 1 | the first generation ends (*Abiogenesis*) | the Achievements page and its menu entry | every milestone is collected here |
| 2 | somebody reaches the refuge (*First Refuge*) | click an Evoly: the sidebar with its genes | genes steer, one after the other |
| 3 | ten generations | 10x to 100x, "Skip generations" | evolution needs time |
| 4 | half of a full population survives | Save and Load; the seed and its die | the same seed replays the same history |
| 5 | the Open Plain is mastered | the choice of habitat (Easy and Moderate), "Until all survive" | a harder question |
| 6 | a Moderate habitat is mastered | the settings groups Mutation and Life and record (lifespan, ancestry), the population sizes | how much children differ |
| 7 | a Medium habitat is mastered | the groups Genome and Movement; founding from a save; changing the habitat | take your Evolies further |
| 8 | a Hard habitat is mastered | the group Traits (until here every trait counts 0 %); the habitat creator; the settings code | build your own question |
| 9 | everything above | the achievement **Ontogeny** (placeholder badge) | - |

Until a step is reached, what it opens is not shown at all (not greyed out): the screen of a
beginner stays small. The settings a beginner cannot see stand at fixed beginner's values
- the temperament counts 0 % until its step.

**The first experiment is always the same [built].** Until the seed and its die appear
(step 4), "New experiment" uses a fixed seed, `TIDEPOOL74`, with the beginner's settings
(Open Plain, every trait at 0 %, everything else at its default). It is not a trick: the
same rules run, only the starting number is chosen, and anybody can type it and see the same
history. A player who starts over before step 4 sees the same history again - which is
what step 4 then explains. From step 4 on every experiment gets a random seed as today.
What the seed gives:

| Generation | Home | What it opens |
|---|---|---|
| 1 | 1 of 100, by luck | steps 1 and 2 |
| 2 to 6 | 1 to 3 of 4: the line hangs by a thread, no extinction | - |
| 7 to 9 | 8 of 12, 23 of 32, 66 of 92 | - |
| 10 | 74 of 100, the first full population | steps 3 and 4 |
| 32 | 100 of 100 | step 5 |

- **A test pins this table [built]** (`crates/game_app/src/session.rs`). Any change to the rules or to the order of random draws
  gives the seed another history; the test then says that a new opening seed is needed.
- **Step 4 needs "half of a full population".** With "half of a generation" it would open in
  generation 6, when 3 of 4 survive.
- Steps that open in the same generation are explained one per generation, in their order.

## 4. Achievements that are proven to be reachable

**[built]** Every achievement signs a contract, in two halves. Rust has no interface to
implement per achievement as PHP would; the enforcement is a `match` over the achievement
enum **without a catch-all arm**, which does not compile when an achievement is missing.

- `crates/domain_achievements/src/witness.rs`: for every achievement the shortest history
  that earns it under the rules, checked against the real rules together with "one step
  less does not earn it".
- `crates/game_app/src/reachable.rs`: for every achievement of an experiment a real
  experiment a player could set up, simulated until it earns the achievement - 100 000
  generations and a million deaths included; the two ten times larger read those records
  ten times.

**[built]** New achievements, each with its witness and its route (38 in all; two more exist only at a store):

- one per built-in habitat: mastering it;
- *Cosmopolitan*: every built-in habitat mastered (already listed in
  [09](09-achievements.md));
- *Extremophile*: a Deadly habitat mastered (section 2);
- *Ontogeny*: the beginning is behind you - every step of section 3 is open;
- **[planned M7]** candidates once lineages exist: a lineage that mastered three habitats in a row; a hard
  habitat mastered with founders from a save.

## 5. What makes it a game

- **A goal at every moment:** the next habitat, the next step, the next badge - always
  visible on the habitat cards and the achievements page.
- **Something to own:** the lineage. Its family tree and chronicle span habitats.
- **Decisions with consequences:** when to move on, which save to found from, which
  settings to risk - a move too early ends in extinction and back at the founders.
- **Findings stay findings:** a habitat nobody adapts to is still reported, not hidden.

## Decided (2026-12-26)

- **Mastered means total adaptation:** every Evoly of a full population survives, once.
  Chance has a part in it; that is accepted.
- **Ten forms of the Evoly**, a new one every ten motor genes up to 100 [built].
- **The temperament is a step of the opening.** Before that step every trait counts 0 %:
  the first habitats are adapted to within a few dozen generations.

- **Lifespan and ancestry** ("Life and record") appear with step 6, beside Population and
  Mutation: step 7 already brings two groups and two new actions.
- **After an extinction the game asks** what to do - the last save or random founders -
  only from the tenth extinction of an experiment on, and only if a save exists. Until
  then extinctions are what a beginner sees most; by then the player knows what to do.
  "Always, without asking" stays as the designer drew it. [built] The question comes at
  the start of the generation after the extinction, only once founding from a save is
  open (step 7) and only on the screen of the experiment: a fast-forward stops at such
  an extinction so that the window can ask. The random founders are there
  already; choosing the save replaces them with its Evolies (as many as the carrying
  capacity holds), as founders of a new lineage - and of every lineage after it: an
  experiment that has chosen founders is not asked again, they come back by themselves. "The last save" is the file written
  last. The answer holds for the experiment on screen and no other: the Evolies of a save
  stay its founders by themselves, and with the box ticked random founders do too - the
  experiment is not asked again; the answer is saved with it, and going back to "Random"
  founders takes it back. It is not a setting of the
  game: an answer given once must not turn the next experiment, started with random
  founders, into one founded from a save. In a running experiment the founders are
  changed on the page "Founders from a saved experiment", back to "Random" too; the
  history notes it. A save that cannot be read says so and the
  random founders stay.
- **Players who already have achievements** find open what they have earned.
- **Five new habitats** (The Island, The Maze, Tar Fields, The Gauntlet, The Labyrinth).
  Hunger is dropped for now, so the last two are hard in another way: each is the habitat
  before it with one more obstacle right at the refuge. Random founders hardly ever master
  them; Evolies that know the habitat before do, within some twenty generations (filed by
  test: Tar Fields `A1` then The Gauntlet `A1`; Chicane `B2`, The Maze `A1`, then The
  Labyrinth `C3`).
- **A fast-forward stops for the question after an extinction**, where there is one to
  ask: not in an experiment that has its answer.
- **The Chicane has a route:** seed `B2`, temperament at 0 %, masters it in generation 65.

## Decisions needed before building

None at the moment.

The pictures, screens and texts for this plan: `docs/design/the-game.md`.

## Build order

1. The contract for achievements [built]; habitat descriptions [built].
2. Complexity per built-in habitat and its icon; "mastered" per habitat in the career [built].
3. The opening steps (section 3) as a pure function, then the screens that follow it [built];
   the callouts [built].
4. Lineages: founders from another experiment, also in the setup; changing the habitat;
   the preserve switch; the question after an extinction; changing the settings of a
   running experiment; the history of an experiment [built].
5. New habitats, each filed by test; their achievements; *Cosmopolitan* and *Ontogeny*; The Gauntlet
   and The Labyrinth [built].
6. The Evolies' looks by genome size, when the designs are there.
