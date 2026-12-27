# 11 — Roadmap

Milestones in build order. Each ends in something that can be run and judged. A milestone is
done when its rules are **[built]** in the concept files, covered by tests, and the gate is green.

## M0 — Foundation ✅ done

The walking skeleton: everything exists end to end, thin.

- Workspace of 12 crates with the dependency matrix enforced.
- Strict lint regime, local gate, hooks, coverage script, Docker fallback.
- Genome (motor programme + temperament), mutation, seeded PRNG.
- Three habitats; movement with sliding along barriers.
- One generation tick by tick; the cull; survivors ranked by arrival.
- Fair-share reproduction (a mutated child first, then the heir) and a fecundity cap; recolonisation after extinction.
- Chronicle with the headline measurements; 12 achievements.
- Window: habitat, Evolies, HUD, speeds 1×–20×, pause. Headless CLI with save file.
- **Proven:** populations adapt on all three habitats with the rules as designed.

Not in M0: predation, energy, background fast-forward, any menu or chart.

## The lab ✅ done (most of the former M2, parts of M1 and M5)

*Goal: set up an experiment, run it, save it and understand it without the command line.*

- Main menu, pause menu, English and German with a language switch (now ten languages, chosen from a list).
- Setup screen with every setting; founders and capacity default to 100.
- Save under a name, load from a list; files carry format and game version.
- Fast-forward in the window (key 6): counters only, stops at the next total adaptation.
- Click an Evoly: its state, current action and whole genome.
- Overall state: average and range of every trait, for the population and for the survivors.
- Counters: best result so far, extinctions, generation count restarting per lineage.
- Impediments (slow zones) and a fourth habitat, The Mire.
- Habitat creator: draw, move and erase zones, barriers and impediments; save, load, change;
  an optional description per habitat.
- Achievements screen: unlocked ones named, the rest hidden; kept across experiments.
- 23 achievements, among them achievements of the player (a saved habitat, adapted
  experiments counted across experiments, one hour without a pause).
- Tar pits: impediments that kill after 2 seconds inside; deaths in them are counted.
- App icon: in the Windows `.exe`, on the running window, and in a macOS application bundle.
- Workspace of 14 crates then (`domain_census`, `domain_i18n` added); 16 today, with
  `domain_ancestry` and `domain_opening`.

## M1 — Make it readable

*Goal: someone who has never seen it understands what is happening within a minute.* The look is
designed: [docs/design](../design/README.md).

- A short pause at the cull showing who lived and who died, before the next birth. The picture
  for the perished exists for every form (`assets/evoly/form_01/perish.png`).
- The inspected Evoly's motor programme as a path preview.

## M2 — Long runs

- Restart with the same seed; restart with a new seed.
- Autosave.

## M3 — Predation and cooperation (partly done)

*Goal: vitality, aggression, community and erraticism matter — and it is not obvious which wins.*

Done [built], rules in [03](03-evoly.md) and [04](04-generation.md):

- Four traits with a weight each (0-100 %, a setting and `--traits`).
- Vitality as speed, strength and time in tar; energy that moving burns, holding back and a
  kill give back, and whose end stops an Evoly.
- Erraticism: the limit on turning between motor genes, and the reach of the children's
  mutations.
- Attacks on contact, decided by vitality and energy, defence by the community-minded nearby;
  the refuge and the first second of a lifespan are safe. `eaten` is real.
- Sidebar: energy, kills, "Killed by another Evoly"; the killed are drawn pale red. Headless
  lines name the killed and the mired and the survivors' average temperament.
- Siblings are spared: no attack on an Evoly of the same parent (decided 2026-12-26).

Not done:

- Hunger, so that vitality and aggression do not simply end at the top and holding together
  is a way of its own (decided 2026-12-26; the mechanism is to be found by experiment).
- Crowding ([14](14-crowding-plan.md)) is dropped for now (decided 2026-12-26).
  Its occupancy grid would also replace the plain west-to-east contact search of attacks.
- Achievements for kills and rescues ([09](09-achievements.md)); rescues are not counted.
- Random attack chances: an attack is the outcome of contact time, not of a draw
  ([13](13-predation-plan.md)). Whether a chance is wanted at all is open.
- Tuning until at least two distinct strategies are viable on some habitat. Measured so far:
  vitality rises to the top everywhere, aggression tends to sink, and no herds were observed
  ([04](04-generation.md)). The goal of the milestone is therefore **not** reached.

This is the riskiest milestone: the rules are a design hypothesis. Budget time to change them.

## M4 — The grand scheme

*Goal: after 10 000 generations, one screen tells the story.*

- Gene-pool statistics per generation (allele means, diversity, lineages alive, mean arrival).
- Ancestry: ids, parents, founder lineage; colour by lineage.
- The grand-scheme screen: survival curve, population curve, allele river, event timeline.
- Death map.
- Personal bests per habitat; migration of old save formats.
- Gene-pool achievements.

## M5 — Depth

- ✅ Habitats: The Island, The Maze, The Gauntlet. Habitat ladder with unlocking (built with M7).
- Replicates: N seeds in parallel, distributions instead of anecdotes.
- Investigations (guided research goals) with finish lines.
- "End on extinction" mode.
- Creator: free-standing shapes, per-impediment strength, a reachability check.

## M6 — Open-ended evolution

- ✅ Structural mutation: gene duplication and deletion; locus count becomes a ceiling
  ([05](05-selection-and-reproduction.md)).
- Changing habitats: the world shifts every N generations.
- Sexual reproduction with crossover [if it earns its complexity].

## M7 — From simulator to game

The plan is [15 — From simulator to game](15-the-game.md); its build order in short:

- ✅ Every achievement proves that it can be earned (a witness under the rules, a real
  experiment in the simulation). Custom habitats carry a description.
- ✅ Complexity per built-in habitat, with its icon; "mastered" per habitat in the career.
- ✅ A beginning that opens up step by step, as a pure function of what the player earned
  (`domain_opening`): menu, setup, habitat picker, the controls of a running experiment.
  Each step is explained once by callouts over the paused experiment.
- Lineages: ✅ founders from a saved experiment (in the setup; headless `--from`).
  ✅ Changing the habitat of a running experiment (pause menu; from the next generation on).
  ✅ Preserving a generation with a switch (born again, identical, not recorded).
  ✅ The question after an extinction (from the tenth on, with a save): the last saved
  experiment or random founders, "Always, without asking".
  ✅ Changing the settings of a running experiment and taking founders from a save while
  it runs (pause menu, "All settings"); every such deed is kept in the history of the
  experiment and listed there. A fast-forward stops for the question after an extinction.
- ✅ New habitats The Island, The Maze, Tar Fields, each proven masterable by a test; an
  achievement per built-in habitat; *Cosmopolitan* and *Ontogeny*. ✅ The Gauntlet and The
  Labyrinth, made for Evolies that know the habitat before (hunger is dropped for now).
  ✅ The level Deadly, The Warren and The Catacombs: corridor mazes nobody adapts to
  untrained, mastered by a lineage trained on habitats of the player's own; *Extremophile*.
  ✅ A habitat of the player's own shows that it was mastered.
  ✅ The Minotaur: a real maze (Deadly), mastered by a trained lineage with a long life.
  ✅ Chosen founders stay the founders: their children come back after every extinction.
- ✅ Evolies that look different with the number of their motor genes: ten forms, a new
  one every ten genes.

## Cross-cutting, any time

- **CI** runs `scripts/gate.sh` on macOS + Windows (`.github/workflows/ci.yml`); the macOS
  job currently gets no runner. The release-please workflow is still to be added (its
  config is already in the repository).
- **Localisation** of the command-line output, if wanted.
- **Sound** — music and the sounds of the buttons are built (see `docs/design/music.md`);
  sounds for the cull and for total adaptation are optional and late.
- **Habitats to and from others** [built] — a saved habitat goes out as a file with its
  picture, a file from somebody else comes in by dropping it on the window; see
  [experiment and playback](06-experiment-and-playback.md). At a store the Workshop moves
  these very files.
- **Steam** [built behind the feature `steam`, not yet run against Steam] — a release on
  Steam as an optional layer. The game tells its store every unlocked achievement by a
  fixed name (`infra_store`), shares habitats through the Workshop and takes in the
  subscribed ones by itself; `--achievement-table` prints the achievements as a store
  lists them, in every language. A version without a store has no store-only
  achievements (*Panspermia*, *Invasive Species*) and moves habitats as files.
  Open: the app id and the first run against Steam, the Workshop's settings at Steam,
  packaging (Steam's library goes beside the executable), saved experiments in the
  Workshop. All of it, with the steps at Steam: [16 — Steam](16-steam.md).
  The game stays complete without it and never needs a connection.

## Order rationale

The lab came first because predation needs long runs, settings and saved experiments to be
judged at all. M1 and M2 are polish on what exists and can be interleaved with M3. M4 after M3:
the statistics should already include deaths by cause. M5/M6 are where the game becomes deep
rather than complete.
