# The look of rEvolution

- Playable screens: <https://claude.ai/artifact/49LBDZxiqKySSnHHMES2X8>
- Design system: <https://claude.ai/artifact/2jtfe3SyZprSdzsTkjuZfg>
- Colours, type and spacing as data: `docs/design/tokens.json`
- How to build it in Bevy, and what is still open: `docs/design/bevy-guide.md`
- Music and sound: `docs/design/music.md`
- The next thirteen achievements: `docs/design/achievements.md`
- The app icon and Steam pictures: `docs/design/app-icon.md`
- The opening, seven levels, ten forms of the Evoly: `docs/design/the-game.md`
- The habitat creator, dropping and deleting habitats, the overlay: `docs/design/habitat-creator.md`
- The pause menu and the settings of a running experiment: `docs/design/pause-and-settings.md`
- Vector sources of every picture in `assets/`: `docs/design/svg`

rEvolution looks like a tide pool at night, seen from above. The habitat is dark water; Evolies are small amber larvae swimming home. Everything around the pool is quiet, so the crowd stays the brightest thing on the screen.

## Colour carries meaning

- `evoly` means **alive now**: the creatures, the primary button, the active gene, the playhead. Use it for nothing else.
- `shell` with `ink` text means **chosen**: the current tool, the chosen option of a setting, the running speed.
- `kelp` means survival, `spawn` means birth, `ember` means loss. Put a word or an icon beside each; never rely on the colour alone.
- Pages stand on `abyss`, the habitat on `water`, panels on `hull`. Secondary buttons are `lift`.
- Set text in `shell`, supporting text in `mist`. On `evoly`, `ember` and `shell` set text in `ink`.
- `line` is for dividers. Borders that mark a control or an empty slot use `edge`.
- Panels are opaque. Never lay text over the habitat; the run gives counters and details their own space.

## Type

- Fredoka (`display`) for titles, buttons and counters. Its round ends echo the Evolies. Weights 500 and 600 only.
- Atkinson Hyperlegible Next (`text`) for everything read closely. It keeps 0 and O, 1 and l apart, and has all umlauts.
- Sentence case everywhere. No text below 15 px at 100% UI scale.
- Both fonts lack arrow characters. Show directions with the gene arrow pictures, never with text arrows.

## Words

- Use the glossary: generation, habitat, nursery, refuge, cull, vitality. Compass directions, never left and right.
- Say what a number is: "37 of 100 in the refuge", "extinctions", "Range: 10 to 1,000."
- Never call a death a failure. "Nobody reached the refuge. New random founders take over."
- Buttons name the action: "Start experiment", "Until all survive", "Yes, reset".

## Layout

- At 1280 × 720 a run has a 52 px top bar, a 400 px sidebar and 104 px of controls below the habitat, which gets 880 × 495. The creator has a 66 px top bar, a 120 px tool rail and a 60 px bottom bar around a habitat of 1056 × 594. The habitat keeps 16:9; the panels keep their width times the UI scale.
- The sidebar shows the population. Selecting an Evoly swaps it for that Evoly; closing it swaps back.
- Use `radius-control` on controls, `radius-card` on cards and hints, `radius-panel` on large panels.
- Primary focus ring: 3 px `evoly`, 3 px away. On an `evoly` surface it is `shell`.

## Motion

- Evolies turn to a new heading within about ten frames, and their tail beats faster than when sheltered.
- Birth takes 0.6 seconds: an egg opens in the nursery. At the cull the screen holds for 1.6 seconds while the perished dissolve (not built yet, see `docs/design/bevy-guide.md`).
- Panels and menus do not animate in. The creatures are the animation. The one exception is the overlay that tells what happened to a habitat.

## Pictures

- Every sprite is drawn facing east. The game rotates it.
- Icons are 24 px, 2 px stroke, round ends, white; the game tints them.
- Badges are uneven discs with a coloured rim: `kelp` and `evoly` for adaptation, `ember` for loss, `silt` for deep time. A mastered habitat has the colour of its level. A locked one shows only a padlock.
