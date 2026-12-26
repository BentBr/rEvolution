# 07 — Measurement

What is recorded, and what the player gets to see "in the grand scheme" after 1 000 or
10 000 generations. Implemented in `crates/domain_chronicle/src/lib.rs`.

## The headline numbers [built]

The question the game exists to answer: **how long did it take, and what did it cost?**

- **Generations to total adaptation** — the first generation in which a full-capacity
  population got every single Evoly into the refuge.
- **Deaths to get there** — everyone who perished, was killed by another Evoly or was mired in the generations before.

Both come from `Chronicle::total_adaptation()`.

## Per generation [built]

One record per generation, kept for the whole experiment (10 000 records ≈ 250 KB in memory):

| Field | Meaning |
|---|---|
| `generation` | 1-based number |
| `population` | Evolies born |
| `capacity` | carrying capacity in force |
| `survivors` | in the refuge at the cull |
| `perished` | outside the refuge at the cull |
| `eaten` | killed by another Evoly during the lifespan (slain); 0 where aggression counts 0 % |
| `mired` | died in a tar pit before the cull |
| `longest_genome` | the most motor genes among the survivors (0 without survivors) |

Derived: deaths, survival rate, is-extinction, is-flawless, is-total-adaptation.

From the records [built]: the **best generation** (most survivors, the earliest on a tie),
the number of **extinctions**, and the generation count of the current **lineage** (since the
last extinction) next to the count overall.

The results beside an experiment - and the overview of a fast-forward - also say **how many
motor genes the survivors of the last generation carry**: the average (one decimal) and the
most [built]. After an extinction the line is left out.

## The census [built]

A picture of a group of Evolies as a whole (`crates/domain_census/src/lib.rs`): for vitality,
aggression, community, erraticism and for every motor gene (net east thrust, net north thrust, share of
the lifespan) the **average, the lowest and the highest value**.

- of the **living population** - the overall state, shown while watching;
- of the **survivors of the last cull** - the range of genomes that made it.

A narrow range among survivors means the habitat demands something specific; a wide one
means it does not care about that trait. The census only describes: no rule of the game
reads it. It is kept for the latest generation only; a census per generation in the chronicle
is part of the gene-pool statistics [planned M4].

## Over the whole experiment [built]

- generations simulated
- total deaths
- extinctions
- first total adaptation (generation + deaths before it)
- current stasis (length of the trailing run of total-adaptation generations)

## Planned measurements

### Gene pool per generation [planned M4]

The chronicle today says *how many* survived, not *why*. Add per generation:

- **mean and spread of every allele** across the population — to chart, e.g., the east drive
  of motor gene 1 climbing while erraticism sinks;
- **diversity**: mean allele variance (0 = everyone identical). Shows convergence, and the
  collapse after a bottleneck;
- **lineages alive**: how many founders still have descendants. Typically falls to 1 — the
  moment that happens is the population's *most recent common ancestor*;
- **mean arrival tick** of survivors — the population keeps getting *faster* long after
  survival has hit 100 %, which the survivor count alone cannot show.

### Deaths by cause and place [planned M4]

- perished vs killed vs mired over time (the counts per generation exist; the headless
  run prints them, the window has no chart of them yet);
- a **death map**: where in the habitat Evolies were at the cull, aggregated over many
  generations. Shows exactly which wall is the killer.

### The grand-scheme screen [planned M4]

After a long run, one screen:

- **survival curve** — survival rate per generation (the S-shaped take-off, the crashes);
- **population curve** with extinctions and bottlenecks marked;
- **allele river** — the mean of each gene over time;
- **timeline of events** — first survivor, each extinction, first 50 %, first 90 %, total
  adaptation, longest stasis;
- the two headline numbers, large.

### Replicates [planned M5]

Evolution is a random process: one run is an anecdote. Run the same settings with N different
seeds and report the *distribution* — median generations to total adaptation, the spread, how
often it failed within the limit. This turns "I think a higher mutation rate helps" into
something the game can actually confirm.

Replicates are independent, so they run in parallel on all cores.

## Presentation rules

- Counts are exact; never show "~" for something we counted.
- A survival rate without its population size misleads (4 of 4 is not 1000 of 1000) — always
  show both. This is why total adaptation requires full capacity.
- Long charts must stay readable at 10 000 generations: aggregate to the pixel width, and
  show min/max bands rather than hiding crashes in an average.
