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
- Fair-share reproduction with heirs and a fecundity cap; recolonisation after extinction.
- Chronicle with the headline measurements; 12 achievements.
- Window: habitat, Evolies, HUD, speeds 1×–20×, pause. Headless CLI with save file.
- **Proven:** populations adapt on all three habitats with the rules as designed.

Not in M0: predation, energy, background fast-forward, any menu or chart.

## M1 — Make it readable

*Goal: someone who has never seen it understands what is happening within a minute.*

- Evolies with a facing direction; colour by state (roaming / sheltered / perished at the cull).
- A short pause at the cull showing who lived and who died, before the next birth.
- HUD laid out properly (it currently overlaps the nursery): generation, time bar, population,
  in refuge, last result, the two headline numbers.
- Survival sparkline of the last 100 generations.
- Click an Evoly → its genome as bars, its motor programme as a path preview.
- Achievement toast when one unlocks.

## M2 — The lab

*Goal: set up an experiment and fast-forward it without touching the command line.*

- Setup screen: every setting from [06](06-experiment-and-playback.md), with defaults and a
  seed field.
- **Background fast-forward**: next 100 / 1 000 / 10 000 / custom generations on a worker
  thread, showing the generation being calculated and the latest survivor count, with progress,
  estimate and cancel.
- Restart with the same seed; restart with a new seed.
- Save file written automatically; achievements persist across sessions.

## M3 — Predation and cooperation

*Goal: aggression, vigor and altruism matter — and it is not obvious which wins.*

- Energy: spent by moving and fighting, refilled by eating; torpor at zero.
- Contact detection with a spatial grid.
- Attack / defence resolution as designed in [04](04-generation.md); `eaten` becomes real.
- Tuning by experiment until at least two distinct strategies are viable on some habitat.
- Predation achievements.

This is the riskiest milestone: the rules are a design hypothesis. Budget time to change them.

## M4 — The grand scheme

*Goal: after 10 000 generations, one screen tells the story.*

- Gene-pool statistics per generation (allele means, diversity, lineages alive, mean arrival).
- Ancestry: ids, parents, founder lineage; colour by lineage.
- The grand-scheme screen: survival curve, population curve, allele river, event timeline.
- Death map.
- Resume an experiment from disk; list of past experiments; personal bests per habitat.
- Gene-pool achievements.

## M5 — Depth

- Habitats: The Island, The Maze, The Gauntlet. Habitat ladder with unlocking.
- Replicates: N seeds in parallel, distributions instead of anecdotes.
- Investigations (guided research goals) with finish lines.
- "End on extinction" mode.
- Habitat editor [stretch].

## M6 — Open-ended evolution

- Structural mutation: gene duplication and deletion; locus count becomes a ceiling.
- Changing habitats: the world shifts every N generations.
- Sexual reproduction with crossover [if it earns its complexity].

## Cross-cutting, any time

- **CI** on macOS + Windows running `scripts/gate.sh` — recommended as soon as the repository
  has a remote. Today the Windows build is only checked by hand.
- **Localisation** (German + English) before any real amount of UI text exists; the sibling
  project's compile-checked message keys are the pattern to copy.
- **Sound** — optional, late.

## Order rationale

M1 before M2: a lab is pointless if you cannot read what it shows. M2 before M3: predation
needs long runs to judge, so the fast-forward and settings UI must exist first. M4 after M3:
the statistics should already include deaths by cause. M5/M6 are where the game becomes deep
rather than complete.
