# The next thirteen achievements

Names come from evolutionary biology and deep time, like the first twelve. Badges are in
`assets/badges`, drawn at 192 px. The full list of planned achievements is in
`docs/concept/09-achievements.md`.

**Status:** built, except *Red in Tooth and Claw* (planned M3; Evolies kill each other now, the achievement is not built).
*Panspermia* and *Invasive Species* exist only in a build with the feature `steam` and have not
run against Steam yet (`docs/concept/16-steam.md`). The questions below are decided; the rules as built are in
`docs/concept/09-achievements.md`. *Tar Pit* is earned in tar pits, a kind of impediment of
their own that kills after 2 seconds inside. The achievements file has its own format number.

## Ready to build

The chronicle already holds what they need.

| Variant | English | German | Earned when | Needs | Badge |
|---|---|---|---|---|---|
| `Eon` | **Eon**: Simulate 100,000 generations | **Äon**: 100.000 Generationen simulieren | 100 000 generations in one experiment | nothing, the chronicle has it | `eon.png` |
| `Supereon` | **Supereon**: Simulate 1,000,000 generations | **Superäon**: 1.000.000 Generationen simulieren | 1 000 000 generations in one experiment | nothing, the chronicle has it | `supereon.png` |
| `Megadeath` | **Megadeath**: 1,000,000 Evolies have died | **Megatod**: 1.000.000 Evolies sind gestorben | 1 000 000 deaths in one experiment | nothing, the chronicle has it | `megadeath.png` |
| `GreatDying` | **The Great Dying**: 10,000,000 Evolies have died | **Das Große Sterben**: 10.000.000 Evolies sind gestorben | 10 000 000 deaths in one experiment | nothing, the chronicle has it | `great_dying.png` |

## Needs one more number in the chronicle

`GenerationRecord` changes, so `SAVE_FORMAT` goes up and older saves are removed.

| Variant | English | German | Earned when | Needs | Badge |
|---|---|---|---|---|---|
| `CValueParadox` | **C-Value Paradox**: An Evoly has grown to 16 motor genes | **C-Wert-Paradoxon**: Ein Evoly ist auf 16 Motor-Gene gewachsen | an Evoly with 16 motor genes survives, in an experiment that started with fewer | the longest genome among the survivors, in every `GenerationRecord` | `c_value_paradox.png` |

## Needs a record of the player

The question about the record of the player is decided: the career file holds it.

| Variant | English | German | Earned when | Needs | Badge |
|---|---|---|---|---|---|
| `NicheConstruction` | **Niche Construction**: Build and save a habitat of your own | **Nischenkonstruktion**: Ein eigenes Habitat bauen und speichern | the library holds a valid habitat saved by the player | the list of saved habitats | `niche_construction.png` |
| `AdaptiveRadiation` | **Adaptive Radiation**: Reach total adaptation in 10 experiments | **Adaptive Radiation**: Vollständige Anpassung in 10 Experimenten erreichen | total adaptation in 10 different experiments | a count over all experiments, each seed with its settings once | `adaptive_radiation.png` |
| `CambrianExplosion` | **Cambrian Explosion**: Reach total adaptation in 100 experiments | **Kambrische Explosion**: Vollständige Anpassung in 100 Experimenten erreichen | total adaptation in 100 different experiments | the same count | `cambrian_explosion.png` |
| `LongTermExperiment` | **Long-Term Experiment**: Simulate for one hour without a pause | **Langzeitexperiment**: Eine Stunde ohne Pause simulieren | the simulation has run for one hour of real time without a pause | a timer in the window, see the notes | `long_term_experiment.png` |
| `TreeOfLife` | **Tree of Life**: Unlock every other achievement | **Baum des Lebens**: Alle anderen Erfolge freischalten | every other achievement this build can award is unlocked | the list of unlocked achievements | `tree_of_life.png` |

## Waits for a feature

Predation is still to come. Tar pits and the Steam integration are built.

| Variant | English | German | Earned when | Needs | Badge |
|---|---|---|---|---|---|
| `RedInToothAndClaw` | **Red in Tooth and Claw**: More Evolies are eaten than perish at the cull | **Fressen und gefressen werden**: Es werden mehr Evolies gefressen als bei der Auslese sterben | `eaten` is higher than `perished` in one generation | predation (M3) | `red_in_tooth_and_claw.png` |
| `TarPit` | **Tar Pit**: Impediments kill more Evolies than anything else | **Teergrube**: Bremszonen töten mehr Evolies als alles andere | impediments cause more deaths than any other cause in one generation, at least 20 | damage over time in impediments, and deaths by cause | `tar_pit.png` |
| `Panspermia` | **Panspermia**: Share a habitat in the Steam Workshop | **Panspermie**: Ein Habitat im Steam Workshop teilen | the first habitat of the player is published in the Workshop | the Steam integration | `panspermia.png` |
| `InvasiveSpecies` | **Invasive Species**: Master a habitat somebody else built | **Invasive Art**: Ein Habitat meistern, das jemand anderes gebaut hat | a habitat that came from the Workshop is mastered | the Steam integration | `invasive_species.png` |

## Notes

- Append the variants to `AchievementId` in the order they are built, and never reorder them: the
  achievements file stores their position.
- *Red in Tooth and Claw* was planned as "Cannibal Holocaust". That is the title of a film.
- The achievements file has its own format number, so raising `SAVE_FORMAT` does not remove what
  was unlocked.
- *Long-Term Experiment*: add up Bevy's virtual frame time while a generation is running, also during
  fast-forward. Reset it on a pause, a menu or a dialog. Bevy caps one frame, so sleep does not count.
- The page scrolls and has two groups, "Habitats" and "Milestones", six cards abreast.
