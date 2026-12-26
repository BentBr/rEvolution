# 03 — The Evoly

An Evoly is fully described by two things: what it **inherited** (its genome, fixed for
life) and what has **happened to it** in this lifespan (its state).

## Inherited: the genome [built]

Every heritable value is an **allele**: a number in `0..1`. That uniformity is deliberate —
one mutation operator covers the whole genome, and every gene can be shown as a bar.

```
Genome
├── motor programme          locus count N (1..100, the "degrees of freedom")
│   ├── motor gene 1   { west, east, north, south, span }
│   ├── motor gene 2   { west, east, north, south, span }
│   └── …
└── temperament
    ├── vitality
    ├── aggression
    ├── community
    └── erraticism
```

Total alleles: `5 × N + 4`. With the default `N = 4` that is 24 numbers per Evoly.

### Motor gene

| Allele | Meaning |
|---|---|
| `west`, `east`, `north`, `south` | The four **drives**. Net thrust is `east − west` on one axis and `north − south` on the other, each in `−1..1`. |
| `span` | Relative share of the lifespan this gene is active for. |

Why four opposed drives instead of "direction + speed": it is exactly the original idea
(run west, run east, …, each with its own pace), and it has a useful property — *standing
still is easy to evolve* (two equal opposed drives cancel), while a precise diagonal takes
tuning. Mutations move an Evoly's behaviour gradually; there is no allele where a tiny change
flips the direction.

### Motor programme

Genes play **in order**, once. Gene *i* is active for `weight_i / Σ weights` of the lifespan,
with `weight = 0.05 + span` (the floor keeps every gene expressed at least briefly).

So a genome says things like: *"push east for 40 % of my life, then south-east for 25 %,
then east for the rest"*. Because spans are shares, not seconds, the same genome behaves the
same under a longer or shorter lifespan.

The locus count is what makes harder habitats solvable at all: one gene can only go straight,
two can turn one corner, a chicane needs three or more.

### Temperament [built]

Four traits, each an allele. A founder draws them at random in this order: vitality,
aggression, community, erraticism.

| Trait | Effect | Status |
|---|---|---|
| **Vitality** | Speed and strength. Pace = stride × (1 + weight × (vitality − 0.5)): half the stride for the least vital, one and a half for the most. The time it lasts in tar is scaled the same way. It is the strength in fights. And it costs energy: see below. | [built] |
| **Aggression** | How fast contact with another Evoly turns into an attack ([04](04-generation.md)). Nothing is drawn at random. | [built] |
| **Community** | The community-minded work themselves up more slowly, and defend each other when one of them is attacked nearby. | [built] |
| **Erraticism** | How sharply the course may change from one motor gene to the next, and how far its children's mutations reach ([05](05-selection-and-reproduction.md)). | [built] |

**Trait weights** [built]: an experiment says how much each trait counts, from 0 to 100 %
(default 100 % each). At 0 the trait is still inherited and mutated but does nothing; at
0 for aggression nobody is ever attacked.

**The course** [built]: the first motor gene is followed as it says. Each later gene can move
the course on each axis by at most `2 × (1 − weight × (1 − erraticism))`, never by less than
0.1. A thrust has a range of 2 (from −1 to 1), so a fully erratic Evoly - or any Evoly where
erraticism has no weight - follows every gene as it says, while a calm one cannot run full
east and then full west: it would need many genes to turn.

Measured (default settings, all traits at 100 %, 3 000 generations, seeds 1 and 7):

- **Vitality** rises to about 0.96-1.0 in every built-in habitat. Its energy cost rarely
  binds at the default lifespan, so nothing holds it back.
- **Aggression** tends to sink and **community** to rise (0.7-0.95 in The Mire, The Wall and
  Chicane): once everybody is equally strong, attacks are repelled and only cost.
- **Erraticism** sinks to about 0.02-0.16 on the Open Plain, where one course is enough, and
  rises to about 1.0 in the Chicane, which needs sharp turns.

## Lived: per-lifespan state

| State | Meaning | Status |
|---|---|---|
| `position` | Where it is in the habitat. Starts at a random point in the nursery. | [built] |
| `arrival_tick` | When it entered the refuge and has stayed since; `None` while outside. Leaving the refuge resets it. | [built] |
| `energy` | Its reserve: 1.0 at birth, never more. Spent by moving, regained by holding back and by a kill ([04](04-generation.md)). At 0 it cannot move and does not recover. Only where vitality has weight. | [built] |
| fate | Alive, mired (`mired_tick`) or slain (`slain_tick`). A dead Evoly stays where it died. | [built] |
| `kills` | How many Evolies it has killed in this lifespan. Shown in the sidebar; no rule reads it. | [built] |
| `urge`, `dazed`, `wary` | How close it is to attacking, and the ticks it still stands dazed or is left alone after an attack. | [built] |
| `rescues` | How often it helped to repel an attack. | [planned M3] |

Nothing in this table is inherited. An Evoly that learned the way dies with that knowledge;
only its genome goes on.

## Identity and ancestry

[built]: each Evoly can carry a note - the number of its founder, the births between them
and how many of those mutated - and the experiment can keep the family tree of the living
([05](05-selection-and-reproduction.md), "Ancestry"). [planned M4]: the lineage view ("which
founder's descendants took over?") and colouring Evolies by lineage.

## Same genome, different life

Two Evolies with identical genomes do not have identical lives:

- **Birth place** [built]: each is born at a random point in the nursery. A programme that
  clears the wall from the nursery's south end may hit it from the north end. A genome
  therefore has a *survival probability*, not a fixed outcome — which is what selection acts on.
- **Encounters** [built]: who it touches, and for how long, depends on everyone else - and
  decides who attacks whom. No random number is involved.
- **Motor noise** [open]: a small random wobble per tick would add a second source. Left out
  for now; birth place alone already gives a clean spread.

All of it comes from the experiment's seed, so "random" never means "unrepeatable".
