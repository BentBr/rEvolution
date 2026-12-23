# 01 — Vision

## One sentence

rEvolution is an evolution simulator: a population of simple creatures — **Evolies** — lives
through generation after generation in a habitat, and you watch (or fast-forward) how nothing
but *death, inheritance and small random change* turns a clueless crowd into one that all
finds its way home.

## The loop

1. A population is born in the **nursery**.
2. For a fixed **lifespan** every Evoly acts out what its **genome** says. Nothing else
   steers it: no player input, no AI, no learning within a life.
3. When time is up comes the **cull**: every Evoly inside the **refuge** survives. All others
   die. Evolies eaten on the way are dead already.
4. Survivors **reproduce**. Offspring inherit the parent's genome with small **mutations**.
5. Repeat — ten times while you watch, or ten thousand times in the background.

## What makes it interesting

- **Evolution is the only mechanism.** There is no fitness function that scores "how close".
  Survival is binary, exactly as the rules say. Everything that looks like purpose emerges.
- **It is an experiment, not a level.** Same seed, same settings → bit-identical history. So
  you can change *one* thing (mutation rate, lifespan, degrees of freedom, habitat) and see
  what that does to the same starting population.
- **The long view is the payoff.** Individual generations are noise; the picture appears over
  1 000 or 10 000 generations: how long adaptation took, what it cost in lives, where the
  population got stuck, when it crashed and recovered.

## Who it is for

Someone curious about evolution who likes to tinker with parameters and watch consequences:
part toy, part lab bench. Sessions range from "watch three generations at 1×" to "leave
10 000 generations running and read the chronicle".

## Goals

- Evolution that demonstrably works with the rules as stated — no hidden hand.
- Reproducibility: every run can be replayed from its seed, on macOS and Windows alike.
- Fast enough that 10 000 generations is a coffee break, not an evening.
- Vocabulary from real evolutionary biology, used correctly ([glossary](02-glossary.md)).

## Non-goals

- No direct control of Evolies, no sandbox painting of creatures.
- No neural networks or learning within a lifetime. Behaviour is a fixed programme.
- No biology textbook realism (no sexes, no diploid genetics) in the first versions.
- No multiplayer.
- Nothing online that the game needs. Online features are optional extras: the game is
  complete without them and never needs a connection to run. Planned as such an extra
  [planned]: a Steam release with the Steam Workshop, where custom habitats and saved
  experiments can be shared, and Steam achievements.

## Anti-goals (would make it a failure even if it "works")

- **Faked evolution**: steering mutations toward the goal, or rewarding closeness behind the
  player's back. If survivors got home, it must be because their ancestors did.
- **Non-reproducible results**: a seed that plays out differently on another machine or after
  an update, without the format being versioned.
- **A watch-only screensaver**: if the player cannot form a hypothesis, change a parameter
  and see it confirmed or refuted, the lab is missing.

## Platforms

macOS and Windows desktop, built with Bevy. Developed on macOS; the Windows build is done by
checking the repository out there. CI runs the gate on both systems
([architecture](10-architecture.md)).
