# Music and sound

**Status:** the six music tracks are in the game (`assets/music`, re-encoded to Ogg Vorbis;
`crates/game_app/src/soundtrack.rs` says which plays where). Five of the interface
sounds answer buttons (`assets/sounds`). The sounds at the cull and at total adaptation and a
track of its own after an extinction are not built.
The two tracks for watching a run are chosen by the seed (even or odd), not played in turn.

All of it is free for a commercial game. CC0 needs no credit; the one CC BY track does. The picks follow each author's description and tags, so listen before you commit.

| Where | Track | Author | Licence |
|---|---|---|---|
| Main menu, settings | [Calm Ambient 1 (Synthwave 4k)](https://opengameart.org/node/97098) | cynicmusic | CC0 |
| Watching a run | [Contemplation](https://opengameart.org/node/85636) | Joth | CC0 |
| Watching a run, second track | [Ambient Relaxing Loop](https://opengameart.org/content/ambient-relaxing-loop) | isaiah658 | CC0 |
| Fast-forward | [Mysterious Ambience (song21)](https://opengameart.org/comment/31114) | cynicmusic | CC0 |
| Habitat creator, setup | [Scientific](https://opengameart.org/content/scientific) | Alexandr Zhelanov | CC BY 4.0, credit needed |
| Paused, after an extinction | [Cathedral in the forest](https://opengameart.org/content/cathedral-in-the-forest-ambient-loop) | congusbongus | CC0 |
| Buttons, tools, toasts | [Interface Sounds](https://kenney.nl/assets/interface-sounds), 100 files | Kenney | CC0 |

## How to use it

- Fade between tracks over five seconds when the screen changes. Never restart a track that is already playing.
- Start at 80% overall, 60% music, 70% effects.
- Play one soft sound at the cull and one for total adaptation. Give single deaths no sound: there can be a hundred at once.
- Mute single effects during fast-forward.
- Keep a `CREDITS.md` with every track, its link and licence, also for CC0. Credit line for the CC BY track: "Scientific" by Alexandr Zhelanov, CC BY 4.0, opengameart.org/content/scientific.
