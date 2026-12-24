//! Plays the track `soundtrack.rs` asks for, fading between tracks, and the short
//! sounds that answer what the player does.
#![expect(clippy::needless_pass_by_value, reason = "Bevy system parameters are passed by value")]

use bevy::audio::Volume;
use bevy::prelude::*;

use crate::lab::{Lab, Playback};
use crate::shell::{Shell, UiAction};
use crate::soundtrack::{self, Cue, Mood, Track};

/// One track that is playing, and how far it has faded in: `0.0..=1.0`.
#[derive(Component)]
pub(crate) struct Voice {
    track: Track,
    gain: f32,
}

/// Starts the track the screen asks for unless it is playing already, lets it rise
/// and every other track fall, and removes those that have fallen silent.
pub(crate) fn play(
    mut commands: Commands,
    server: Res<AssetServer>,
    time: Res<Time>,
    shell: Res<Shell>,
    playback: Res<Playback>,
    lab: Option<Res<Lab>>,
    mut voices: Query<(Entity, &mut Voice, Option<&mut AudioSink>)>,
) {
    let mood = lab.map(|lab| Mood {
        paused: playback.paused,
        fast: playback.fast,
        seed: lab.experiment().config().seed,
    });
    let wanted = soundtrack::track(shell.screen, mood);
    let loudness = soundtrack::loudness(&shell.settings);
    let mut heard = false;
    for (entity, mut voice, sink) in &mut voices {
        let stays = voice.track == wanted;
        heard |= stays;
        voice.gain = soundtrack::faded(voice.gain, stays, time.delta_secs());
        if !stays && voice.gain <= 0.0 {
            commands.entity(entity).despawn();
        } else if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(voice.gain * loudness));
        }
    }
    if !heard {
        // A track that is fading out and is wanted again rises from where it is: no
        // track is ever started twice.
        commands.spawn((
            Voice { track: wanted, gain: 0.0 },
            AudioPlayer::new(server.load(wanted.path())),
            PlaybackSettings::LOOP.with_volume(Volume::SILENT),
        ));
    }
}

/// The sounds waiting to be played this frame.
#[derive(Resource, Default)]
pub(crate) struct Cues(Vec<Cue>);

impl Cues {
    /// Lets `action` be heard, if it has a sound.
    pub(crate) fn answer(&mut self, action: UiAction) {
        self.0.extend(soundtrack::cue(action));
    }

    pub(crate) fn push(&mut self, cue: Cue) {
        self.0.push(cue);
    }
}

/// The sounds, loaded once so that the first click is heard at once.
#[derive(Resource)]
pub(crate) struct Sounds(Vec<(Cue, Handle<AudioSource>)>);

pub(crate) fn load(mut commands: Commands, server: Res<AssetServer>) {
    let sounds = Cue::ALL.map(|cue| (cue, server.load(cue.path()))).into();
    commands.insert_resource(Sounds(sounds));
}

/// Plays what was asked for since the last frame; each sound removes itself when over.
pub(crate) fn sound(
    mut commands: Commands,
    mut cues: ResMut<Cues>,
    sounds: Res<Sounds>,
    shell: Res<Shell>,
) {
    let loudness = soundtrack::cue_loudness(&shell.settings);
    for cue in cues.0.drain(..) {
        let found = sounds.0.iter().find(|(known, _)| *known == cue);
        if let (Some((_, handle)), true) = (found, loudness > 0.0) {
            let settings = PlaybackSettings::DESPAWN.with_volume(Volume::Linear(loudness));
            commands.spawn((AudioPlayer::new(handle.clone()), settings));
        }
    }
}
