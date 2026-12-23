---
name: project-concepts
description: Start here for any work on rEvolution. The game in one page - what an Evoly, generation, habitat, refuge, cull, genome, locus, allele and experiment are, how one generation and the reproduction step work, which crate owns what, and where the full concept lives. Use before designing a feature, naming anything, or when a term in the code is unclear.
---

# rEvolution in one page

An evolution simulator. A population of **Evolies** is born in the **nursery** of a
**habitat**, each acts out its inherited **genome** for a fixed **lifespan**, then comes the
**cull**: everyone inside the **refuge** survives, everyone else dies. Survivors reproduce
with small **mutations**. Repeat for thousands of **generations** and watch a random crowd
become one that all gets home. The full design is in `docs/concept/README.md`.

## Vocabulary (use these words, in code, UI and docs)

| Say | Not | Meaning |
|---|---|---|
| generation | run, round | one lifespan of one population |
| experiment | simulation, game | consecutive generations from one seed + settings |
| habitat / nursery / refuge / barrier | map / start zone / finish zone / obstacle | the world |
| impediment | slow zone, swamp | ground that can be crossed, but slowly |
| tar pit | damage zone, trap | an impediment that also kills: 2 seconds of a life in tar and the Evoly is **mired** |
| lineage | — | the generations since the last extinction; its count restarts at 1 |
| census | stats, overall state | average and range of every trait in a group |
| cull | timeout | end of lifespan: outside the refuge = dead |
| genome / gene / locus / allele | skill set / skill / slot / value | heredity; alleles are `0..=1` |
| locus count | degrees of freedom | motor genes per genome |
| vigor / aggression / altruism | strength / aggressiveness / cooperativeness | temperament traits |
| perished / eaten / mired | died | cause of death: outside the refuge at the cull / by another Evoly / in a tar pit |
| fitness | (never for strength) | reproductive success; among survivors, earlier arrival |
| total adaptation | win | a full-capacity generation with zero deaths |
| west/east/north/south | left/right/up/down | directions |

Full glossary with reasons: `docs/concept/02-glossary.md`.

## The three rules everything else follows from

1. **Evolution is the only mechanism.** No hidden fitness score, no steering mutations toward
   the goal, no "closest ones survive". Survival is binary. Faking it is the project's main
   anti-goal (`docs/concept/01-vision.md`).
2. **Reproducible.** Same seed + settings = bit-identical history, on macOS and Windows, in
   the window at any speed and headless. So: tick-driven time, one seeded random stream, no
   platform math functions, no wall clock in domain code.
3. **Domain is pure, the engine is a shell.** All rules live in `domain_*` crates that know
   nothing of Bevy. `game_app` only shows and controls.

## Where things live

| Crate | Owns | Skill |
|---|---|---|
| `domain_math` | Vec2, Rect, int/float door | `crate-domain-math` |
| `domain_prng` | the seeded random stream | `crate-domain-prng` |
| `domain_genetics` | alleles, genes, genome, mutation | `crate-domain-genetics` |
| `domain_habitat` | world geometry, movement, presets | `crate-domain-habitat` |
| `domain_simulation` | one generation, the tick, the cull | `crate-domain-simulation` |
| `domain_selection` | survivors -> next population | `crate-domain-selection` |
| `domain_chronicle` | records and measurements | `crate-domain-chronicle` |
| `domain_achievements` | milestones | `crate-domain-achievements` |
| `domain_census` | average and range of traits in a group | `crate-domain-census` |
| `domain_ancestry` | where an Evoly comes from: note, family tree | `crate-domain-ancestry` |
| `domain_i18n` | every text, in ten languages | `crate-domain-i18n` |
| `domain_experiment` | settings, the generation loop | `crate-domain-experiment` |
| `infra_persistence` | versioned saves, habitats, settings | `crate-infra-persistence` |
| `game_app` | Bevy window, menus, HUD, creator, CLI, headless | `crate-game-app` |
| `arch_tests` | repository rules as tests | `crate-arch-tests` |

A genuinely new function of the game gets a **new crate** (plus its rule in
`crates/arch_tests/src/rules.rs` and its own skill), not a new module in an existing one.

## What exists today vs. planned

Built: genome, mutation, four habitats with impediments, tar pits (in custom habitats), a
habitat creator, menus in ten languages, setup screen, named versioned saves,
fast-forward on a worker thread (key 6 to the next total adaptation, key 7 a number of
generations), Evoly inspector, census, the survival chart, settings, 23 achievements shown in
the window (some belong to the player, not to one experiment), the app icon.
Foundation (roadmap M0): movement, cull, fair-share reproduction
with heirs, recolonisation, chronicle, window with speeds 1x-100x, headless
CLI. **Not built:** predation/energy (so aggression and altruism have no effect yet, and
`eaten` is always 0) and crowding - both planned in `docs/concept/13-predation-plan.md` and
`docs/concept/14-crowding-plan.md`. **Planned as an optional extra:** a Steam release with
achievements and the Workshop for sharing habitats and saved experiments; the game never
needs a connection (`docs/concept/01-vision.md`).
Status of every rule: `[built]` / `[planned Mn]` / `[open]` markers in the concept files;
order of work: `docs/concept/11-roadmap.md`; undecided: `docs/concept/12-open-questions.md`.

## Before you design something

- Check the concept file for the area - much is already decided, with reasons.
- If your change contradicts a concept file, change the concept file in the same commit.
- If it touches an `[open]` item, it has to be decided first: ask, do not pick silently.
