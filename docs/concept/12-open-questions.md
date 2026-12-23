# 12 — Open questions

Decisions not yet made. Each has a current default so work is never blocked; changing the
default later is a deliberate, recorded step. Ordered by how much the answer changes the game.

## Decided

Kept here so the reasoning is not lost; the rules themselves are in the files named.

| Question | Decision | Where |
|---|---|---|
| Names | The vocabulary of the glossary stands: generation, lifespan, habitat, nursery, refuge, cull, locus, vigor, aggression, altruism, chronicle. | [02](02-glossary.md) |
| Founders and capacity | 100 founders, and 100 is also the ceiling. Founders, capacity and growth (offspring per survivor) are chosen when an experiment is started. | [06](06-experiment-and-playback.md) |
| Extinction | Recolonise with fresh founders; the generation count starts again at 1 and an extinction counter goes up. | [05](05-selection-and-reproduction.md) |
| Languages | Everything in the window in English and German, switched in the main menu. | [06](06-experiment-and-playback.md) |
| Save versioning | Every file carries a format number and the game version maintained by release-please; other formats are refused. | [06](06-experiment-and-playback.md) |

## To be decided

### 1. Predation rules
The plan is in [13](13-predation-plan.md). Five decisions are listed at its end (kin, hunger,
meal size, torpor in the refuge, what the goal is once Evolies eat each other). They have to
be made before the first increment.

### 2. Crowding
The plan is in [14](14-crowding-plan.md). To decide: cell size, whether touching the refuge
edge counts, and whether crowding stays a variant or becomes the default.

### 3. What "100 % survivors" means for fast-forward
Fast-forward stops at **total adaptation**: every Evoly of a *full* population survived.
It does not stop when a population that is still growing back survives completely (4 of 4
after a bottleneck). **Current default:** full population only - the same definition the
goal uses. Alternative: stop at any generation without a death.

### 4. Is total adaptation the end?
**Current default:** no — it is recorded, fast-forward stops there, and the experiment can be
continued. Alternative: end the experiment there with a results screen.

### 5. Frozen at the top
After a flawless full-capacity generation every survivor gets exactly one child, its unmutated
heir — the gene pool stops changing until somebody dies again (which random birth places do
cause now and then). **Current default:** accept it; that *is* stasis.
Alternative: always reserve a small share of the next generation (say 2 %) for mutants, so
evolution never fully stops (the population would then hover at 98–100 %).

### 6. Command-line language
The window is translated; `--headless` output and `--help` are English only.
**Current default:** leave it - the output is also parsed by scripts.

### 7. Licence
The manifest says MIT, copied from the Bevy sibling project. Confirm or change; no LICENSE
file has been added yet and the repository is published.

## To be settled by experiment

### 8. Diagonal speed
Thrust is `(east − west, north − south)` without normalisation, so a full diagonal is about
1.41× as fast as a straight line. It slightly favours diagonal movers. Normalising needs a
square root (deterministic) — cheap to add, but changes every recorded seed's history, and
saves exist now. **Current default:** leave it.

### 9. Motor noise
Birth place is currently the only source of environmental variance. A small random wobble per
tick would make outcomes less clear-cut. **Current default:** none, until there is a reason.

### 10. Impediment strength
An impediment leaves 35 % of the pace. On The Mire that makes the detour clearly better; a
milder value would make "straight through" and "around" compete. One global value today.
Per-impediment strength would be a creator feature.

### 11. Unreachable habitats
The habitat creator accepts a refuge nobody can reach. **Current default:** allow it and let
the extinction counter tell the story. Alternative: a reachability check with a warning.

## Technical

### 12. Fast-forward on a worker thread
Fast-forward runs on the main thread, four generations per frame. Fine at 100 Evolies; at
2 000 the window will stutter. A worker thread owning the experiment and reporting progress
over a channel is the straightforward next step.

### 13. Migrating old saves
A save in another format is refused. Once a format change actually happens, decide whether to
write a migration or to keep refusing - and tie the PRNG golden-value test to the format
number, since changing the random stream invalidates every saved experiment.

### 14. Pointer input is not covered by automated tests
Menus, the setup form, the creator and the inspector are tested as pure state machines; the
thin Bevy systems that feed them clicks and drags are only checked by hand and by
screenshots. A scripted-input test harness would close that gap.

### 15. Windows verification
The code is platform-neutral, but nothing has been built on Windows yet. First Windows
checkout should run the full gate; any difference in the chronicle for the same seed is a
determinism bug and a blocker. Texts use the system's monospace font - check the umlauts there.

### 16. SHA-256 repository
The repository uses git's SHA-256 object format. Git itself and GitHub handle it; some
tooling may not yet (older git clients, some CI actions and release tooling). Verify
release-please against it before relying on automated releases.
