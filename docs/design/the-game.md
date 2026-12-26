# The design of the game: opening, levels, forms

The look of the plan in `docs/concept/15-the-game.md`. The playable screens are on the page
"From simulator to game" of <https://claude.ai/artifact/49LBDZxiqKySSnHHMES2X8>.

**Status:** pictures are in `assets/`. Wired into the game: the forms and their spots, the
levels, the tar pit, the badges, the callouts and what `docs/concept/15-the-game.md` marks
[built] of the screens in section 7. What is not
used yet, and what to do with it: section 11.

## 1. The ten forms of an Evoly

A new form every ten motor genes. Each keeps what the one before had, except where noted.
The names are working names for this file; the player never reads them.

| Form | Motor genes | Folder in `assets/evoly` | Name | New |
|---|---|---|---|---|
| 1 | 1-10 | `form_01` | Larva | body, tail, small fins (today's Evoly) |
| 2 | 11-20 | `form_02` | Fry | forked tail, wide fins, a second pair |
| 3 | 21-30 | `form_03` | Feeler | two feelers |
| 4 | 31-40 | `form_04` | Gilled | feathery gills, soft fin along the tail |
| 5 | 41-50 | `form_05` | Walker | four legs instead of fins |
| 6 | 51-60 | `form_06` | Banded | a head of its own, bands, a fan for a tail |
| 7 | 61-70 | `form_07` | Spined | spines along the flanks, plates down the back |
| 8 | 71-80 | `form_08` | Grasper | the front legs become arms with hands; no more gills |
| 9 | 81-90 | `form_09` | Winged | wings, three tails, a brain that shows |
| 10 | 91-100 | `form_10` | Crowned | a crown of lights instead of feelers |

Above 100 genes form 10 stays. In integers: `form = min(10, (genes + 9) / 10)`,
`spots = min(9, (genes - 1) % 10)`, and 9 spots above 100 genes.

Every form folder holds the same files, with the same cells as today's sheets:

| File | Cells of 128 px | Shows |
|---|---|---|
| `swim.png`, `sheltered.png` | 8 x 3 | frames x vitality (slim, medium, stout) |
| `hatch.png`, `perish.png` | 6 x 1 | birth and dissolving |
| `states.png` | 5 x 3 | exhausted, dazed, attacking, slain, stuck in tar x vitality |
| `portrait.png`, `portrait_sheltered.png` | one, 512 px | the sidebar |

- **Form 1 is the Evoly as it was before the forms.**
- **Growth within a form:** `assets/evoly/marks.png`, 9 x 3 cells: 1 to 9 spots x vitality.
  Column `spots - 1`, drawn on top of the body as a second sprite with the same size and
  rotation; none at 0 spots. Tint `#7d3f0a` on amber, `#1f6b42` in the refuge. It fits
  every form and the portrait.
- **States** have their own colours, so they replace the tints `TAR` and `SLAIN`. They are
  still pictures: the game moves them and lays an effect on top.

| Effect in `assets/evoly/effects` | Cells | Over |
|---|---|---|
| `breath.png` | 8 x 1, about 140 ms each | exhausted |
| `dazed.png` | 8 x 1, about 140 ms each, loops without a jump | dazed after a repelled attack |
| `strike.png` | 4 x 1, about 125 ms each, once per attack | attacking |
| `tar.png` | 8 x 1, about 140 ms each | anybody in tar, alive or dead |

- **Siblings:** `assets/evoly/sibling_ring.png`, white. While an Evoly is selected, draw it
  around its living siblings, tinted `spawn` (born together).
- **Memory:** all forms together are about 110 MB of video memory. Load the folder of a form
  when the first Evoly reaches it, and the 512 px portraits only for the sidebar.

## 2. Seven levels

Pictures in `assets/levels`, 128 px, drawn to be shown between 24 and 84 px. A pebble grows into a sea
urchin: more spikes, more dots (one to six), another colour. Any one of the three is enough
to tell them apart. Colours: `level-easy` to `level-deadly` in `docs/design/tokens.json`.
The name of a level is always set in `shell`, never in the colour of the level.

**Deadly**, the seventh level, breaks the row on purpose: the urchin has become a skull,
`assets/levels/deadly.png`. It has no dots. Wired: `Level::Deadly`, the level of The Catacombs and The Minotaur.

| | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|
| `en` | Easy | Moderate | Medium | Hard | Very hard | Ultra | Deadly |
| `de` | Leicht | Mäßig | Mittel | Schwer | Sehr schwer | Ultra | Tödlich |
| `fr` | Facile | Modéré | Moyen | Difficile | Très difficile | Ultra | Mortel |
| `es` | Fácil | Moderado | Medio | Difícil | Muy difícil | Ultra | Mortal |
| `it` | Facile | Moderato | Medio | Difficile | Molto difficile | Ultra | Mortale |
| `pt` | Fácil | Moderado | Médio | Difícil | Muito difícil | Ultra | Mortal |
| `nl` | Makkelijk | Matig | Gemiddeld | Moeilijk | Zeer moeilijk | Ultra | Dodelijk |
| `sv` | Lätt | Måttlig | Medel | Svår | Mycket svår | Ultra | Dödlig |
| `pl` | Łatwy | Umiarkowany | Średni | Trudny | Bardzo trudny | Ultra | Zabójczy |
| `uk` | Легкий | Помірний | Середній | Складний | Дуже складний | Ультра | Смертельний |

## 3. Tar pit

`assets/habitat/tar_pit_tile.png` and `assets/habitat/tar_pit_frame.png`, used like the
other pieces: nearly black, glossy, with a mauve edge (`tar`, `tar-deep`). The darkening
tint of the impediment is no longer needed. Its tool in the creator has an icon of its own:
`assets/icons/tar_pit.png`.

## 4. Twelve badges

192 px in `assets/badges`. A habitat badge shows the map of the habitat and the way through
it; its rim has the colour of the level. Locked ones keep the padlock.

| Badge | Earned when |
|---|---|
| `open_plain`, `the_mire`, `the_wall`, `chicane`, `the_island`, `the_maze`, `tar_fields`, `the_gauntlet`, `the_labyrinth`, `the_warren`, `the_catacombs`, `the_minotaur` | that habitat is mastered |
| `cosmopolitan` | every built-in habitat is mastered |
| `ontogeny` | every step of the opening is open |
| `extremophile` | any Deadly habitat is mastered |

`extremophile` is life where everything else dies: a sheltered Evoly swims out of the eye of
the skull. Text: "Master a Deadly habitat", "Ein tödliches Habitat meistern". The name in the
other languages: de Extremophiler, fr Extrêmophile, es Extremófilo, it Estremofilo,
pt Extremófilo, nl Extremofiel, sv Extremofil, pl Ekstremofil, uk Екстремофіл (drafts).

With these there are 38 achievements. The page scrolls and has two groups, "Habitats" and
"Milestones", six cards abreast.

## 5. Icons

24 px grid, exported at 96 px, white, tinted in the game: `preserve`, `nature` (back to nature),
`founders_saved`, `founders_random`, `change_habitat`, `description`, `habitat_locked`,
`habitat_mastered`, `mastered` (the medal beside "mastered"), `tar_pit`, `siblings`.

## 6. The callout

One callout explains one step. It never appears twice for the same step.

- **Frame:** `assets/ui/callout_frame.png`, nine-slice with a border of 32 px, tinted `evoly`,
  6 px outside the thing it explains.
- **Shade:** four rectangles around the frame, `#081a1f` at 62 %. The simulation is paused.
- **Bubble:** `shell` with `ink` text, 348 px wide, radius 16 px, padding 18/20 px, as high as
  its text. 26 px from the frame. It stays inside the window by 16 px.
- **Pointer:** `assets/ui/callout_pointer.png` points north and is tinted `shell`; rotate it
  towards the frame and let it overlap the bubble by 1 px.
- **Button:** `ink` with `shell` text, so that the bubble has one clear way on. Enter and Space press
  it as well. A tour with several stops counts them at the bottom left ("1 of 4").
- An opaque bubble over a paused habitat is the one exception to "never text over the habitat".

| Step | Points at | Title | Text |
|---|---|---|---|
| 0, 1 of 4 | nursery | The nursery | Every Evoly is born here. Nobody tells them where to go: each one follows its own genes. |
| 0, 2 of 4 | refuge | The refuge | Here an Evoly is safe. Getting here in time is all that counts. |
| 0, 3 of 4 | lifespan bar | One lifespan | A generation lives for 20 seconds. This bar shows how much of it has passed. |
| 0, 4 of 4 | refuge counter | The cull | When the time is up, whoever is in the refuge has children. Everybody else dies. That is the whole rule. |
| 1 | Achievements in the menu | Your first achievement | Abiogenesis: the first generation is finished. Every milestone you reach is collected here. |
| 2, 1 of 2 | an Evoly | Look inside an Evoly | Click any Evoly to see what drives it. |
| 2, 2 of 2 | its genes | Genes steer | Its genes take turns, from top to bottom. Each one pushes it in one direction for a part of its life. |
| 3 | speeds, "Skip generations" | Evolution needs time | From now on you can run up to 100 times faster, or skip as many generations as you like and look at the result. |
| 4 | seed | The same seed, the same history | Every experiment starts from a seed. Type an old one to see exactly the same evolution again, or roll the die for a new one. You can now save and load, too. |
| 5 | "See all habitats" | A harder question | The Open Plain is mastered: everybody got home. Now choose where the next Evolies live. The spikes show how hard a habitat is. |
| 6 | groups Population, Mutation | How much children differ | Mutation is where everything new comes from. Too little and nothing changes, too much and nothing lasts. |
| 7 | groups Genome, Movement, the founders line | Take your Evolies further | Let genomes grow, and found a new experiment from a saved one: what your Evolies have learnt comes with them. |
| 8 | group Traits, settings code | Build your own question | Four traits now shape a life. Set how much each one counts. A settings code carries a whole experiment to a friend, and the habitat creator is open. |

## 7. Screens

- **First setup:** one habitat, large, and "Start experiment". No settings panel.
- **First experiment:** no sidebar with genes yet. A narrow panel names the goal and the
  result of the last generation. Speeds 1x, 3x, 5x.
- **Habitat picker:** a card per habitat (twelve built-in ones) and a panel for the chosen one. *Mastered*: medal and word
  in `kelp`. *Open*: picture and word. *Locked*: padlock instead of the map, level and name
  stay visible, and the panel says what opens it.
- **Paused:** the menu on the left; on the right "From the next generation on" with "Change
  habitat" and "Change settings".
- **Change settings:** the setup page with what may still change. A changed value has an
  `evoly` outline and "was 4". The button is "Apply changes".
- **Founders:** random or from a save. A save shows its habitat, the form its Evolies have
  reached, generations, survivors and motor genes.
- **Preserve:** a card at the foot of the sidebar, so that the words fit in every language. Preserved: `evoly`
  outline, jar, "Back to nature". Otherwise: leaf, "Preserve".
- **After an extinction:** the last save, or random founders. The box "Always, without asking"
  belongs there, because early lines die out often.

## 8. Languages

A label may take two lines; a button is at least 44 px high. These are drafts and need a
native speaker's eye.

| | Preserve | Back to nature | Change habitat | Founders from a save |
|---|---|---|---|---|
| `en` | Preserve | Back to nature | Change habitat | Founders from a save |
| `de` | Bewahren | Zurück zur Natur | Habitat wechseln | Gründer aus Spielstand |
| `fr` | Préserver | Retour à la nature | Changer d’habitat | Fondateurs d’une sauvegarde |
| `es` | Preservar | Volver a la naturaleza | Cambiar de hábitat | Fundadores de una partida |
| `it` | Preserva | Ritorno alla natura | Cambia habitat | Fondatori da un salvataggio |
| `pt` | Preservar | Voltar à natureza | Mudar de habitat | Fundadores de um registo |
| `nl` | Bewaren | Terug naar de natuur | Habitat wisselen | Stichters uit een opslag |
| `sv` | Bevara | Tillbaka till naturen | Byt habitat | Grundare från en sparning |
| `pl` | Zachowaj | Powrót do natury | Zmień siedlisko | Założyciele z zapisu |
| `uk` | Зберегти незмінною | Повернути природі | Змінити оселище | Засновники зі збереження |

## 9. The first experiment

It always runs with the seed `TIDEPOOL74`, so the callouts always meet the same scenes: the
table is in `docs/concept/15-the-game.md`. The Evoly shown in step 2 is the one that got home
in generation 1; wait for generation 2, when its four children are easy to click.

## 10. Open

Nothing at the moment. Where the game differs from the screens, `docs/concept/15-the-game.md`
("Decided") holds: the group "Life and record" (lifespan, ancestry) opens with step 6, and
the question after an extinction comes from the tenth extinction of an experiment on, from
step 7 and only if there is a save.

## 11. Pictures the game does not load

Checked against the code on 27 December 2026. `assets/` is compiled into the binary, so every
unused picture makes the game file larger.

**Meant for a place that exists already:**

| Picture | Where it belongs |
|---|---|
| `assets/icons/founders_random.png` | the card and the button "Random founders", in place of the open folder |
| `assets/icons/founders_saved.png` | the button that takes founders from the last save, after an extinction |
| `assets/icons/extinct.png` | the head of the question after an extinction |
| `assets/icons/change_habitat.png` | "Change habitat" in the pause menu |
| `assets/icons/population.png`, `assets/icons/ancestry.png` | the headings of the sidebar |
| `assets/icons/warning.png` | a notice that something failed; colour `ember` |
| `assets/icons/description.png` | the description of a habitat in the creator |
| `assets/evoly/sibling_ring.png`, `assets/icons/siblings.png` | the living siblings of the selected Evoly (section 1) |
| `assets/evoly/hover_ring.png` | the Evoly under the pointer, before a click |
| `perish.png` of every form | the cull: who is not in the refuge dissolves |
| the first three columns of `states.png`, `assets/evoly/effects` | exhausted, dazed, attacking, tar (section 1) |
| `assets/editor/outline_draw.png`, `outline_move.png`, `outline_erase.png` | the outline around a piece in the creator, one per tool |

**Waiting for something not built:** the badges `red_in_tooth_and_claw` and `panspermia`.

**Taken out on 27 December 2026.** Their sources are still in `docs/design/svg`, so any of them
can be exported again (128 px cells: twice the size of the drawing; icons: four times).

| Picture | Why |
|---|---|
| the sheets directly in `assets/evoly` | replaced by the form folders |
| `rest`, `lod`, `swim_tint` of every form | the game shows no resting pose and no dots from afar, and colours no Evoly by trait or founder |
| `bead`, `bead_active`, `bead_mutated`, `bead_new`, `strand`, `compass` of the genes | the sidebar shows genes as rows with arrows instead |
| the icons `habitat_mastered`, `count`, `gene`, `lock`, `music`, `screen`, `time`, and the editor's `handle` | no place in today's screens |

**Used, although a search for the file name finds nothing:** the frames of the habitat pieces
and the sheets of the form folders. `crates/game_app/src/plugins/art.rs` puts their names
together while the game runs.
