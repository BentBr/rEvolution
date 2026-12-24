# 12 — Open questions

Decisions not yet made. Each has a current default so work is never blocked; changing the
default later is a deliberate, recorded step. Ordered by how much the answer changes the game.

## Decided

Kept here so the reasoning is not lost; the rules themselves are in the files named.

| Question | Decision | Where |
|---|---|---|
| Names | The vocabulary of the glossary stands: generation, lifespan, habitat, nursery, refuge, cull, locus, vitality, aggression, community, erraticism, chronicle. | [02](02-glossary.md) |
| Founders and capacity | 100 founders, and 100 is also the ceiling. Founders, capacity and growth (offspring per survivor) are chosen when an experiment is started. | [06](06-experiment-and-playback.md) |
| Extinction | Recolonise with fresh founders; the generation count starts again at 1 and an extinction counter goes up. | [05](05-selection-and-reproduction.md) |
| Languages | Everything in the window in ten languages, chosen from a list in the settings. | [06](06-experiment-and-playback.md) |
| Licence | Business Source License 1.1: free for personal, non-commercial use; each release becomes Apache 2.0 four years later. Everything used is credited in `CREDITS.md` and in the game. | `LICENSE` |
| Delivery | One file: pictures and fonts are compiled into the binary (decided 2026-12-23). | `crates/game_app/src/main.rs` |
| Save versioning | Every file carries a format number and the game version maintained by release-please; other formats are refused. | [06](06-experiment-and-playback.md) |
| What vitality costs | Energy: the vital are faster and stronger and burn their energy sooner; without energy an Evoly cannot move. | [04](04-generation.md) |
| Aggression | Its own gene, with its own weight; not derived from vitality. | [03](03-evoly.md) |
| What erraticism does | It limits how sharply the course turns between motor genes, and it scales the mutation step of the children. | [03](03-evoly.md), [05](05-selection-and-reproduction.md) |
| Killing | On by default (every trait counts 100 %); off where aggression counts 0 %. The refuge is safe, and so is the first second of a lifespan. An attack is the outcome of contact time, not of a random draw. | [04](04-generation.md) |
| Meal and exhaustion | A kill gives a fixed 0.4 energy, whatever the victim had. An Evoly without energy that lies in the refuge is a survivor. | [04](04-generation.md) |

## To be decided

### 1. Predation: what is left
Attacks are built ([04](04-generation.md)). Still open, from the end of
[13](13-predation-plan.md): kin (should Evolies spare their relatives?), hunger (should the
urge rise as energy falls?), and what the goal is once Evolies kill each other. Also open:
the measurements show vitality rising to the top in every habitat because its energy cost
rarely binds - should the cost be raised, or left as a finding? **Current default:** no kin
recognition, no hunger, total adaptation stays the goal, the constants stay.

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
Decided and built (2026-12-23): a survivor's first child mutates, its heir comes second, so
a full habitat still gets new genomes. See [05](05-selection-and-reproduction.md), also for
what it costs on Chicane.

### 6. Command-line language
The window is translated; `--headless` output and `--help` are English only.
**Current default:** leave it - the output is also parsed by scripts.

### 7. Packaging
The game is one file (see Decided). Still open: an app bundle and signing for macOS, a zip
or an installer for Windows. **Current default:** nothing is packaged; the binary is run
as it is built.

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
determinism bug and a blocker. Texts use the fonts compiled into the game - check the umlauts there.

### 16. SHA-256 repository
The repository uses git's SHA-256 object format. Git itself and GitHub handle it; some
tooling may not yet (older git clients, some CI actions and release tooling). Verify
release-please against it before relying on automated releases.
