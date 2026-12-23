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

## The lab ✅ done (most of the former M2, parts of M1 and M5)

*Goal: set up an experiment, run it, save it and understand it without the command line.*

- Main menu, pause menu, English and German with a language switch.
- Setup screen with every setting; founders and capacity default to 100.
- Save under a name, load from a list; files carry format and game version.
- Fast-forward in the window (key 6): counters only, stops at total adaptation.
- Click an Evoly: its state, current action and whole genome.
- Overall state: average and range of every trait, for the population and for the survivors.
- Counters: best result so far, extinctions, generation count restarting per lineage.
- Impediments (slow zones) and a fourth habitat, The Mire.
- Habitat creator: draw, move and erase zones, barriers and impediments; save, load, change.
- Achievements screen: unlocked ones named, the rest hidden; kept across experiments.
- Workspace now 14 crates (`domain_census`, `domain_i18n` added).

## M1 — Make it readable

*Goal: someone who has never seen it understands what is happening within a minute.*

- Evolies with a facing direction; colour by state (roaming / sheltered / perished at the cull).
- A short pause at the cull showing who lived and who died, before the next birth.
- HUD layout: the overview panel covers part of the nursery; give it its own area.
- Survival sparkline of the last 100 generations.
- The inspected Evoly's motor programme as a path preview.
- Achievement toast listing everything unlocked at once (today the first one is named).

## M2 — Long runs

- Fast-forward by a fixed amount: next 100 / 1 000 / 10 000 generations, with progress.
- A worker thread, so large populations do not stutter the window.
- Restart with the same seed; restart with a new seed.
- Autosave.

## M3 — Predation and cooperation

*Goal: aggression, vigor and altruism matter — and it is not obvious which wins.*

- Predation as planned in [13](13-predation-plan.md): energy, contact, attack and defence;
  `eaten` becomes real.
- Crowding as planned in [14](14-crowding-plan.md): every Evoly takes up space, as a setting.
  Its occupancy grid is built first; predation reuses it for contacts.
- Tuning by experiment until at least two distinct strategies are viable on some habitat.
- Predation achievements.

This is the riskiest milestone: the rules are a design hypothesis. Budget time to change them.

## M4 — The grand scheme

*Goal: after 10 000 generations, one screen tells the story.*

- Gene-pool statistics per generation (allele means, diversity, lineages alive, mean arrival).
- Ancestry: ids, parents, founder lineage; colour by lineage.
- The grand-scheme screen: survival curve, population curve, allele river, event timeline.
- Death map.
- Personal bests per habitat; migration of old save formats.
- Gene-pool achievements.

## M5 — Depth

- Habitats: The Island, The Maze, The Gauntlet. Habitat ladder with unlocking.
- Replicates: N seeds in parallel, distributions instead of anecdotes.
- Investigations (guided research goals) with finish lines.
- "End on extinction" mode.
- Creator: free-standing shapes, per-impediment strength, a reachability check.

## M6 — Open-ended evolution

- Structural mutation: gene duplication and deletion; locus count becomes a ceiling.
- Changing habitats: the world shifts every N generations.
- Sexual reproduction with crossover [if it earns its complexity].

## Cross-cutting, any time

- **CI** on macOS + Windows running `scripts/gate.sh` — recommended now that the repository
  has a remote. Today the Windows build is only checked by hand. The release-please
  workflow belongs to the same step (its config is already in the repository).
- **Localisation** of the command-line output, if wanted.
- **Sound** — optional, late.

## Order rationale

The lab came first because predation needs long runs, settings and saved experiments to be
judged at all. M1 and M2 are polish on what exists and can be interleaved with M3. M4 after M3:
the statistics should already include deaths by cause. M5/M6 are where the game becomes deep
rather than complete.
