# rEvolution — concept

The design of the game, written to be planned and built from. Read in order the first
time; afterwards each file stands alone.

| # | File | Answers |
|---|---|---|
| 01 | [Vision](01-vision.md) | What is this, for whom, and what is it not? |
| 02 | [Glossary](02-glossary.md) | What is everything called, and why? |
| 03 | [The Evoly](03-evoly.md) | What defines an Evoly — what is inherited, what is lived? |
| 04 | [A generation](04-generation.md) | What happens during one run, tick by tick? |
| 05 | [Selection and reproduction](05-selection-and-reproduction.md) | Who breeds, how much, and how do offspring differ? |
| 06 | [Experiment and playback](06-experiment-and-playback.md) | How are runs set up, watched, fast-forwarded? |
| 07 | [Measurement](07-measurement.md) | What do we record and show after 1 000 / 10 000 generations? |
| 08 | [Goals](08-goals.md) | What is the player trying to achieve? |
| 09 | [Achievements](09-achievements.md) | Which milestones are rewarded? |
| 10 | [Architecture](10-architecture.md) | Which crate owns what, and what are the hard rules? |
| 11 | [Roadmap](11-roadmap.md) | In which order is it built? What exists today? |
| 12 | [Open questions](12-open-questions.md) | What is still undecided, and what was decided? |
| 13 | [Predation plan](13-predation-plan.md) | What was planned for killing, strength and cooperation, what is built, what is not? |
| 14 | [Crowding plan](14-crowding-plan.md) | What if every Evoly takes up space? |
| 15 | [From simulator to game](15-the-game.md) | How does it open up bit by bit, how does a population travel on, which habitats build on each other? |
| 16 | [Steam](16-steam.md) | What does the game do with Steam, what is built, and what is to do once it is there? |

## Status markers

Every rule in these files carries one of:

- **[built]** — implemented and covered by tests today.
- **[planned M*n*]** — designed, lands with roadmap milestone *n*.
- **[open]** — not decided; see [12](12-open-questions.md).

When code and concept disagree, that is a bug in one of them: fix it in the same change.
