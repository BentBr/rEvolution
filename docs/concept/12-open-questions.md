# 12 — Open questions

Decisions not yet made. Each has a current default so work is never blocked; changing the
default later is a deliberate, recorded step. Ordered by how much the answer changes the game.

## Decided

Kept here so the reasoning is not lost; the rules themselves are in the files named.

| Question | Decision | Where |
|---|---|---|
| Names | The vocabulary of the glossary stands: generation, lifespan, habitat, nursery, refuge, cull, locus, vitality, aggression, community, erraticism, chronicle. | [02](02-glossary.md) |
| Founders and capacity | 100 founders, and 100 is also the ceiling. Founders, capacity and growth (offspring per survivor) are chosen when an experiment is started. | [06](06-experiment-and-playback.md) |
| Extinction | Recolonise with fresh founders - or, where the experiment has chosen founders, with their children; the generation count starts again at 1 and an extinction counter goes up. | [05](05-selection-and-reproduction.md), [15](15-the-game.md) |
| Languages | Everything in the window in ten languages, chosen from a list in the settings. | [06](06-experiment-and-playback.md) |
| Licence | Business Source License 1.1: free for personal, non-commercial use; each release becomes Apache 2.0 four years later. Everything used is credited in `CREDITS.md` and in the game. | `LICENSE` |
| Delivery | One file: pictures and fonts are compiled into the binary (decided 2026-12-23). | `crates/game_app/src/main.rs` |
| Save versioning | Every file carries a format number and the game version maintained by release-please; other formats are refused. | [06](06-experiment-and-playback.md) |
| What vitality costs | Energy: the vital are faster and stronger and burn their energy sooner; without energy an Evoly cannot move. | [04](04-generation.md) |
| Aggression | Its own gene, with its own weight; not derived from vitality. | [03](03-evoly.md) |
| What erraticism does | It limits how sharply the course turns between motor genes, and it scales the mutation step of the children. | [03](03-evoly.md), [05](05-selection-and-reproduction.md) |
| Killing | On by default (every trait counts 100 %); off where aggression counts 0 %. The refuge is safe, and so is the first second of a lifespan. An attack is the outcome of contact time, not of a random draw. | [04](04-generation.md) |
| Meal and exhaustion | A kill gives a fixed 0.4 energy, whatever the victim had. An Evoly without energy that lies in the refuge is a survivor. | [04](04-generation.md) |
| Kin (2026-12-26) | An Evoly never attacks one born of the same parent. Founders have no parent and no kin. [built]; the measurements are in 13. | [13](13-predation-plan.md) |
| Hunger (2026-12-26) | Hunger is to be built so that vitality and aggression do not simply end at the top after some generations, and so that holding together is a way to survive of its own. The mechanism is to be found by experiment. [planned M3] | [13](13-predation-plan.md) |
| Crowding (2026-12-26) | Dropped for now: it costs performance on every core and adds nothing to the game. The plan stays on file. | [14](14-crowding-plan.md) |
| Preserving a population (2026-12-26) | A switch during an experiment: while it is on, nobody mutates and every generation starts identically, so a total adaptation once reached repeats; switched off ("back to nature"), mutation and random placement go on as before. With a tooltip. [built] | [15](15-the-game.md) |

## To be decided

### 0. The game (M7)

Decided on 2026-12-26: mastered means total adaptation, the temperament is a step of the
opening, and the Evoly has ten forms, a new one every ten motor genes. Lifespan and ancestry
appear with step 6. After an extinction the game asks what to do only from the tenth
extinction of an experiment on, and only if a save exists. Players who already have
achievements find open what they have earned; three new habitats came first; the Chicane
has a proven route. All of it is written down in
[15 — From simulator to game](15-the-game.md). Nothing about the game is open right now.

### 1. Predation: the goal
Decided on 2026-12-26: siblings are spared, hunger comes, crowding is dropped, and a
population can be preserved (table above). Still open: what the goal is once Evolies kill
each other - **current default:** total adaptation stays the goal.

### 3. What "100 % survivors" means for fast-forward
Fast-forward stops at **total adaptation**: every Evoly of a *full* population survived.
It does not stop when a population that is still growing back survives completely (4 of 4
after a bottleneck). **Current default:** full population only - the same definition the
goal uses. Alternative: stop at any generation without a death.

### 4. Is total adaptation the end?
**Current default:** no — it is recorded, fast-forward stops there, and the experiment can be
continued. Alternative: end the experiment there with a results screen.

### 5. Frozen at the top
Decided and built (2026-12-23): a survivor's first child mutates, its heir comes second, so
a full habitat still gets new genomes. See [05](05-selection-and-reproduction.md), also for
what it costs on Chicane.

### 6. Command-line language
The window is translated; `--headless` output and `--help` are English only.
**Current default:** leave it - the output is also parsed by scripts.

### 7. Packaging
The game is one file (see Decided). `scripts/bundle-macos.sh` builds an unsigned macOS
application bundle with the icon. Still open: signing for macOS, a zip or an installer for
Windows. **Current default:** nothing else is packaged; the binary is run as it is built.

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
Decided and built (2026-12-23): fast-forward runs on its own thread, and a generation uses
several cores. See [06](06-experiment-and-playback.md).

### 13. Migrating old saves
A save in another format is refused, and removed when the game starts
([06](06-experiment-and-playback.md)); so far every format change was handled that way.
Still to decide: whether to write migrations instead [planned M4] - and to tie the PRNG
golden-value test to the format number, since changing the random stream invalidates
every saved experiment.

### 14. Pointer input is not covered by automated tests
Menus, the setup form, the creator and the inspector are tested as pure state machines; the
thin Bevy systems that feed them clicks and drags are only checked by hand and by
screenshots. A scripted-input test harness would close that gap.

### 15. Windows verification
The code is platform-neutral, and CI runs the full gate on Windows for every push to
`main` (`.github/workflows/ci.yml`). Any difference in the chronicle for the same seed is a
determinism bug and a blocker. Texts use the fonts compiled into the game - check the umlauts there.

### 16. SHA-256 repository
The repository uses git's SHA-256 object format. Git itself and GitHub handle it; some
tooling may not yet (older git clients, some CI actions and release tooling). Verify
release-please against it before relying on automated releases.
