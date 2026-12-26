# 08 — Goals

What the player is trying to do. The game has one primary goal per experiment and a ladder of
goals across experiments.

## The primary goal: total adaptation

> Get **every** Evoly of a **full-capacity** population into the refuge.

It is reached the first time a generation at carrying capacity has zero deaths. The game then
shows the two numbers that make runs comparable:

- **how many generations it took**, and
- **how many Evolies died getting there**.

The experiment keeps running afterwards — the player decides when to stop.

Why "full capacity": a lone survivor's four clones all getting home is zero deaths too, but it
is luck, not an adapted population.

## Secondary goals within one experiment

These give the middle of a run a shape. Each is a line on the event timeline
([measurement](07-measurement.md)).

| Goal | Reached when |
|---|---|
| **First refuge** | any Evoly survives for the first time |
| **Take-off** | survival rate first exceeds 50 % |
| **Majority adapted** | survival rate first exceeds 90 % |
| **Total adaptation** | the primary goal |
| **Stasis** | total adaptation held for 10 consecutive generations |
| **Common ancestor** | all living Evolies descend from one founder [planned M4] |

## Efficiency goals: beat your own numbers

Once a habitat can be adapted to, the question becomes *how well*. Per habitat, the game
keeps personal bests:

- **Fewest generations** to total adaptation.
- **Fewest deaths** to total adaptation — a different optimisation: a small, careful
  population loses fewer lives but takes longer.
- **Fewest loci**: total adaptation with the smallest locus count that can do it at all.
- **Shortest lifespan**: how little time does a population need?

Because experiments are seeded, bests are verifiable: settings + seed reproduce the run.
To keep a best from being one lucky seed, record-worthy results should hold as the *median of
several seeds* [planned M5, with replicates].

## The habitat ladder

Each habitat is a harder question. Finishing one (total adaptation) unlocks the level
above it [built]: the levels, what opens them and the proof that each habitat can be
mastered are in [15 — From simulator to game](15-the-game.md).

| Step | Habitat | New demand |
|---|---|---|
| 1 | Open Plain | move at all, in the right direction [built] |
| 2 | The Wall | a detour [built] |
| 3 | Chicane | a sequence of turns [built] |
| 4 | The Island | a free-standing refuge: stop in time [built] |
| 5 | The Maze | the Chicane and one more turn: made for Evolies that know the Chicane [built] |
| 5 | Tar Fields | around two fields of tar [built] |
| 6 | The Gauntlet | the Tar Fields and a third field at the refuge: made for Evolies that know the Tar Fields [built] |
| 6 | The Labyrinth | the Maze and a fourth wall at the refuge: made for Evolies that know the Maze [built] |
| 6 | The Warren | a corridor maze of three walls: made for a lineage trained on habitats of the player's own [built] |
| 7 | The Catacombs | the Warren and a fourth wall: nobody gets through untrained [built] |
| 7 | The Minotaur | a real maze: one way through twenty chambers, dead ends beside it [built] |
| 7 | Shifting Ground | the habitat changes every N generations: can a population re-adapt? [planned M6] |

## Research goals: questions the lab can answer

The deepest way to play is to ask something and let the experiment answer. The game suggests
these as "investigations", each with a concrete finish line:

- **The mutation sweet spot** — find the mutation rate that reaches total adaptation fastest
  on The Wall. (Too low crawls, too high forgets.)
- **The price of complexity** — does a locus count of 8 adapt faster or slower than 4 on the
  Chicane?
- **Small is fragile** — how low can the carrying capacity go before populations keep dying out?
- **Does strength pay?** — under which conditions does vitality *not* rise? With the default
  settings it climbs to about 0.96-1.0 in every built-in habitat: its energy cost rarely
  binds at a lifespan of 20 s. [planned as an investigation; the rules are built]
- **Do herds form?** — find settings where community reaches fixation. Measured so far:
  community tends to rise (0.7-0.95 in The Mire, The Wall, Chicane), but no herd that
  defends as a visible flock was observed. [planned as an investigation; the rules are built]
- **Recovery** — after total adaptation on one habitat, switch the habitat: how many
  generations to re-adapt, compared with starting from random founders? [needs M6]

## What is deliberately not a goal

- **Score.** No points. The numbers are generations and deaths, and they mean what they say.
- **Speedrunning the wall clock.** Simulation speed is a convenience, not an achievement.
- **Keeping Evolies alive.** Deaths are how it works; the game never frames a death as the
  player's failure.
