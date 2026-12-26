# 13 — Predation and cooperation: the plan and what became of it

**Status: mostly [built], differently from the plan.** Evolies attack each other, the loser
of a successful attack is dead, and the community-minded defend each other. The rules as
built are in [04 — A generation](04-generation.md) ("Energy", "Attacks and defence"), the
traits in [03 — The Evoly](03-evoly.md). This file keeps the plan, says where the built
version left it, and lists what is still planned or open.

## Built, and how it differs from the plan

| Topic | The plan | Built |
|---|---|---|
| Traits | strength, aggression, cooperativeness | **vitality, aggression, community** and a fourth, **erraticism**; each with a weight of 0-100 % per experiment |
| What strength costs | it slows the Evoly down | Vitality makes an Evoly *faster* (0.5 to 1.5 strides) and stronger. Its price is energy: the pace factor squared. |
| Energy | spent per distance moved, `(0.5 + 0.5 x strength) x MOVE_COST`; strength 0 lasts 1.5 lifespans, strength 1 lasts 0.75 | per tick of effort: `0.6 x factor²` per lifespan at full thrust - the least vital would last more than six lifespans, the most vital about three quarters of one. Holding back gives back up to 0.5 per lifespan. |
| Out of energy | "torpor": cannot move or attack, can be eaten, survives in the refuge | the same, without the word; it does not recover |
| Contact | pairs closer than 10 units, found through a spatial grid, lower index first | pairs at most 10 units apart, found by sorting from west to east; no grid; visited from west to east |
| Whether to attack | **a random draw** per contact and tick, probability = aggression | **no draw.** An urge grows by `0.1 x aggression x (1 - community)` per tick of contact (each with its weight); at 1.0 the Evoly attacks |
| Power | `strength x (0.5 + 0.5 x energy)` | the same |
| Defence | victim's strength + every Evoly within 30 units x its cooperativeness x its strength x 0.5 | victim's strength + **the victim's own community** x the same sum. A victim without community is not defended. |
| Won | victim eaten, attacker +0.4 energy | the same; the victim is "slain" and counted as `eaten`; the attacker counts a kill |
| Repelled | attacker -0.15 energy and stunned 10 ticks; helpers -0.05 each and count a rescue | the same costs ("dazed"); helpers pay only if the victim is community-minded; **rescues are not counted** |
| Cooldown | 15 ticks for attacker and victim | the same ("wary") |
| Sanctuary | no attack if attacker or victim is in the refuge | the same; an Evoly in the refuge does not help either |
| Birth grace | no attacks in the first second | the same (30 ticks) |
| Setting | "Predation" off by default, energy follows it | no switch. **On by default**: four trait weights, all 100 %. Aggression at 0 % switches attacks off, vitality at 0 % makes moving free - and leaves nobody strong enough to win an attack. |
| Old histories | kept, because off by default | **not kept**: every seed replays differently from this change on |
| Old saves | load with predation off | the save format was raised to 5; older saves are removed at start |
| Several cores | to be kept through a two-step tick | with attacks a generation is stepped tick by tick on one core; without (aggression 0 %) it runs on all cores as before |

Why no random draw: an attack that depends on a roll is decided by the order of draws; one
that depends on contact time is decided by where the Evolies are, and the outcome is the
same whichever of them was born first (tested).

## What it was for

The brief: *eaten Evolies die*, and Evolies have **strength, aggressiveness, cooperativeness**.
Predation had to give those traits a price and a payoff, so that evolution has something to
choose between. The goal is not "more deaths". It is that on some habitat **at least two
different strategies are viable**, and which one wins depends on the habitat and the settings.

**Not goals:** no health bars, no hunting behaviour or steering towards prey (movement stays
the inherited motor programme), no species - predators and prey are the same Evolies.

## What came out of it (measured)

Default settings, 3 000 generations, seeds 1 and 7, the four built-in habitats:

- **Vitality** goes to about 0.96-1.0 everywhere. Its energy cost rarely binds at the default
  lifespan, so the "runner" of low strength from the plan's table does not exist: the vital
  are the fast ones.
- **Kills** happen mostly in generation 1 (about 20-30 of 100) and after a recolonisation,
  while random founders differ in strength; then close to none. 55 to 1 350 in 3 000
  generations.
- Once everybody is equally strong, every attack is repelled. **Aggression** is then pure
  cost and tends to sink - the failure the plan named in advance. **Community** tends to
  rise (0.7-0.95 in The Mire, The Wall, Chicane).
- **Herds** that hunt or defend as a visible flock were not observed. Whether free-riders
  exist was not examined.
- Total adaptation still happens on The Mire (generation 36-72) and on The Wall for one of
  the two seeds (generation 1 951); not on the Open Plain within 3 000 generations, where
  survival hovers at 85-95 %. Numbers and the comparison with all traits off:
  [04](04-generation.md).

So the plan's finish line - two clearly different trait profiles on one habitat - is **not
reached**. The levers the plan names are constants in
`crates/domain_simulation/src/fight.rs` and `crates/domain_simulation/src/evoly.rs`: the
meal, the cost of a repelled attack, the reach and share of help, and what moving burns.

## Still planned [planned M3]

- **Rescues**: counting who helped to repel an attack, for statistics and achievements.
- **The achievements** of predation and cooperation in [09](09-achievements.md).
- **Tuning** as the plan describes it: 4 habitats x 10 seeds x 2 000 generations, judged
  headless, never by eye. Only two seeds have been run so far.
- **Mean energy at the cull** as a recorded number.
- **Evolies coloured by what they just did.** (Built of step 5: energy and kills in the
  sidebar, the killed drawn pale red.)
- **A spatial grid** for contacts, shared with [crowding](14-crowding-plan.md).
- Meal size, move cost and help radius as settings - only once tuning shows which matter.

## Still open

1. **Kin.** Decided 2026-12-26 and built: siblings (the children of one survivor) spare each
   other ([04](04-generation.md)). Measured over 1 000 generations on three habitats and
   three seeds each: about as many kills as before (the killing is between broods), total
   adaptation reached in 7 of 9 runs instead of 4 of 9. Nine runs are few; the rule stays (confirmed 2026-12-26).
2. **Hunger.** Should the urge grow faster as energy falls? *Current default: no.* The plan
   said to consider it if aggression dies out - which is what the first measurements show.
3. **Random attack chances.** The plan's draw per contact was replaced by the urge. Is a
   chance wanted at all? *Current default: no.*
4. **The cost of vitality.** It rises to the top everywhere. Raise what moving burns, or
   leave it as a finding?
5. **Predation and the goal.** Total adaptation needs everybody to survive; with attacks
   that means a population that has stopped killing each other - which is what was measured.
   Is that the intended ending, or do attacks need their own goal (for example: the largest
   stable population)?

Decided by building it (recorded in [12](12-open-questions.md)): a fixed meal, whatever the
victim had; an exhausted Evoly in the refuge counts as a survivor.
