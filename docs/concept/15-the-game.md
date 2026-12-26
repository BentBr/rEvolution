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
| **Founding from a save.** A new experiment can take its founders from a saved experiment instead of random genomes: the population of that save as it stands. Setup gets a line "Founders: random / from a saved experiment". | [planned M7] |
| **Changing the habitat of a running experiment.** Between two generations the player can move the population to another unlocked habitat. The chronicle goes on and notes the move; survival is measured per stay. | [planned M7] |
| **Extinction** recolonises with random founders, as today - or the player loads a save and goes on from there. | recolonise [built], the offer to load [planned M7] |
| **Same seed, same history** still holds: a history is seed + settings + founders + the list of moves (generation, habitat). A founding population is part of the save. | [planned M7] |
| Genomes of different lengths, and settings that differ from those the lineage grew up with, are allowed: that is the experiment. | [planned M7] |

What this changes in the code: `Experiment` gets founders that can be given, and a habitat
that can change; `ExperimentConfig` no longer says everything about a history, so the save
carries the moves. The save format rises. Total adaptation, stasis and the per-habitat
achievements are counted per stay in a habitat, not over the whole chronicle.

**Preserving a population [planned M7].** A total adaptation does not repeat by itself: the
next generation mutates and is placed anew. A switch on the experiment screen ("Preserve" /
"Back to nature", with a tooltip) freezes it: while it is on, no child mutates and every
generation starts from the same places, so every generation is the same and a 100 % stays a
100 %. Switched off, mutation and random placement go on as before. The switch is part of
the history (generation and state), so a seed still replays.

## 2. Habitats that build on each other

Every built-in habitat gets a **complexity** - one of six fixed levels (Easy, Moderate,
Medium, Hard, Very hard, Ultra), each with a translated name and an icon on the habitat's
card - and, like custom habitats since this change, a short description.

| Complexity | Habitat | What it asks for | Status |
|---|---|---|---|
| Easy | Open Plain | move east at all | [built] |
| Easy | The Mire | take the fast lane, or be patient | [built] |
| Moderate | The Wall | one detour: two motor genes in the right order | [built] |
| Medium | Chicane | a weave: north, then south | [built] |
| Medium | The Island | a free-standing refuge: stop in time | [planned M7] |
| Hard | The Maze | several turns and a dead end that looks promising | [planned M7] |
| Hard | Tar Fields | a path between tar pits: precision, and vitality | [planned M7] |
| Very hard | The Gauntlet | long and narrow: energy runs out unless the Evolies rest or feed | [planned M7] |
| Ultra | The Labyrinth | more turns than random founders ever find | [planned M7] |

- **Unlocking.** A complexity opens when one habitat of the complexity below is *mastered*:
  total adaptation reached there once.
- **The hardest ones need an ancestry.** For Very hard and Ultra the claim is that random
  founders practically never get anybody home, while a lineage raised on an easier habitat
  does. That is a claim about the simulation, so it is **to be shown by tests** before a
  habitat gets its complexity: random founders stay without survivors over a set number of
  generations and seeds, and a transplanted lineage has survivors. A habitat that fails
  this is easier than it looks and is filed lower. No hidden help: the cull stays binary.
- **Evolies look their part.** The picture of an Evoly follows the number of its motor
  genes (new designs by the author): ten forms, a new one every ten genes (1-10, 11-20, ...
  91-100), each more elaborate than the one before, with slight changes within a form as
  the genes are added. Beyond 100 genes nothing changes any more. Vitality keeps showing
  in the build.

## 3. A beginning that opens up bit by bit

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
| 6 | a Moderate habitat is mastered | the settings group Mutation, the population sizes | how much children differ |
| 7 | a Medium habitat is mastered | the groups Genome and Movement; founding from a save; changing the habitat | take your Evolies further |
| 8 | a Hard habitat is mastered | the group Traits (until here every trait counts 0 %); the habitat creator; the settings code | build your own question |
| 9 | everything above | the achievement **Ontogeny** (placeholder badge) | - |

Until a step is reached, what it opens is not shown at all (not greyed out): the screen of a
beginner stays small. The settings a beginner cannot see stand at fixed beginner's values
- the temperament counts 0 % until its step.

**The first experiment is always the same [planned M7].** As long as the player has no
achievement, "New experiment" uses a fixed seed, `TIDEPOOL74`, with the beginner's settings
(Open Plain, every trait at 0 %, everything else at its default). It is not a trick: the
same rules run, only the starting number is chosen, and anybody can type it and see the same
history. Every experiment after it gets a random seed as today. What the seed gives:

| Generation | Home | What it opens |
|---|---|---|
| 1 | 1 of 100, by luck | steps 1 and 2 |
| 2 to 6 | 1 to 3 of 4: the line hangs by a thread, no extinction | - |
| 7 to 9 | 8 of 12, 23 of 32, 66 of 92 | - |
| 10 | 74 of 100, the first full population | steps 3 and 4 |
| 32 | 100 of 100 | step 5 |

- **A test has to pin this table.** Any change to the rules or to the order of random draws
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

**[planned M7]** New achievements, each with its witness and its route:

- one per built-in habitat: mastering it;
- *Cosmopolitan*: every built-in habitat mastered (already listed in
  [09](09-achievements.md));
- *Ontogeny*: the beginning is behind you - every step of section 3 is open;
- candidates once lineages exist: a lineage that mastered three habitats in a row; a hard
  habitat mastered with founders from a save.

## 5. What makes it a game

- **A goal at every moment:** the next habitat, the next step, the next badge - always
  visible on the habitat cards and the achievements page.
- **Something to own:** the lineage. Its family tree and chronicle span habitats.
- **Decisions with consequences:** when to move on, which save to found from, which
  settings to risk - a move too early ends in extinction and random founders.
- **Findings stay findings:** a habitat nobody adapts to is still reported, not hidden.

## Decided (2026-12-26)

- **Mastered means total adaptation:** every Evoly of a full population survives, once.
  Chance has a part in it; that is accepted.
- **Ten forms of the Evoly**, a new one every ten motor genes up to 100.
- **The temperament is a step of the opening.** Before that step every trait counts 0 %:
  the first habitats are adapted to within a few dozen generations.

## Decisions needed before building

1. **Players who already have achievements:** open what they have earned (the plan above),
   or start everybody at step 0?
2. **How many new habitats now:** all five of the table, or two or three first and the rest
   once lineages exist to test them with?
3. **Habitats nobody has mastered yet.** With mastered = total adaptation, the Chicane has
   no proven route (55-70 % after 3 000 generations): its achievement needs a setting or a
   lineage that gets everybody home, found by experiment, before it can exist.

The pictures, screens and texts for this plan: `docs/design/the-game.md`.

## Build order

1. The contract for achievements [built]; habitat descriptions [built].
2. Complexity per built-in habitat and its icon; "mastered" per habitat in the career.
3. The opening steps (section 3) as a pure function, then the screens that follow it.
4. Lineages: founding from a save, then changing the habitat.
5. New habitats, each filed by test; their achievements; *Cosmopolitan* and *Ontogeny*.
6. The Evolies' looks by genome size, when the designs are there.
