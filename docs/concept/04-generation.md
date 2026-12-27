# 04 — A generation

What happens between birth and cull. Implemented in `crates/domain_simulation/src/lib.rs`,
`crates/domain_simulation/src/evoly.rs` (one Evoly's tick),
`crates/domain_simulation/src/fight.rs` (attacks) and `crates/domain_habitat/src/lib.rs`.

## Time [built]

The simulation advances in fixed **ticks**: 30 per simulated second. A lifespan of 20 s is
600 ticks. Ticks, never the wall clock, drive everything — that is what makes 1× playback,
20× playback and the windowless fast-forward produce the same history.

## Space [built]

A habitat is 1600 × 900 units; `+x` is east, `+y` is north. It consists of:

- **bounds** — the outer edge; nothing leaves it,
- **nursery** — a rectangle where Evolies are born,
- **refuge** — a rectangle that survives the cull,
- **barriers** — solid rectangles,
- **impediments** — rectangles that can be crossed, but slowly: inside one an Evoly keeps
  35 % of its pace. Going around can be faster than going through.
- **tar pits** — impediments that also kill. They slow exactly like an impediment, and an
  Evoly that has spent **2 seconds of its life** inside tar pits (60 ticks, added up over
  all visits and all pits) dies on the spot: it is **mired**. Vitality scales that time like
  the pace: 1 second for the least vital, 3 for the most, where vitality counts fully. A mired Evoly stays where it
  died and does not count as a survivor, even if the tar lies inside the refuge. This is a
  plain rule of the habitat that every Evoly meets alike - no score, no closeness. Of
  the built-in habitats Tar Fields and The Gauntlet have tar pits; in the habitat creator
  they are drawn like any piece.

### Built-in habitats

| Habitat | Layout | What it takes |
|---|---|---|
| **Open Plain** | No barriers. | Any net eastward drift. One motor gene is enough. |
| **The Mire** | A wide impediment across the middle, clear only along the south edge. | Straight through works but is slow; a detour south is quick. |
| **The Wall** | One wall across the middle, open only in the south. | A detour: south, then east. Two effective motor genes. |
| **Chicane** | Two staggered walls: gap in the north, then gap in the south. | A weave. Three or more effective motor genes. |

These are the four starter habitats; the eight that follow them, with their levels, are in
[15 — From simulator to game](15-the-game.md).

In all four the refuge reaches the east edge, so an Evoly that keeps running east ends up
inside it. A **free-standing refuge** — where you must *stop* in time or run
out the far side — is a deliberate later difficulty step: The Island [built].

## One tick, per Evoly [built]

1. **Phase** = current tick ÷ lifespan ticks (0 at birth, 1 at the cull).
2. **Express**: look up the motor gene active at this phase. The thrust is the **course**
   that gene leaves the Evoly with: as far towards what the gene says as its erraticism lets
   it turn ([03](03-evoly.md)). An Evoly without energy, or dazed after a repelled attack,
   has no thrust.
3. **Pace** = stride × (1 + weight × (vitality − 0.5)), with the weight vitality has in the
   experiment: 0.5 to 1.5 strides at full weight, one stride for everybody at none. Stride is
   6 units per tick × the experiment's top speed (25–400 %, standard 100 %). In an impediment
   35 % of the pace is left. Inside the refuge the pace is multiplied by what the experiment
   leaves of it there (standard: all of it).
4. **Energy**: the tick's effort is paid for - see below.
5. **Move** by `thrust × pace`, **sliding** along anything in the way: try the full step;
   if blocked, try the east–west part alone; then the north–south part alone; else stay.
6. **Tar**: inside a tar pit → one more tick in tar; with the 60th (scaled by vitality like
   the pace: the 30th to the 90th) the Evoly is mired: it stops for good and is dead at the
   cull wherever it lies.
7. **Shelter check**: inside the refuge → keep (or set) `arrival_tick`; outside → clear it.

When every Evoly has lived the tick, the **attacks** of that tick are settled - see below.

Evolies do not collide with each other; many can share a spot. (Contact matters only for
attacks.)

The longest step - 36 units on one axis: the most vital Evoly at the highest top speed - is
deliberately smaller than the thinnest barrier (40 units), so nobody tunnels through a wall
in a single step. A habitat test enforces the barrier thickness.

## Custom habitats [built]

The **habitat creator** (main menu) edits a habitat with the mouse: pick a tool, then drag on
the canvas.

| Tool | Drag does |
|---|---|
| Nursery, Refuge | draws the zone; the previous one is replaced |
| Barrier, Impediment, Tar pit | adds one |
| Move | drags the piece under the pointer; it stops at the habitat edge |
| Erase | a click removes a barrier, impediment or tar pit |

**Load habitat** puts a habitat on the canvas to be changed: any saved one, or a built-in
one as a starting point. A saved habitat is saved again under its own name, which replaces
it. Built-in habitats cannot be overwritten: their names (in either language) are refused,
so a changed built-in habitat needs a name of its own. **Reset** empties the drawing; the
name stays, and the step can be undone.

The creator has three panels and the canvas between them: a top bar (back, the habitat's name
and whether it has unsaved changes, load, share, delete, save), a rail of tools at the west
(drawing tools, then move and erase, undo and redo, reset) and a bar at the bottom that says
what the chosen tool does and whether the habitat can be used. The tool in use is light, not
amber. Every finished action can be **undone and redone** (Ctrl/Cmd+Z, Shift+Ctrl/Cmd+Z);
loading another habitat forgets the steps.

Leaving a drawing with unsaved changes - back, loading another, or a dropped habitat that
wants the canvas - asks first: keep editing, go on without saving, or save and go on. A
drawing with a flaw cannot be saved from there. "Save and go on" goes on only once the
drawing is on disk: if it cannot be saved, the player is still at it and is told why. A
drawing is called by a new name only once it is saved under it.

**Delete** removes one of the player's own habitats for good, after a question that names
it and shows its picture - from the creator's top bar or from its card in the list. Saved
experiments in that habitat keep working: a save holds its habitat. Built-in habitats
cannot be deleted.

A habitat can be saved under a name once it is valid, and is then offered in the experiment
setup next to the built-in ones. Valid means:

- nursery and refuge lie inside the habitat, are at least 40 wide and high, and do not overlap;
- no barrier covers the centre of the nursery or the refuge;
- every barrier is at least 40 thick (the stride is 6, so nothing tunnels through).

The creator does **not** check that the refuge can be reached at all. A sealed-off refuge is
a legal habitat in which every generation goes extinct - a finding, not an error.

## Energy [built]

Every Evoly starts a lifespan with energy 1.0 and never has more. Each tick changes it by

`weight × (effort × factor² × 0.6 − (1 − effort) × 0.5) ÷ lifespan ticks`

where *effort* is the larger of its two thrusts (0 to 1), *factor* is what vitality does to
its pace (0.5 to 1.5) and *weight* is the weight of vitality. In words:

- A whole lifespan at full thrust burns 0.6 for an Evoly of middling vitality, 0.15 for the
  least vital and 1.35 for the most: the most vital lasts about three quarters of a lifespan
  at full thrust.
- Holding back gives energy back, in proportion to the unused thrust: up to 0.5 per lifespan
  for an Evoly that stands still.
- At 0 the Evoly cannot move any more, and because it cannot move it does not recover
  either. It is not dead: if it lies in the refuge at the cull, it survives.
- A kill gives 0.4; a repelled attack costs (below).
- Where vitality has no weight, moving costs nothing and nobody is ever exhausted: an Evoly
  moves on even with its energy at 0. (Nobody is strong then either, so no attack succeeds.)

## Attacks and defence [built]

Implemented in `crates/domain_simulation/src/fight.rs`. **Nothing here is drawn at random.**
The plan this grew from, and what differs from it, is in
[13 — Predation plan](13-predation-plan.md).

- **Contact**: two Evolies touch when they are at most 10 units apart.
- **Urge**: every tick in which an Evoly touches at least one other, its urge grows by
  `0.1 × aggression × aggression weight × (1 − community × community weight)` - once per
  tick, however many it touches. A fully aggressive Evoly without community needs 10 ticks
  of contact, one with a quarter of the aggression 40. The urge is kept between contacts.
- **Siblings are spared** [built]: those born of the same parent (a survivor of the generation
  before) neither stir each other's urge nor attack each other. Founders - the first
  generation and every recolonisation - have no parent and no siblings. Siblings still
  help each other like anybody else.
- **Attack**: at an urge of 1.0 it attacks the one it touches. Afterwards its urge is 0.
- **Power** of the attacker = `vitality × vitality weight × (0.5 + 0.5 × energy)`.
- **Defence** of the victim = its own strength (`vitality × vitality weight`) plus
  `its community × the sum, over every other community-minded Evoly within 30 units of it, of
  (that helper's community × its strength × 0.5)`, each community with its weight. The
  attacker never helps. A victim without community stands alone, whoever is around.
- **Power greater than defence**: the victim dies on the spot. It is **slain**, stays where
  it died, and is counted as `eaten` in the generation record. The attacker gains 0.4 energy
  (never above 1.0) and counts a kill.
- **Otherwise the attack is repelled**: the attacker loses 0.15 energy and stands **dazed**
  for 10 ticks (it cannot move). If the victim is community-minded, each helper loses 0.05
  energy.
- After an attack attacker and victim are **wary** for 15 ticks: they neither attack nor are
  attacked.

Who never attacks or is attacked:

- **In the refuge**: an Evoly inside it neither attacks, nor is attacked, nor helps.
- **In the first second** (30 ticks) of a lifespan, when everybody is born on top of each
  other: no urge builds up and nobody attacks.
- An Evoly **without energy** or dazed builds up no urge and does not attack. It can be
  attacked.
- With the weight of aggression at 0 the whole rule is off.

Pairs are visited from west to east, on equal footing in birth order; the outcome depends on
positions only, never on who was born first (tested). When two attack the same victim in one
tick, the first settles it and the second finds a victim that is dead or wary.

Because who touches whom depends on everybody, a generation with attacks is stepped tick by
tick for the whole population, also in fast-forward - see
[06](06-experiment-and-playback.md).

### What was measured

Default settings (all trait weights 100 %), 3 000 generations, seeds 1 and 7, headless:

- **Kills happen mostly at the start and after a recolonisation**, when random founders
  differ in strength: about 20-30 of 100 in generation 1, then close to none. Over 3 000
  generations between 55 and 1 350 Evolies were killed.
- **Vitality rises to about 0.96-1.0 everywhere.** Once everybody is equally strong, attacks
  are repelled. Aggression is then pure cost and tends to sink; community tends to rise
  (0.7-0.95 in The Mire, The Wall, Chicane).
- **Total adaptation with all traits on.** The Mire: generation 36-72. The Wall:
  generation 1 951 for one seed, not within 3 000 for the other. Open Plain: not within 3 000
  generations - survival hovers at 85-95 % - whereas with all traits off
  (`--traits 0,0,0,0`) it is adapted to within 13-39 generations. The Chicane hovers at
  55-70 % with or without traits; with the traits off it suffers more extinctions.
- **Not observed**: herds that hunt or defend as a visible flock. Resting to regain energy
  exists as a rule, but no run was checked for Evolies that evolved to rest.

## Crowding [planned M3]

Evolies are points today: any number share a spot and pass through each other. Giving every
Evoly its own space, as a setting, is planned in [14 — Crowding plan](14-crowding-plan.md).

## The cull [built]

At the last tick:

- every Evoly with an `arrival_tick` is a **survivor**,
- whoever died before - mired or slain - stays dead and is counted by cause,
- everyone else has **perished**,
- survivors are ranked by arrival — earliest first; ties keep birth order.

The ranking is the only notion of "fitter" among survivors, and it only decides who gets the
spare places when the next generation does not divide evenly
([selection](05-selection-and-reproduction.md)).

## Determinism rules [built]

- Only basic float operations (`+ − × ÷`, comparisons, fused multiply-add). No `sin`, `cos`,
  `ln`, `hypot`: those come from the platform's math library and may differ in the last bit
  between macOS and Windows — enough to send a 10 000-generation history down another path.
- One random stream per experiment, consumed in a fixed order. A lifespan itself draws
  nothing after the births: movement, energy and attacks are computed, not rolled.
- A change to the number or order of draws, or to any rule of a lifespan, changes every
  seed's history. The fourth trait (one more draw per founder and per copy), vitality,
  energy and attacks did: no seed replays as it did before them.
- No wall clock, no environment variables in simulation code (enforced by `clippy.toml`).
