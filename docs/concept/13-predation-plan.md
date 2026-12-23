# 13 — Predation and cooperation: the plan

**Status: [planned M3].** Nothing here is built. Today nobody is eaten, and aggression and
altruism are inherited and mutated but have no effect. This file is the plan to build from;
the numbers are starting values to be tuned, and the decisions at the end have to be made
before the first increment is merged.

## What it is for

The brief: *eaten Evolies die*, and Evolies have **strength, aggressiveness, cooperativeness**
(here: vigor, aggression, altruism). Predation has to give those three traits a price and a
payoff, so that evolution has something to choose between:

- **Vigor** already costs speed. It has to buy something: winning fights.
- **Aggression** has to pay sometimes (food for the trip) and cost sometimes (lost fights).
- **Altruism** has to cost the altruist and help others - otherwise it is not altruism.

The goal is not "more deaths". It is that on some habitat **at least two different strategies
are viable**, and which one wins depends on the habitat and the settings.

**Not goals:** no health bars, no hunting behaviour or steering towards prey (movement stays
the inherited motor programme), no species - predators and prey are the same Evolies.

## New state per Evoly

| Field | Range | Meaning |
|---|---|---|
| `energy` | 0.0 - 1.0 | Starts at 1.0. Spent by moving and fighting, refilled by eating. |
| `fate` | alive / eaten | Eaten Evolies are removed at once and counted as `eaten`. |
| `cooldown` | ticks | After any fight an Evoly neither attacks nor is asked to defend for a while. |
| `kills`, `rescues` | counts | For statistics and achievements only. Never read by the rules. |

At `energy = 0` an Evoly is in **torpor**: it cannot move or attack, but can be eaten, and it
still survives the cull if it happens to lie in the refuge.

## One tick, in this order

The order is part of the rules: it fixes the order of random draws, and so every seed's history.

1. **Move** every Evoly as today (motor gene, vigor drag, impediments, barriers).
2. **Pay** for the move: `cost = distance moved x (0.5 + 0.5 x vigor) x MOVE_COST`.
   `MOVE_COST` is set so that an Evoly of vigor 0 can run flat out for about 1.5 lifespans and
   one of vigor 1 for about 0.75: a strong Evoly cannot afford the whole trip without eating.
3. **Find contacts**: pairs closer than `CONTACT = 10` units, through a spatial grid with
   cells of that size. Pairs are visited in a fixed order (lower index first).
4. **Decide**: for each contact, each side that is off cooldown and not in torpor attacks with
   probability = its `aggression`. One random draw per possible attacker, in pair order.
5. **Resolve** each attack:
   - `power = attacker.vigor x (0.5 + 0.5 x attacker.energy)`
   - `defence = victim.vigor + sum over every Evoly within HELP = 30 units of
     (its altruism x its vigor x 0.5)`, the attacker excluded
   - `power > defence` -> the victim is **eaten**. The attacker gains `MEAL = 0.4` energy.
   - otherwise the attacker is **repelled**: it loses `0.15` energy and is stunned (no
     movement) for 10 ticks; every helper pays `0.05` energy and counts a rescue.
   - attacker and victim (if alive) get a cooldown of 15 ticks.
6. **Refuge check** as today.

Two attackers on one victim are resolved one after the other in pair order; the second finds
the victim gone and does nothing.

## Safe places

- **The refuge is a sanctuary**: no attack starts if attacker or victim is inside it.
  Otherwise the winning strategy is to arrive first and eat everyone who follows, and "being
  in the refuge" stops being the only thing that counts.
- **Birth grace**: no attacks during the first second of a lifespan. A hundred Evolies born
  on top of each other would otherwise be decided by the first random draws, not by genes.

## What should come out of it (hypotheses to test, not promises)

| Strategy | Why it could work | What stops it |
|---|---|---|
| **Runner**: low vigor, low aggression | Fast, cheap, arrives early | Easy meal for anyone it meets |
| **Lone predator**: high vigor, high aggression | Eats its way across; affords the trip | Slow; starves where there is nobody to eat; repelled by groups |
| **Herd**: medium vigor, high altruism | Hard to eat when together | Pays energy for every defence; the motor programmes must keep the herd together |
| **Free-rider**: travels with a herd, zero altruism | Protected for free | Works only while altruists are common - the classic tension |

The interesting failures are known in advance: aggression may simply fall to zero (fights
only add deaths), or altruism may collapse (free-riders win). Both are findings, and both
have a tuning lever: meal size and move cost make eating necessary; helper cost and help
radius set the price of altruism.

## Settings

| Setting | Default | Note |
|---|---|---|
| Predation | **off** | Off keeps today's behaviour and every existing seed's history. |
| Energy | follows predation | Without predation, energy would only punish vigor twice. |
| Meal size, move cost, help radius | fixed constants | Exposed as settings only once the tuning shows which ones matter. |

A save file records the setting; an old save loads with predation off.

## How it is judged

Tuning is done headless, never by eye:

- 4 habitats x 10 seeds x 2 000 generations, predation on and off.
- Recorded per generation in addition to today: eaten, mean and spread of the three traits
  among survivors (the census already provides this), mean energy at the cull.
- **Done when**, on at least one habitat, runs end in two clearly different trait profiles
  depending on the seed or the settings, and on no habitat does total adaptation become
  impossible.
- If aggression goes to zero everywhere after three tuning rounds: stop, write the finding
  down in [05](05-selection-and-reproduction.md), and decide whether hunger (attack
  probability rising as energy falls) is added. That would be a rule change, not a tuning.

## Build order

Each step is mergeable on its own, with predation still off by default.

1. `energy` and torpor in `domain_simulation`, behind the setting. Tests: an Evoly that runs
   out stops; vigor raises the cost.
2. Spatial grid and contact pairs, pure and tested on hand-placed Evolies. No effect yet.
3. Attack decision and resolution without helpers. `eaten` becomes real; the chronicle and
   HUD already show it.
4. Helpers (altruism), sanctuary, birth grace.
5. Inspector and HUD: energy, kills, rescues; Evolies coloured by what they just did.
6. Tuning rounds as described; then the predation achievements in
   [09](09-achievements.md).

A new crate is not needed: everything happens during a lifespan, which is what
`domain_simulation` owns. The spatial grid goes into its own module there.

## To be decided before step 1

1. **Kin.** Offspring of one survivor are near-clones. Should Evolies spare their kin? It
   needs ancestry ids (planned for M4) and makes altruism much easier to evolve.
   *Proposal: no kin recognition at first - see whether altruism survives without it.*
2. **Hunger.** Should attack probability rise as energy falls?
   *Proposal: no; add only if aggression dies out (see above).*
3. **Does an eaten Evoly's energy matter?** A fixed meal is simpler; "you gain what the
   victim had" rewards eating the well-fed. *Proposal: fixed meal.*
4. **Torpor in the refuge.** Counted as survivor (proposal) or not?
5. **Predation and the goal.** Total adaptation needs everybody to survive; with predation on
   that means a population that has stopped eating each other. Is that the intended ending, or
   does predation need its own goal (for example: the largest stable population)?
