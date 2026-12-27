# 09 — Achievements

Milestones the game recognises. Names come from evolutionary biology and deep time.
Implemented in `crates/domain_achievements/src/lib.rs`.

**Design rule:** an achievement of an experiment is a pure function of its chronicle. It
does not depend on wall-clock time, on how the player clicked, or on anything that cannot be
re-derived from a saved experiment. That keeps them testable and impossible to "miss" —
loading an old chronicle awards everything it earned. (The date shown beside an unlocked
achievement is only a note of when the player got it; no rule reads it.)

**Achievements of the player [built]:** a few belong to the player rather than to one
experiment (marked *player* below). They are pure functions too, of a small record of the
player: how many custom habitats are saved, how many different experiments reached total
adaptation (`career.revo`, each experiment remembered by a fingerprint of its seed and
settings), and what is unlocked already. *Long-Term Experiment* is the one exception to the
rule on wall-clock time: the window adds up the frame time while the simulation runs,
watching or fast-forwarding; a pause, a menu or a dialog sets it back to zero. The engine's
capped frame time is used, so a sleeping computer adds nothing. The simulation never sees
the timer, so every seed keeps its history. Names, texts and badges:
[docs/design/achievements.md](../design/achievements.md).

## Proven reachable [built]

No achievement may be impossible. Each one signs a contract in two halves, and both are a
`match` over every achievement without a catch-all arm, so a new achievement does not
compile into the tests without them:

- **Under the rules** (`crates/domain_achievements/src/witness.rs`): the shortest history
  that earns it. The test holds it against the real rules - it earns the achievement, and
  the same history one step shorter does not.
- **In the simulation** (`crates/game_app/src/reachable.rs`): an experiment a player could
  set up, run generation by generation until it earns the achievement - the 100 000
  generations of *Eon* and the million deaths of *Megadeath* included (two Evolies that live
  a second; a thousand that all die within a second). For *Supereon* and *The Great Dying*
  the records of those two experiments are read ten times in a row - ten such experiments,
  simulated once - so the test takes seconds instead of most of a minute. The achievements of the player are covered
  by the first half alone.

## In the window [built]

- Achievements belong to the player, not to one experiment: whatever any experiment earns is
  added to one list (`achievements.revo` in the data folder) and stays there.
- Each one is stored with the local date and time it was unlocked.
- The chronicle is checked after every finished generation, during fast-forward as well, and
  when a saved experiment is loaded - so an old save awards everything it earned.
- Unlocking shows a **small window that slides in at the top** with **a sound of its own**
  (as loud as the effects level says), names the achievement and
  what it took, and slides out after a few seconds. Several unlocked at once (after a
  fast-forward, or when a save is loaded) are shown one after the other, each a little
  shorter.
- The main menu has an **Achievements** screen: all of them in a fixed order, each a card
  with its badge. The unlocked ones show name, reason and the date and time they were
  unlocked, the others a padlock and their name only: what it takes to earn them stays
  hidden. A bar shows how many are unlocked; the entry in the main menu shows the same
  count ("3/38"). Two more exist only where the game was started from a store that
  carries habitats (Steam): there the count is of 40, elsewhere they are neither shown
  nor counted, and the *Tree of Life* does not ask for them.
- The date is written the way the language does it: `23.12.2026 18:04` in German,
  `23/12/2026 18:04` in English (UK). The pattern is itself a text of the translation files
  (`date_time` in `crates/domain_i18n/i18n/formats/en.toml`): `Y` year, `m` month, `d` day,
  `H` hour, `i` minute, `s` second.
- **Reset achievements** on that screen removes them all, after a question that has to be
  confirmed. It is offered only when something is unlocked.
- Names and reasons are translated (`crates/domain_i18n/i18n/achievements/en.toml` and
  the files of the nine other languages beside it).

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
| **Eon** | 100 000 generations in one experiment. |
| **Supereon** | 1 000 000 generations in one experiment. |
| **Megadeath** | 1 000 000 deaths in one experiment. |
| **The Great Dying** | 10 000 000 deaths in one experiment. |
| **C-Value Paradox** | A survivor has 16 motor genes, in an experiment whose first survivors had fewer. |
| **Tar Pit** | In one generation tar pits kill more Evolies than the cull, and at least 20. |
| **Niche Construction** | *player:* a custom habitat is saved - one the player built, not one taken in from somebody else's file. |
| **Adaptive Radiation** | *player:* total adaptation in 10 different experiments. |
| **Cambrian Explosion** | *player:* total adaptation in 100 different experiments. |
| **Long-Term Experiment** | *player:* the simulation has run for one hour of real time without a pause. |
| **Open Plain**, **The Mire**, **The Wall**, **Chicane**, **The Island**, **The Maze**, **Tar Fields**, **The Gauntlet**, **The Labyrinth**, **The Warren**, **The Catacombs**, **The Minotaur** | *player:* that built-in habitat is mastered - total adaptation reached in it once, in any experiment. One achievement per built-in habitat; its badge shows the habitat. |
| **Extremophile** | *player:* a habitat of the level Deadly is mastered. |
| **Cosmopolitan** | *player:* every built-in habitat is mastered. |
| **Ontogeny** | *player:* the beginning is behind the player - every step of the opening is open, earned and not switched on ([15](15-the-game.md)). |
| **Tree of Life** | *player:* every other achievement this build can award is unlocked. Once unlocked it stays, also when an update adds achievements. |

Achievements of the player are checked while an experiment is on screen; one earned during a
fast-forward is announced when it ends.

## Planned

### Scale and endurance

| Achievement | Earned when | Needs |
|---|---|---|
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
| **Convergent Evolution** | Two experiments with different seeds reach total adaptation with nearly the same mean genome. | replicates (M5) |

### The player

| Achievement | Earned when | Needs |
|---|---|---|
| **Panspermia** [built, only at a store] | The player has shared a habitat in the Steam Workshop: one of their own habitats carries a Workshop item. | the Steam integration: an optional online extra, see the [vision](01-vision.md) |
| **Invasive Species** [built, only at a store] | The player has mastered a habitat somebody else built. | the same |

### Predation and cooperation

| Achievement | Earned when | Needs |
|---|---|---|
| **Apex Predator** | One Evoly kills 10 others in a single lifespan — and survives the cull. | kills in the chronicle (M3) |
| **Red in Tooth and Claw** | More Evolies killed by others than perished in one generation. | planned M3; the counts exist |
| **Peaceable Kingdom** | Total adaptation where aggression counts, and nobody killed for 50 generations. | planned M3; the counts exist |
| **Kin Selection** | Mean community above 0.8 across the population. | gene statistics (M4) |
| **Arms Race** | Mean vitality rises for 100 generations in a row. | gene statistics (M4) |
| **Safety in Numbers** | A generation in which every attack was repelled by defenders. | attacks and helpers counted (M3) |

### Curiosities

| Achievement | Earned when | Needs |
|---|---|---|
| **Sisyphus** | 1 000 generations without a single survivor. | — |
| **Butterfly Effect** | Run two experiments differing only in the seed by 1; their total-adaptation generation differs by more than 100. | replicates (M5) |
| **Déjà Vu** | Replay an experiment from its seed and get the identical chronicle. | saved settings (M4) |
| **Paradise Lost** | Reach total adaptation, then drop below 50 % survival after a habitat change. | changing habitats (M6) |

## Rules for adding one

1. Add the variant to `AchievementId` and to `AchievementId::ALL`. `achievements.revo` and the saves are
   binary and store the *position* of a variant: **append new variants at the end** and never
   reorder or remove one. The order on the screen comes from `ALL` and is free.
2. Add its unlock rule to the exhaustive `match` (the compiler insists); an achievement of
   the player gets its rule in `earned_by_player` instead.
3. Test both sides of its threshold.
4. Move its row from *Planned* to *Built* here.
