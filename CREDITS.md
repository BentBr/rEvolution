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
| Bent Brüggemann | Idea, design, design decisions, direction, review |
| Claude and Claude Code (Anthropic) | Code, tests and documentation, written with the author |

## Design and graphics

| What | Where | From | Licence |
|---|---|---|---|
| Badges of the achievements | `assets/badges` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Outlines and handles of the habitat creator | `assets/editor` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| The Evolies: swimming, sheltered, resting, hatching, perishing | `assets/evoly` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Gene arrows, beads and compass | `assets/genes` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Ground, nursery, refuge, barrier and impediment | `assets/habitat` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
| Icons | `assets/icons` | Claude Design (Anthropic), made for rEvolution | part of rEvolution |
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

None yet: the game is silent. `docs/design/music.md` lists the tracks chosen for it; each
gets its line here, with link and licence, in the commit that adds its file. One of them
(CC BY 4.0) must be credited by name.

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
| [`arboard`](https://github.com/1Password/arboard) | pasting a seed from the clipboard | MIT OR Apache-2.0 |
| [`winit`](https://github.com/rust-windowing/winit) | the window's icon (Bevy opens its windows with it) | Apache-2.0 |
| [`winresource`](https://github.com/BenjaminRi/winresource) | the icon of the Windows executable (build time only) | MIT |
| `cargo_metadata` | the repository's architecture tests (not part of the game) | MIT |

These crates bring further crates with them; `cargo tree` lists them all, and each keeps
its own licence.

## Licence of rEvolution

Business Source License 1.1, see `LICENSE`: free for personal, non-commercial use. Each
release becomes available under the Apache License 2.0 four years after its publication.
