# 02 — Glossary

One name per thing, taken from evolutionary biology where a fitting term exists. These names
are used identically in code, UI and docs. The middle column maps the original working words.

## The big picture

| Term | Was called | Meaning |
|---|---|---|
| **Evoly** (pl. Evolies) | entity | One individual creature. |
| **Population** | all evolies | All Evolies alive in one generation. |
| **Generation** | run | One lifespan of one population: birth → life → cull. Numbered from 1. |
| **Lifespan** | timespan (seconds) | How long a generation lives before the cull. Configured in seconds. |
| **Experiment** | simulation / set of runs | One population evolving through consecutive generations, fully defined by its settings and seed. |
| **Seed** | — | The number all randomness derives from, written as ten characters (digits and A-Z). Same seed + settings = same history. |
| **Chronicle** | measurement | The record of every generation of an experiment. |
| **Lineage** | — | The generations between two extinctions. The generation count starts at 1 with every lineage. |
| **Census** | average / overall state | Average, lowest and highest value of every trait in a group of Evolies. |

## The world

| Term | Was called | Meaning |
|---|---|---|
| **Habitat** | map / level | The world of an experiment. |
| **Nursery** | starting zone | Where Evolies are born. |
| **Refuge** | finishing zone | The only place that survives the cull. (Biology: *refugium* — an area where a population survives a period of hostile conditions.) |
| **Barrier** | obstacle | Solid ground Evolies cannot cross. |
| **Impediment** | slow zone | Ground Evolies can cross, but only slowly. |
| **Tar pit** | — | An impediment that also kills: an Evoly that has spent 2 seconds of its life in tar pits dies there (1 second the least vital, 3 the most, where vitality counts). It is **mired**. |
| **Habitat creator** | — | The editor in which habitats are drawn with the mouse. |
| **Cull** | time runs out | The moment the lifespan ends: everyone outside the refuge dies. This is the *selection event*. |

## Heredity

| Term | Was called | Meaning |
|---|---|---|
| **Genome** | setup of skills | Everything an Evoly inherits. |
| **Gene** | skill | One heritable unit of the genome. |
| **Locus** (pl. loci) | skill slot | A position in the genome where a gene sits. |
| **Allele** | skill value | The value at a locus. Here always a number in `0..1`. |
| **Locus count** | degrees of freedom / possible count of skills | How many motor genes a genome has. More loci = more distinct moves per life = more complex paths possible. |
| **Motor gene** | run left / right / top / bottom + speed | One step of the movement programme: four *drives* and a *span*. |
| **Drive** (west, east, north, south) | run left / right / bottom / top | How hard the gene pushes in one direction. Opposed drives cancel, so direction *and* pace come from the same four alleles. |
| **Span** | x seconds | The share of the lifespan a motor gene is active for. |
| **Motor programme** | — | All motor genes in order: the Evoly's complete behaviour. |
| **Temperament** | strength, aggressiveness, cooperativeness | The four scalar traits below. |
| **Vitality** | strength | Speed and strength: a vital Evoly is faster, lasts longer in tar and wins fights - and burns its energy sooner. |
| **Aggression** | aggressiveness | Readiness to attack an Evoly it touches. |
| **Community** | cooperativeness | How much it holds with others: it attacks less, and the community-minded nearby defend it. |
| **Erraticism** | — | How sharply its course may change from one motor gene to the next, and how far its children's mutations reach. |
| **Trait weight** | — | How much a trait counts in an experiment, 0-100 %. At 0 the trait is inherited but does nothing. |
| **Energy** | — | An Evoly's reserve in one lifespan, from 1 at birth to 0: spent by moving, regained by holding back and by a kill. With none left it cannot move. Not inherited. |
| **Genotype / phenotype** | — | Genotype = the genome. Phenotype = what actually happens when that genome lives a life in a habitat, from a particular birth place. |

## Change and selection

| Term | Was called | Meaning |
|---|---|---|
| **Mutation** | random element | A small random shift of one allele when a genome is copied. |
| **Mutation rate** | — | Probability that any single allele mutates in a copy. |
| **Mutation step** | not too much too fast | Typical size of one shift (standard deviation, in allele units). |
| **Environmental variance** | spawn location | Why identical genomes fare differently: each Evoly is born at a random spot in the nursery. |
| **Selection** | survives / dies | Differential survival. Here: the cull, plus the deaths before it - in tar pits and by other Evolies. |
| **Survivor** | — | An Evoly inside the refuge at the cull. |
| **Perished** | the rest dies | Outside the refuge at the cull. |
| **Slain** (counted as `eaten`) | eaten evolies die | Killed by another Evoly during the lifespan. The window says "killed by another Evoly"; the generation record counts it in its field `eaten`. |
| **Fitness** | superior skill set | Reproductive success. Among survivors: earlier arrival in the refuge ranks fitter. |
| **Founders** | always 100 at start | The random population of generation 1. |
| **Carrying capacity (K)** | max, configurable (default 100) | The largest population the habitat supports. |
| **Fecundity / brood** | duplicate | Brood = one survivor's children. Fecundity cap = the most children one survivor can have. |
| **Heir** | duplicate their own setup | A survivor's second child: an exact, unmutated copy. Its first child mutates. |
| **Lineage** | — | All descendants of one founder. |

## Events over the long run

| Term | Meaning |
|---|---|
| **Extinction** | A generation with no survivor. |
| **Recolonisation** | After an extinction, founders populate the habitat again: fresh random ones, or the children of the chosen Evolies of a saved experiment. |
| **Bottleneck** | A generation where almost nobody survives (under 5 %) — the next population descends from very few. |
| **Flawless generation** | Nobody died, whatever the population size. |
| **Total adaptation** | A flawless generation at full carrying capacity: the goal state. |
| **Stasis** | A run of consecutive total-adaptation generations. |
| **Fixation** | An allele (or trait value) shared by the whole population. |
| **Genetic drift** | Change in allele frequencies by chance rather than selection; strongest in small populations. |

## Naming rules for new things

- Prefer the established biological term; if it would mislead, pick a plain word instead
  ("barrier", not a strained metaphor).
- **Fitness is not strength.** Never use "fitness" for vitality or speed.
- Compass words (west/east/north/south), never left/right/up/down: the habitat has a map, not a screen.
- One term, one meaning. "Run" is retired; it is a *generation*.

## Languages

The window is available in English, German, French, Spanish, Italian, Portuguese, Dutch, Swedish, Polish and Ukrainian.
The fixed German terms:

| English | German |
|---|---|
| habitat | Habitat (in the setup form: Lebensraum) |
| nursery | Kinderstube |
| refuge | Zuflucht |
| barrier | Barriere |
| impediment | Bremszone |
| tar pit | Teergrube |
| founders | Gründer |
| carrying capacity | Kapazität |
| vitality / aggression / community / erraticism | Vitalität / Aggression / Gemeinsinn / Sprunghaftigkeit |
| extinction | Aussterben |
| total adaptation | vollständige Anpassung |

All texts live in `crates/domain_i18n/i18n/`: one folder per area, one file per language
(`en.toml`, `de.toml`, `fr.toml`, ...) in each.
