# 09 — Achievements

Milestones the game recognises. Names come from evolutionary biology and deep time.
Implemented in `crates/domain_achievements/src/lib.rs`.

**Design rule:** every achievement is a pure function of recorded data (today: the
chronicle). No achievement depends on wall-clock time, on how the player clicked, or on
anything that cannot be re-derived from a saved experiment. That keeps them testable and
impossible to "miss" — loading an old chronicle awards everything it earned. (The date shown
beside an unlocked achievement is only a note of when the player got it; no rule reads it.)

## In the window [built]

- Achievements belong to the player, not to one experiment: whatever any experiment earns is
  added to one list (`achievements.revo` in the data folder) and stays there.
- Each one is stored with the local date and time it was unlocked.
- The chronicle is checked after every finished generation, during fast-forward as well, and
  when a saved experiment is loaded - so an old save awards everything it earned.
- Unlocking shows a **small window that slides in at the top**, names the achievement and
  what it took, and slides out after a few seconds. Several unlocked at once (after a
  fast-forward, or when a save is loaded) are shown one after the other, each a little
  shorter.
- The main menu has an **Achievements** screen: all of them in a fixed order, each a card
  with its badge. The unlocked ones show name, reason and the date and time they were
  unlocked, the others a padlock and their name only: what it takes to earn them stays
  hidden. A bar shows how many are unlocked.
- The date is written the way the language does it: `23.12.2026 18:04` in German,
  `23/12/2026 18:04` in English (UK). The pattern is itself a text of the translation files
  (`date_time` in `crates/domain_i18n/i18n/formats/en.toml`): `Y` year, `m` month, `d` day,
  `H` hour, `i` minute, `s` second.
- **Reset achievements** on that screen removes them all, after a question that has to be
  confirmed. It is offered only when something is unlocked.
- Names and reasons are translated (`crates/domain_i18n/i18n/achievements/en.toml` and
  `de.toml` beside it).

## Built

| Achievement | Earned when |
|---|---|
| **Abiogenesis** | The first generation is finished. |
| **First Refuge** | An Evoly reaches the refuge for the first time. |
| **Mass Extinction** | A generation ends with no survivor at all. |
| **Bottleneck** | Fewer than 5 % survive — but at least one does. |
| **Lazarus Taxon** | Total adaptation after an earlier bottleneck or extinction. |
| **Total Adaptation** | Every Evoly of a full-capacity generation reaches the refuge. |
| **Stasis** | Ten total-adaptation generations in a row. |
| **Punctuated Equilibrium** | Total adaptation within the first 25 generations. |
| **Century** | 100 generations simulated. |
| **Millennium** | 1 000 generations simulated. |
| **Deep Time** | 10 000 generations simulated. |
| **Hecatomb** | 100 000 Evolies have died. |

## Planned

### Scale and endurance

| Achievement | Earned when | Needs |
|---|---|---|
| **Eon** | 100 000 generations in one experiment. | — |
| **Megadeath** | 1 000 000 deaths in one experiment. | — |
| **Carrying Capacity** | The population first fills the habitat completely. | — |
| **Living Fossil** | 1 000 total-adaptation generations in a row. | — |
| **The Big Five** | Five extinctions in one experiment — and total adaptation afterwards. | — |

### Survival against the odds

| Achievement | Earned when | Needs |
|---|---|---|
| **Founder Effect** | A generation with exactly one survivor whose descendants later reach total adaptation. | — |
| **Dead Clade Walking** | Survive a bottleneck, then go extinct within 10 generations anyway. | — |
| **Red Queen** | 100 generations in a row with survival between 40 % and 60 % — running to stay in place. | — |
| **Error Catastrophe** | 500 generations without ever exceeding 10 % survival at a mutation rate above 0.5. | settings in chronicle |

### Efficiency

| Achievement | Earned when | Needs |
|---|---|---|
| **Occam's Razor** | Total adaptation on The Wall with only 2 loci. | settings in chronicle |
| **Frugal** | Total adaptation with fewer than 1 000 deaths. | — |
| **Mayfly** | Total adaptation with a lifespan of 10 s or less. | settings in chronicle |
| **Clean Sweep** | Total adaptation on every built-in habitat. | profile across experiments (M4) |

### Gene pool

| Achievement | Earned when | Needs |
|---|---|---|
| **Fixation** | A trait has the same value (within 1 %) across the whole population. | gene statistics (M4) |
| **Mitochondrial Eve** | All living Evolies descend from one single founder. | lineages (M4) |
| **Monoculture** | Diversity drops below 0.001 — everyone is effectively a clone. | gene statistics (M4) |
| **Vestigial** | Vigor falls below 0.05 on average: a trait with no use withers. | gene statistics (M4) |
| **Convergent Evolution** | Two experiments with different seeds reach total adaptation with nearly the same mean genome. | replicates (M5) |

### Predation and cooperation

| Achievement | Earned when | Needs |
|---|---|---|
| **Apex Predator** | One Evoly eats 10 others in a single lifespan — and survives the cull. | predation (M3) |
| **Cannibal Holocaust** | More Evolies eaten than perished in one generation. | predation (M3) |
| **Peaceable Kingdom** | Total adaptation with predation enabled and nobody eaten for 50 generations. | predation (M3) |
| **Kin Selection** | Mean altruism above 0.8 across the population. | predation + gene statistics |
| **Arms Race** | Mean vigor rises for 100 generations in a row. | predation + gene statistics |
| **Safety in Numbers** | A generation in which every attack was repelled by defenders. | predation (M3) |

### Curiosities

| Achievement | Earned when | Needs |
|---|---|---|
| **Sisyphus** | 1 000 generations without a single survivor. | — |
| **Butterfly Effect** | Run two experiments differing only in the seed by 1; their total-adaptation generation differs by more than 100. | replicates (M5) |
| **Déjà Vu** | Replay an experiment from its seed and get the identical chronicle. | saved settings (M4) |
| **Paradise Lost** | Reach total adaptation, then drop below 50 % survival after a habitat change. | changing habitats (M6) |

## Rules for adding one

1. Add the variant to `AchievementId` and to `AchievementId::ALL` — the serialized variant
   name is the save-file key, so **never rename an existing one**.
2. Add its unlock rule to the exhaustive `match` (the compiler insists).
3. Test both sides of its threshold.
4. Move its row from *Planned* to *Built* here.
