# 12 — Open questions

Decisions not yet made. Each has a current default so work is never blocked; changing the
default later is a deliberate, recorded step. Ordered by how much the answer changes the game.

## To be decided

### 1. Names
The vocabulary in [02](02-glossary.md) is a proposal: *generation* (not run), *lifespan*,
*habitat*, *nursery*, *refuge*, *cull*, *locus count*, *drive*, *span*, *vigor*, *aggression*,
*altruism*, *chronicle*. Alternatives considered:

| Current | Alternatives |
|---|---|
| nursery | cradle, spawning ground, origin |
| refuge | refugium, sanctuary, haven |
| cull | cataclysm, reckoning, selection event |
| vigor | robustness, might, mass |
| altruism | cooperation, kinship |
| locus count | genome length, degrees of freedom |
| chronicle | fossil record, annals |

Renaming is cheap now and expensive after M2. **Current default: as in the glossary.**

### 2. Founders 100, capacity 1000 — and growth in between
The brief says both "duplicate to the limit of 100" and "1000 max, maybe configurable".
**Current default:** 100 founders, carrying capacity 1000, both configurable, and a fecundity
cap of 4 so the population *grows* to capacity over several generations rather than jumping.
Simpler alternative: no cap — one survivor refills the whole habitat at once.

### 3. What happens on extinction
**Current default:** recolonise with fresh random founders and keep going (so long unattended
runs never stop). Alternative: the experiment ends. A softer alternative — "if nobody reaches
the refuge, the closest few survive" — was rejected as a default because it contradicts the
stated rule that everyone outside the refuge dies, and quietly turns binary survival into a
distance score.

### 4. Is total adaptation the end?
**Current default:** no — it is recorded and celebrated, the experiment continues until the
player stops it. Alternative: end the experiment there with a results screen.

### 5. Frozen at the top
After a flawless full-capacity generation every survivor gets exactly one child, its unmutated
heir — the gene pool stops changing until somebody dies again (which random birth places do
cause now and then). **Current default:** accept it; that *is* stasis.
Alternative: always reserve a small share of the next generation (say 2 %) for mutants, so
evolution never fully stops (the population would then hover at 98–100 %).

### 6. Licence
The manifest says MIT, copied from the Bevy sibling project. Confirm or change before the
repository is published; no LICENSE file has been added yet.

## To be settled by experiment

### 7. Predation rules (M3)
The attack/defence/energy rules in [04](04-generation.md) are a hypothesis. Unknowns: does
aggression ever pay, or does it just add deaths? Does altruism survive, given that defenders
pay and free-riders do not? The rules will need several rounds of tuning against real runs.

### 8. Diagonal speed
Thrust is `(east − west, north − south)` without normalisation, so a full diagonal is about
1.41× as fast as a straight line. It slightly favours diagonal movers. Normalising needs a
square root (deterministic) — cheap to add, but changes every recorded seed's history.
**Current default:** leave it; decide before M2 ships, since afterwards saved seeds matter.

### 9. Motor noise
Birth place is currently the only source of environmental variance. A small random wobble per
tick would make outcomes less clear-cut. **Current default:** none, until there is a reason.

### 10. Should the chronicle know the settings?
Several planned achievements ("with only 2 loci") need the experiment settings next to the
chronicle. Straightforward to add in M4 with the save-format work; noted here so the format
is versioned from the first public build.

## Technical

### 11. Background fast-forward design (M2)
Worker thread owning a clone of the experiment and sending progress over a channel is the
straightforward design. Open: whether watching and fast-forwarding may overlap, or the view
simply freezes while the worker runs (simpler; recommended).

### 12. Save-format versioning
The save file has no version field yet. Add one before any save is expected to survive an
update — and tie the PRNG golden-value test to it, since changing the random stream
invalidates every seed.

### 13. Windows verification
The code is platform-neutral, but nothing has been built on Windows yet. First Windows
checkout should run the full gate; any difference in the chronicle for the same seed is a
determinism bug and a blocker.
