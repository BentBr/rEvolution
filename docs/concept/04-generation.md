# 04 — A generation

What happens between birth and cull. Implemented in `crates/domain_simulation/src/lib.rs`
and `crates/domain_habitat/src/lib.rs`.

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
  all visits and all pits) dies on the spot: it is **mired**. A mired Evoly stays where it
  died and does not count as a survivor, even if the tar lies inside the refuge. This is a
  plain rule of the habitat that every Evoly meets alike - no score, no closeness. None of
  the built-in habitats has a tar pit; they are drawn in the habitat creator.

### Built-in habitats

| Habitat | Layout | What it takes |
|---|---|---|
| **Open Plain** | No barriers. | Any net eastward drift. One motor gene is enough. |
| **The Mire** | A wide impediment across the middle, clear only along the south edge. | Straight through works but is slow; a detour south is quick. |
| **The Wall** | One wall across the middle, open only in the south. | A detour: south, then east. Two effective motor genes. |
| **Chicane** | Two staggered walls: gap in the north, then gap in the south. | A weave. Three or more effective motor genes. |

In all four the refuge reaches the east edge, so an Evoly that keeps running east ends up
inside it. Habitats with a **free-standing refuge** — where you must *stop* in time or run
out the far side — are a deliberate later difficulty step [planned M5].

## One tick, per Evoly [built]

1. **Phase** = current tick ÷ lifespan ticks (0 at birth, 1 at the cull).
2. **Express**: look up the motor gene active at this phase.
3. **Pace** = stride × (1 − 0.5 × vigor). Stride is 6 units per tick × the experiment's top
   speed (25–400 %, standard 100 %). Inside the refuge the pace is multiplied by what the
   experiment leaves of it there (standard: all of it).
4. **Move** by `thrust × pace`, **sliding** along anything in the way: try the full step;
   if blocked, try the east–west part alone; then the north–south part alone; else stay.
5. **Tar**: inside a tar pit → one more tick in tar; with the 60th the Evoly is mired: it
   stops for good and is dead at the cull wherever it lies.
6. **Shelter check**: inside the refuge → keep (or set) `arrival_tick`; outside → clear it.

Evolies do not collide with each other; many can share a spot. (Contact matters only for
predation.)

The stride - at most 24 units at the highest top speed - is deliberately smaller than the
thinnest barrier (40 units), so nobody tunnels
through a wall in a single step. A habitat test enforces the barrier thickness.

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
so a changed built-in habitat needs a name of its own. **Reset** returns to the empty
habitat. The canvas is drawn below the tool bar, never under it.

A habitat can be saved under a name once it is valid, and is then offered in the experiment
setup next to the built-in ones. Valid means:

- nursery and refuge lie inside the habitat, are at least 40 wide and high, and do not overlap;
- no barrier covers the centre of the nursery or the refuge;
- every barrier is at least 40 thick (the stride is 6, so nothing tunnels through).

The creator does **not** check that the refuge can be reached at all. A sealed-off refuge is
a legal habitat in which every generation goes extinct - a finding, not an error.

## Predation and cooperation [planned M3]

Nobody is eaten yet; aggression and altruism are inherited but have no effect. The full plan -
energy, contact, attack and defence, sanctuary, tuning, build order and the decisions still
to make - is in [13 — Predation plan](13-predation-plan.md).

## Crowding [planned M3]

Evolies are points today: any number share a spot and pass through each other. Giving every
Evoly its own space, as a setting, is planned in [14 — Crowding plan](14-crowding-plan.md).

## The cull [built]

At the last tick:

- every Evoly with an `arrival_tick` is a **survivor**,
- everyone else has **perished**,
- survivors are ranked by arrival — earliest first; ties keep birth order.

The ranking is the only notion of "fitter" among survivors, and it only decides who gets the
spare places when the next generation does not divide evenly
([selection](05-selection-and-reproduction.md)).

## Determinism rules [built]

- Only basic float operations (`+ − × ÷`, comparisons, fused multiply-add). No `sin`, `cos`,
  `ln`, `hypot`: those come from the platform's math library and may differ in the last bit
  between macOS and Windows — enough to send a 10 000-generation history down another path.
- One random stream per experiment, consumed in a fixed order.
- No wall clock, no environment variables in simulation code (enforced by `clippy.toml`).
