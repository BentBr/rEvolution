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
- **barriers** — solid rectangles.

### Built-in habitats

| Habitat | Layout | What it takes |
|---|---|---|
| **Open Plain** | No barriers. | Any net eastward drift. One motor gene is enough. |
| **The Wall** | One wall across the middle, open only in the south. | A detour: south, then east. Two effective motor genes. |
| **Chicane** | Two staggered walls: gap in the north, then gap in the south. | A weave. Three or more effective motor genes. |

In all three the refuge reaches the east edge, so an Evoly that keeps running east ends up
inside it. Habitats with a **free-standing refuge** — where you must *stop* in time or run
out the far side — are a deliberate later difficulty step [planned M5].

## One tick, per Evoly [built]

1. **Phase** = current tick ÷ lifespan ticks (0 at birth, 1 at the cull).
2. **Express**: look up the motor gene active at this phase.
3. **Pace** = stride × (1 − 0.5 × vigor). Stride is 6 units per tick.
4. **Move** by `thrust × pace`, **sliding** along anything in the way: try the full step;
   if blocked, try the east–west part alone; then the north–south part alone; else stay.
5. **Shelter check**: inside the refuge → keep (or set) `arrival_tick`; outside → clear it.

Evolies do not collide with each other; many can share a spot. (Contact matters only for
predation.)

The stride is deliberately smaller than the thinnest barrier (40 units), so nobody tunnels
through a wall in a single step. A habitat test enforces the barrier thickness.

## Predation and cooperation [planned M3]

Rules for the "eaten Evolies die" part. To be tuned by experiment before being fixed:

- **Contact**: two Evolies within touching distance, found via a spatial grid.
- **Attack**: on contact, an Evoly attacks with probability = its aggression (with a
  cooldown, so one contact is one decision).
- **Outcome**: attack power = attacker's vigor. Defence = victim's vigor **plus** the vigor
  of nearby Evolies, each weighted by its own altruism. Power > defence → the victim is
  **eaten** and removed. Otherwise the attacker is repelled.
- **Energy** makes the trade-offs real: moving costs energy (more with higher vigor), a
  successful attack refills it, a failed one and every act of defence costs some. An Evoly
  out of energy falls into torpor and cannot move.

What this is meant to produce: on long or hard habitats, eating becomes a way to afford the
trip; packs of altruists become hard to eat; lone strong predators and tight cooperative
herds are both viable — and which one wins depends on the habitat. Whether it actually
produces that is exactly what M3 has to find out.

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
