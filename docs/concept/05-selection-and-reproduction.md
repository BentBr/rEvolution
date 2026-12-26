# 05 — Selection and reproduction

How the survivors of one generation become the population of the next. Implemented in
`crates/domain_selection/src/lib.rs` and `crates/domain_genetics/src/mutation.rs`.

## The problem

After the cull there are `S` survivors. The next generation should be as large as the habitat
allows (carrying capacity `K`), must share the places **fairly** among survivors, must not
let a lucky genome be lost, and must introduce variation — *slowly*.

## The algorithm: fair-share clonal reproduction, the new first [built]

**1. Size of the next generation**

```
target = min(K, S × max_brood)
```

`max_brood` is the fecundity cap (default 4). It makes growth after a crash take generations
instead of one jump: 1 survivor → 4 → 16 → 64 → … → K. Recovery becomes something you can watch.

**2. Fair shares**

```
base      = target ÷ S        (whole number)
remainder = target mod S
brood(rank) = base + 1   for the `remainder` fittest survivors
              base       for everyone else
```

Every survivor passed the same binary test, so every survivor gets the same share. Only the
indivisible remainder goes to the fittest (earliest in the refuge). Brood sizes never differ
by more than one.

**3. Children**

- A survivor's **first** child is a copy in which each allele mutates independently: the
  new takes precedence.
- Its **second** child is its **heir**: an exact copy, no mutation.
- Every **further** child mutates again.

A survivor with room for only one child therefore leaves a mutated one. Evolution does not
stop when the habitat is full (decided 2026-12-23; before, the first child was the heir and
a flawless full generation froze the gene pool).

### Why this and not something else

| Alternative | Why not (as the default) |
|---|---|
| Fitness-proportionate (roulette) | Needs a graded fitness score. The rule says survival is binary; inventing a score ("how close did it get") would smuggle in a goal the Evolies are not supposed to know. |
| Winner takes most (rank-weighted) | The fastest genome would take over in a few generations; diversity collapses and the population gets stuck on harder habitats. |
| Pure random sampling of survivors | Fair on average but noisy: a good genome can get zero children by bad luck. Equal shares are the fair draw without the noise. |
| No heirs (mutate every child) | A genome that works can be lost entirely to mutation. With an heir as second child, anything that survived with room for two children gets the same chance again. |
| Heir first (the rule until 2026-12-23) | Guarantees that a genome is only ever removed by the cull - but at full capacity every place goes to an heir and nothing new is ever born. |

What this costs: with one child per survivor a working genome **can** now be lost to a bad
mutation. The population pays a steady price for staying able to change.

### Worked examples (K = 100, max_brood = 4)

| Survivors | Target | Broods |
|---|---|---|
| 1 | 4 | 4 |
| 10 | 40 | 4 each |
| 30 | 100 | 10 survivors get 4, 20 get 3 |
| 99 | 100 | the earliest arrival gets 2 (a mutant and its heir), the rest 1 mutant each |
| 100 | 100 | 1 each — every child is a mutated copy of its parent |
| 0 | — | extinction, see below |

Measured with the defaults (seed 1, 3 000 generations, mutation rate 10 %, step 5 %): Open
Plain, The Mire and The Wall reach total adaptation (generations 6, 78, 75) and then hover
at 93-99 of 100 - a perfect generation happens, ten in a row (Stasis) did not. **Chicane
stays near 60 of 100 and did not reach total adaptation**: on a hard habitat the steady
mutation costs more than selection wins back. That is a finding, not a bug; a lower mutation
rate is the setting to try there.

These numbers were measured before the traits counted (vitality as speed and strength,
energy, attacks, erraticism). With all trait weights at 100 %, the default now, the picture
differs - see "What was measured" in [04](04-generation.md).

## Mutation [built]

For each allele of a non-heir child:

- with probability **mutation rate** (default 0.10) it shifts,
- by a bell-shaped random amount with standard deviation **mutation step** (default 0.05),
  bounded to about ±3.5 steps,
- and is clamped back into `0..1`.

**The parent's erraticism scales the step** [built]: a child's step is
`mutation step × (1 + weight × (erraticism − 0.5))`, with the parent's erraticism and the
weight erraticism has in the experiment (`MutationConfig::of_parent`). At full weight the
children of a fully calm parent mutate in steps half as large, those of a fully erratic one
in steps one and a half times as large; a parent in the middle mutates as the experiment
says. The rate stays as it is, and no parent stops mutating. Erraticism is itself inherited
and mutated, so how far a line's mutations reach is something the cull selects.

With 24 alleles that is ~2.4 mutated alleles per child, each moving by about 5 % of its range:
children are recognisably their parent's, yet no two are alike. "Slightly, not too much too
fast" is these two numbers — and both are experiment settings to play with:

- rate/step too **low** → adaptation crawls, the population cannot escape a dead end;
- too **high** → children forget what their parents knew (*error catastrophe*); survival never
  climbs.

Finding that sweet spot per habitat is one of the game's goals ([08](08-goals.md)).

### Structural mutation [built]

- **Gene duplication**: a motor gene is copied in place (splitting its span), raising the
  locus count up to the configured maximum - see "Growing genomes" below.
- **Gene deletion**: a motor gene is dropped - see "Shrinking genomes" below.

Then "degrees of freedom" becomes the *ceiling*, and populations start simple and grow
complexity only where the habitat rewards it.

## Extinction [built]

If nobody survives there is nobody to reproduce. The habitat is then **recolonised** - by a
fresh set of random founders, or by the children of the Evolies of a saved experiment where
the player chose those as founders (the same founders every time, their children mutated as
always, see [15](15-the-game.md)) - and the chronicle
records the extinction. The recolonisers
start a new **lineage**: the generation count shown starts again at 1, and the **extinction
counter** goes up by one. The count of generations overall keeps running next to it. Reason: an unattended
run of 10 000 generations must not silently stop at generation 37.

This is honest random search — no gradient, no "the closest ones live". On The Wall it
typically takes a handful of extinctions before a founder happens to do the detour; from then
on evolution takes over. The count of extinctions before first success is itself a measurement.

An alternative ending — the experiment simply **ends** at extinction ("hardcore") — is
[planned M5] as a setting.

## Growing genomes: gene duplication [built]

Optional (off by default): genomes start with few motor genes and may grow up to a limit.

- Gaining genes is a mutation of the individual, not a schedule. Each mutating child (never
  the heir) gains genes with the chance set for the experiment - as long as its genome is
  below the limit.
- A gained gene comes from **splitting one of its own genes in two**: the gene, chosen at
  random, and a copy right behind it, each lasting half as long as the original did. The
  child therefore moves exactly like one without the split - the extra gene costs nothing at
  first and can spread by chance; afterwards the two halves mutate on their own, which is
  what gives the genome a new degree of freedom. (A gene already at the shortest possible
  share keeps it, so that pair lasts slightly longer.)
- Earlier the copy kept the full length of its original. That stretched one piece of
  behaviour at the cost of all others, and an adapted population culled almost every such
  child: in 10 000 generations hardly a new gene spread. Changed on 2026-12-23.
- How many at once is a setting: one, a fixed number, or a random number.
- Genomes of different length live side by side; whether the longer one is worth it is
  decided by the cull alone. Nothing steers which gene is copied or who gains one.
- Switched off, or at the limit, no random number is drawn for it: experiments without
  growth replay exactly as before.
- The ancestry note of such a child says how many genes it gained instead of naming changed
  genes (the positions no longer line up with the parent's).

## Shrinking genomes: gene deletion [built]

Optional (off by default), and independent of growth.

- Each mutating child (never the heir) loses **one** motor gene with the chance set for the
  experiment, after its alleles were copied and after its chance to gain genes.
- Which gene goes is drawn at random. The others stay as they are and share the lifespan
  among themselves, so - unlike a gained gene - a lost one changes how the child moves at
  once. Whether the shorter genome is worth it is decided by the cull alone.
- The last gene is never lost.
- Switched off, or with a single gene, no random number is drawn for it: experiments
  without deletion replay exactly as before.
- The ancestry note of such a child says how many genes it lost instead of naming changed
  genes.

## Ancestry [built]

Clonal reproduction gives every Evoly exactly one parent, so every line leads back to exactly
one founder. How much of that is remembered is a setting; none of it is ever read by the
simulation, so recording it cannot change an experiment.

- **Off**: nothing.
- **Note per Evoly** (default): each Evoly carries the number of its founder, the number of
  births between them, how many of those births changed the genome, and what its own birth
  changed. The note has a fixed, small size however long the experiment runs.
- **Family tree**: in addition every ancestor of the living Evolies is kept with its genome.
  A line that dies out is forgotten at once, and a run of exact copies (heir after heir) is
  one entry that names the generations it spans. So the tree grows only with changes that
  survive: while a population still adapts, by some entries per generation; once its gene
  pool is frozen, not at all. Measured: 3 000 generations on The Wall, 100 Evolies - 144
  entries, the compressed save 18 kB instead of 13 kB. Without folding the copies the same
  save was several megabytes.

Founders are numbered in birth order; an extinction ends all lines, and the recolonising
founders start new ones at 1. An experiment saved without ancestry has none: it is never made
up afterwards.

## Sexual reproduction [open]

Recombination (two parents, crossover of motor programmes) would let two partial solutions
combine. Deliberately not in the first versions: clonal reproduction is easier to follow on
screen and already adapts on all built-in habitats.

## Measured behaviour of the built version

Measured before the traits counted - the first trait then only slowed an Evoly down - and
no seed replays as it did then. What was measured with the traits on is in [04](04-generation.md).

Default settings (20 s lifespan, 4 loci, 100 founders, K = 100), release build, seeds 1–3,
1 000 generations each. Generation numbers count over all lineages.

| Habitat | Extinctions | Survivors in generation 50 | Total adaptation in generation | Deaths until then |
|---|---|---|---|---|
| Open Plain | 1 / 0 / 0 | 100 / 99 / 100 | 6 / 51 / 19 | 199 / 1 346 / 168 |
| The Mire | 7 / 7 / 3 | 99 / 100 / 93 | 18 / 23 / 55 | 816 / 856 / 1 058 |
| The Wall | 2 / 5 / 3 | 97 / 98 / 95 | 59 / 37 / 91 | 1 174 / 793 / 1 260 |
| Chicane | 12 / 272 / 57 | 76 / 0 / 0 | 153 / 338 / 65 | 3 205 / 28 177 / 5 809 |

What the numbers show:

- The rules work as designed: every habitat is adapted to, from random founders, by culling,
  fair shares and small mutations alone.
- Difficulty shows up as **extinctions before the first lucky founder**, far more than as slow
  climbing afterwards. Once one Evoly gets through, the population follows within tens of
  generations.
- The spread between seeds is large (Chicane: 68 vs 392 generations). One run is an anecdote —
  the case for replicates ([07](07-measurement.md)).
- The last few percent take longest: 98 % survival comes quickly, 100 % of 1 000 much later.
- Total adaptation is **not permanent**. Chicane seed 1 was back at 958 of 1 000 in generation
  1 000: a genome that got home from one birth place can fail from another.

Speed: 10 000 generations on The Wall took 30 s single-threaded on the development machine
(measured before generations used several cores, see [06](06-experiment-and-playback.md)).

The command was `game_app --headless 1000 --habitat <name> --seed <n>`; today it gives other
numbers (the traits count by default, and every seed's history has changed).
