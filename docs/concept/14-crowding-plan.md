# 14 — Crowding: when every Evoly takes up space

> **Dropped for now (decided 2026-12-26):** crowding costs performance on every core and adds
> nothing to the game. This plan stays on file; nothing of it is built.

**Status: [open] - dropped for now; it was planned as a setting, off by default.** Today Evolies are points: any number
can stand on the same spot and pass through each other. This file plans the alternative -
each Evoly has its own space - and what follows from it.

## What changes in the world

With bodies, three places become bottlenecks that are irrelevant today:

| Place | Today | With bodies |
|---|---|---|
| **Nursery** | Everybody is born at a random point, overlaps do not matter. | Births need free spots. A nursery can be too small for the population. |
| **Gaps** in barriers | Any number pass at once. | A gap has a throughput. A crowd queues; those at the back may not make it in time. |
| **Refuge** | Holds any number. | Has a capacity. The first arrivals can block the entrance for everyone behind them. |

The last one is the interesting one. Today the only thing that matters is *reaching* the
refuge. With bodies it also matters to **go deep and make room** - or the population caps
itself at however many fit near the entrance. That is a new thing to evolve, and it is a
cooperative one without the community gene being involved.

## The rule: one Evoly per cell

Three ways to give Evolies a body were considered:

| Option | How | Verdict |
|---|---|---|
| **A. Hard discs** | An Evoly may not move into another's radius. | Simple, but whoever is moved first each tick always wins: a built-in bias by index. |
| **B. Soft push** | Overlapping Evolies push each other apart. | Looks best, but needs square roots and several relaxation passes; hard to keep exactly reproducible and hard to reason about. |
| **C. Occupancy grid** | The habitat is a grid of 8 x 8 cells (the size an Evoly is drawn at). A cell holds at most one Evoly. | **Proposed.** Cheap, exactly reproducible, easy to test and to explain. |

With option C:

- An Evoly still has an exact position and moves as today. Before the move is accepted, the
  cell of the new position is checked. Free, or its own -> the move happens.
- Occupied -> the same **sliding** rule as for barriers is tried: the east-west part alone,
  then the north-south part alone. If both are blocked, it stays where it is this tick.
- **Whose turn first?** The starting index rotates by one every tick, so no Evoly is always
  first. No random draw is spent on it, so the random stream stays as it is.
- 1600 x 900 units give 200 x 112 cells = 22 400 cells for 100 to 2 000 Evolies.

### Several cores

Without crowding every Evoly lives out its whole lifespan on its own, on whichever core picks
it up (built, see [06](06-experiment-and-playback.md)). With crowding that is no longer
possible: who gets a cell depends on the others. The tick then has **two steps**:

1. **Intend** - on all cores. From the positions at the start of the tick every Evoly works
   out the move it wants (gene, pace, barriers): the expensive part, and it reads only.
2. **Resolve** - on one core, in the rotating turn order. Each wanted move is checked against
   the grid and accepted, slid or refused. A grid lookup per Evoly: cheap.

The result depends only on the turn order, never on the number of cores or on which thread
finished first. The gain is smaller than without crowding, because step 2 is not shared out.
The crowding-off path must keep its whole-lifespan run; a test compares both paths against
stepping tick by tick on one core.

## Births

Birth places are drawn as today. If the cell is taken, further points are drawn until a free
one is found - at most 20 tries, then the nearest free cell in the nursery is used.
This spends extra random draws, so **with crowding on, a seed's history differs from the same
seed with crowding off**. That is unavoidable and has to be stated wherever seeds are shared.

## What a habitat must provide

A habitat can make the goal impossible by being too small. The setup screen and the habitat
creator therefore have to check, when crowding is on:

- nursery cells >= carrying capacity (otherwise not everybody can be born),
- refuge cells >= carrying capacity (otherwise total adaptation cannot be reached).

The built-in nursery (160 x 700) has 1 740 cells and the refuge (200 x 700) 2 175: fine for
the default of 100, too small for a capacity of 2 000. Both are warnings with numbers, not
silent caps: *"this refuge holds 2 175, the capacity is 2 500"*.

## What is expected to happen

- **Open Plain**: little changes until the refuge fills near its west edge; then programmes
  that keep running east inside the refuge win.
- **The Wall, Chicane**: the gap becomes a funnel. Arrival times spread out; the lifespan
  that is comfortable today may become tight. Shorter queues favour faster (more vital)
  Evolies even more than today.
- **Impediments**: a slow zone in front of a gap is now a real traffic jam.
- **Vitality** could get another meaning here: a stronger Evoly pushing a weaker one aside.
  That is deliberately **not** in this plan - it belongs to attacks, and mixing the two
  would make both impossible to tune.

Whether "making room" actually evolves is the experiment. If it does not, populations plateau
below capacity - which the chronicle shows as a best result that never reaches 100 %.

## Together with predation

The two plans meet in one place: **contact**. With crowding on, "in contact" is simply
"in a neighbouring cell" instead of today's "within 10 units", and the occupancy grid can
replace the west-to-east search attacks use now ([04](04-generation.md)).
A slain Evoly frees its cell. A row of the community-minded in a gap becomes a wall.

## Setting

| Setting | Values | Default |
|---|---|---|
| **Crowding** | off / on | **off** - today's behaviour, today's histories |

Recorded in the save file; old saves load with crowding off.

## Build order

1. Occupancy grid in `domain_simulation` (own module): cell of a point, occupy, release,
   neighbours. Pure, tested on hand-placed Evolies.
2. Movement with the grid and the rotating turn order, behind the setting. Tests: two Evolies
   heading for the same cell - exactly one gets it, and not always the same one; a blocked
   Evoly slides; a queue at a gap gets through one per tick.
3. Births with retries and the fallback.
4. Capacity checks in the setup form and the habitat creator, with translated warnings.
5. Measure: all four habitats x 10 seeds x 2 000 generations, crowding on and off, compared
   in [05](05-selection-and-reproduction.md).

## To be decided

1. **Cell size.** 8 units matches how Evolies are drawn. 6 would allow tighter packing, 10
   makes crowding bite earlier. *Proposal: 8.*
2. **Standing in the refuge.** Should an Evoly that cannot get in but touches the refuge edge
   count? *Proposal: no - inside means inside.*
3. **Default.** Stay off for good (a variant), or become the default once it is tuned?
