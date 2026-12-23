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
    ├── vigor
    ├── aggression
    └── altruism
```

Total alleles: `5 × N + 3`. With the default `N = 4` that is 23 numbers per Evoly.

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

### Temperament

| Trait | Effect | Status |
|---|---|---|
| **Vigor** | Slows the Evoly: pace = stride × (1 − 0.5 × vigor). Decides fights. | drag [built], fights [planned M3] |
| **Aggression** | Probability of attacking an Evoly it touches. | [planned M3] |
| **Altruism** | Defends neighbours under attack, at an energy cost. | [planned M3] |

Until predation lands, vigor is pure cost — and evolution duly breeds it out. That is the
intended behaviour of an honest simulator, and a nice first thing to observe.

## Lived: per-lifespan state

| State | Meaning | Status |
|---|---|---|
| `position` | Where it is in the habitat. Starts at a random point in the nursery. | [built] |
| `arrival_tick` | When it entered the refuge and has stayed since; `None` while outside. Leaving the refuge resets it. | [built] |
| `energy` | Reserve spent by moving and fighting, refilled by eating. Exhausted Evolies fall into torpor (cannot move). | [planned M3] |
| `fate` | Alive, eaten. | [planned M3] |
| `kills`, `rescues` | Counters for statistics and achievements. | [planned M3] |

Nothing in this table is inherited. An Evoly that learned the way dies with that knowledge;
only its genome goes on.

## Identity and ancestry [planned M4]

Each Evoly gets an `id`, its `parent` id and the id of its founder ancestor (`lineage`), plus
the number of mutations separating it from that founder. This powers the lineage view ("which
founder's descendants took over?") and colouring Evolies by lineage.

## Same genome, different life

Two Evolies with identical genomes do not have identical lives:

- **Birth place** [built]: each is born at a random point in the nursery. A programme that
  clears the wall from the nursery's south end may hit it from the north end. A genome
  therefore has a *survival probability*, not a fixed outcome — which is what selection acts on.
- **Encounters** [planned M3]: who it meets, and when, depends on everyone else.
- **Motor noise** [open]: a small random wobble per tick would add a second source. Left out
  for now; birth place alone already gives a clean spread.

All of it comes from the experiment's seed, so "random" never means "unrepeatable".
