# Credits

Everything rEvolution is made of, with where it comes from and under which licence it is
used. The game shows the same names under Settings, "Credits and licence"
(`crates/game_app/src/shell/credits.rs`); a test keeps this file, that screen and the
workspace's dependencies together. Adding a crate, a font, a picture, a sound or a tool
means adding it here in the same commit - see the `credits` skill. The game links to
<https://github.com/BentBr/rEvolution>, where this file and the `LICENSE` are.

## Made by

| Who | What |
|---|---|
| [Slothlike](https://slothlike.eu) - Bent Brüggemann - hello@slothlike.eu | Idea, design, design decisions, direction, review |

Built with Claude and Claude Code (Anthropic): code, tests and documentation, written with
the author.

## Design and graphics

| What | Where | From | Licence |
|---|---|---|---|
| Badges of the achievements | `assets/badges` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Outlines and handles of the habitat creator | `assets/editor` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| The Evolies in ten forms, their states and effects | `assets/evoly` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Gene arrows | `assets/genes` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Ground, nursery, refuge, barrier, impediment and tar pit | `assets/habitat` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Icons | `assets/icons` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Levels of the habitats | `assets/levels` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Frame and pointer of the callout, films of the overlay, frame of a dropped file | `assets/ui` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Wordmark | `assets/logo` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Flags of the languages (simplified: Spain without its arms, Portugal with a plain emblem) | `assets/flags` | Drawn with Claude Code (Anthropic) for rEvolution; the flags themselves are in the public domain | part of rEvolution |
| Window icon | `assets/icon` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Application icons for Windows, macOS and Steam | `packaging/icon`, `packaging/steam` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| The look as a whole: colours, type, layout | `docs/design` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |

Designed by Bent Brüggemann with Claude Design. The vector sources of every picture are in
`docs/design/svg`.

## Fonts

| Font | Where | By | Licence |
|---|---|---|---|
| [Fredoka](https://github.com/hafontia/Fredoka-One) | `assets/fonts` | The Fredoka Project Authors | SIL Open Font License 1.1 (`assets/fonts/Fredoka-OFL.txt`) |
| [Atkinson Hyperlegible Next](https://github.com/googlefonts/atkinson-hyperlegible-next) | `assets/fonts` | The Atkinson Hyperlegible Next Project Authors | SIL Open Font License 1.1 (`assets/fonts/AtkinsonHyperlegibleNext-OFL.txt`) |
| [Nunito](https://github.com/googlefonts/nunito) - four weights cut from the variable font, for Ukrainian and Polish and for the names of the languages | `assets/fonts` | The Nunito Project Authors | SIL Open Font License 1.1 (`assets/fonts/Nunito-OFL.txt`) |

## Music and sound

The music is in `assets/music`. Every file was re-encoded from the author's file to Ogg
Vorbis (44.1 kHz, quality 3) and is otherwise unchanged. The sounds of the buttons are in
`assets/sounds` - and the sound of an unlocked achievement with them -: six files of [Interface Sounds](https://opengameart.org/content/interface-sounds)
by Kenney (kenney.nl), CC0 1.0, unchanged but for their names (`click_001`, `back_001`,
`tick_001`, `toggle_001`, `confirmation_001`, `confirmation_002`).

| Track | File | Plays | Author | Licence |
|---|---|---|---|---|
| [Calm Ambient 1 (Synthwave 4k)](https://opengameart.org/node/97098) | `assets/music/menu.ogg` | main menu and its pages | cynicmusic, pixelsphere.org | CC0 1.0 |
| [Contemplation](https://opengameart.org/node/85636) | `assets/music/run-1.ogg` | watching an experiment (even seed) | Joth | CC0 1.0 |
| [Ambient Relaxing Loop](https://opengameart.org/content/ambient-relaxing-loop) | `assets/music/run-2.ogg` | watching an experiment (odd seed) | isaiah658 | CC0 1.0 |
| [Mysterious Ambience (song21)](https://opengameart.org/comment/31114) | `assets/music/fast-forward.ogg` | fast-forward | cynicmusic, pixelsphere.org | CC0 1.0 (one of the licences the author offers) |
| [Scientific](https://opengameart.org/content/scientific) | `assets/music/workshop.ogg` | setup and habitat creator | Alexandr Zhelanov | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) - credit needed |
| [Cathedral in the forest](https://opengameart.org/content/cathedral-in-the-forest-ambient-loop) | `assets/music/still.ogg` | paused | congusbongus | CC0 1.0 |

Credit line for the CC BY track: "Scientific" by Alexandr Zhelanov, CC BY 4.0,
opengameart.org/content/scientific - re-encoded.

## Built with

| What | Used for | Licence |
|---|---|---|
| [Rust](https://www.rust-lang.org) | the language and its standard library | MIT or Apache-2.0 |
| [Bevy](https://bevyengine.org) (`bevy`) | window, rendering, input, interface | MIT or Apache-2.0 |
| `rayon` | simulating a generation on all cores | MIT or Apache-2.0 |
| `serde` | reading and writing every stored type | MIT or Apache-2.0 |
| `serde_json` | settings and custom habitats | MIT or Apache-2.0 |
| `postcard` | the binary format of saves and achievements | MIT or Apache-2.0 |
| `flate2` | compressing saves and achievements | MIT or Apache-2.0 |
| `chrono` | the moment an achievement was unlocked | MIT or Apache-2.0 |
| `dirs` | finding the home folder | MIT or Apache-2.0 |
| `thiserror` | error types | MIT or Apache-2.0 |
| `toml` | the translation files | MIT or Apache-2.0 |
| [`bevy_embedded_assets`](https://github.com/vleue/bevy_embedded_assets) | compiles pictures and fonts into the binary | MIT or Apache-2.0 |
| [`sys-locale`](https://github.com/1Password/sys-locale) | the language of the operating system, for the first start | MIT or Apache-2.0 |
| [`steamworks`](https://github.com/Noxime/steamworks-rs) | talks to Steam: achievements and the Workshop (only in the build for Steam; it brings Valve's Steamworks SDK library, under Valve's own terms) | MIT or Apache-2.0 |
| [`arboard`](https://github.com/1Password/arboard) | pasting a seed from the clipboard | MIT OR Apache-2.0 |
| [`winit`](https://github.com/rust-windowing/winit) | the window's icon (Bevy opens its windows with it) | Apache-2.0 |
| [`winresource`](https://github.com/BenjaminRi/winresource) | the icon of the Windows executable (build time only) | MIT |
| `cargo_metadata` | the repository's architecture tests (not part of the game) | MIT |

These crates bring further crates with them; `cargo tree` lists them all, and each keeps
its own licence.

## Licence of rEvolution

Business Source License 1.1, see `LICENSE`: free for personal, non-commercial use. Each
release becomes available under the Apache License 2.0 four years after its publication.
