//! Plays the music and the effects through Bevy.
//!
//! [`crate::effects`] decides what is heard. Nothing here changes the game or its simulation, and
//! without a sound device everything else goes on.

use crate::effects::{Effect, Voices};
use crate::shell::{Playing, advance};
use crate::sounds::{RATE, Sound, Sounds};
use bevy::audio::{
    AudioSinkPlayback, ChannelCount, Decodable, PlaybackSettings, Sample, SampleRate, Source,
    Volume,
};
use bevy::prelude::*;
use bevy::time::Real;
use std::sync::Arc;
use std::time::Duration;

/// A sound that is ready to be played.
#[derive(Asset, TypePath)]
pub struct Track {
    samples: Arc<[i16]>,
    channels: ChannelCount,
    /// Whether it begins again at its end, without a gap.
    repeats: bool,
}

impl Track {
    fn new(sound: Sound, repeats: bool) -> Self {
        Self {
            channels: ChannelCount::new(sound.channels as u16).expect("checked while loading"),
            samples: sound.samples.into(),
            repeats,
        }
    }
}

impl Decodable for Track {
    type Decoder = Reader;

    fn decoder(&self) -> Reader {
        Reader {
            samples: self.samples.clone(),
            channels: self.channels,
            repeats: self.repeats,
            at: 0,
        }
    }
}

/// Reads a track from its start. It shares the samples, so repeating needs no second copy.
pub struct Reader {
    samples: Arc<[i16]>,
    channels: ChannelCount,
    repeats: bool,
    at: usize,
}

impl Iterator for Reader {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        if self.repeats && self.at == self.samples.len() {
            self.at = 0;
        }
        let sample = *self.samples.get(self.at)?;
        self.at += 1;
        Some(Sample::from(sample) / 32768.0)
    }
}

impl Source for Reader {
    /// The form never changes, so a repeat is not a place where the output starts anew.
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> SampleRate {
        const { SampleRate::new(RATE as u32).unwrap() }
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[derive(Resource)]
struct Speaker {
    /// In the order of [`Effect::ALL`], with their lengths.
    effects: Vec<(Handle<Track>, Duration)>,
    voices: Voices,
}

#[derive(Component)]
struct Music;

/// An effect that sounds, with its number in [`Voices`].
#[derive(Component)]
struct Voice(u64);

/// Pictures after the start of the music in which Bevy connects it with the sound device.
const CONNECTING: u32 = 3;

/// Lets the game be heard from [`start`] on.
pub fn plugin(app: &mut App) {
    let started = resource_exists::<Speaker>;
    app.add_systems(Update, play.after(advance).run_if(started));
}

/// Tells the game when there is no sound device. The app needs Bevy's output for sound.
pub fn find_device(app: &mut App) {
    let started = resource_exists::<Speaker>;
    app.add_systems(Update, look_for_device.after(play).run_if(started));
}

/// Bevy opens the device when the app is made, and connects each sound with it. A device that
/// disappears later leaves no trace there.
fn look_for_device(
    mut playing: ResMut<Playing>,
    music: Query<Has<AudioSink>, With<Music>>,
    mut pictures: Local<u32>,
) {
    if *pictures == CONNECTING {
        return;
    }
    *pictures += 1;
    if *pictures == CONNECTING && !music.iter().any(|connected| connected) {
        playing.0.no_sound_device();
    }
}

/// Prepares the sounds and starts the music. The world needs the asset [`Track`] and the game
/// first.
pub fn start(world: &mut World, sounds: Sounds) {
    let Sounds { music, effects } = sounds;
    let mut tracks = world.resource_mut::<Assets<Track>>();
    let music = tracks.add(Track::new(music, true));
    let effects = effects.into_iter().map(|sound| {
        let length = Duration::from_secs_f64(sound.seconds());
        (tracks.add(Track::new(sound, false)), length)
    });
    let speaker = Speaker {
        effects: effects.collect(),
        voices: Voices::default(),
    };
    let playing = world.resource::<Playing>();
    let volume = playing.0.settings().music_volume();
    let settings = PlaybackSettings {
        paused: volume.is_none(),
        volume: volume.map_or(Volume::SILENT, Volume::Linear),
        ..PlaybackSettings::ONCE
    };
    world.spawn((Music, AudioPlayer(music), settings));
    world.insert_resource(speaker);
}

/// Starts the effects of the picture that is shown next, and follows the player's settings.
fn play(
    mut commands: Commands,
    mut playing: ResMut<Playing>,
    mut speaker: ResMut<Speaker>,
    time: Res<Time<Real>>,
    mut music: Query<&mut AudioSink, (With<Music>, Without<Voice>)>,
    mut voices: Query<(Entity, &Voice, Option<&mut AudioSink>)>,
) {
    let game = &mut playing.0;
    let wanted = game.take_effects();
    // A paused sound is not mixed, and goes on from the same place.
    for mut sink in &mut music {
        match game.settings().music_volume() {
            Some(volume) => {
                sink.set_volume(Volume::Linear(volume));
                sink.play();
            }
            None => sink.pause(),
        }
    }
    let volume = game.settings().effects_volume().map(Volume::Linear);
    for (entity, _, sink) in &mut voices {
        match (volume, sink) {
            (Some(volume), Some(mut sink)) => sink.set_volume(volume),
            // Effects are off, or there is no device that could ever play it.
            _ => commands.entity(entity).despawn(),
        }
    }
    let Some(volume) = volume else {
        speaker.voices.stop();
        return;
    };
    let Speaker {
        effects,
        voices: limit,
    } = &mut *speaker;
    let length = |effect: Effect| effects[effect as usize].1;
    for start in limit.start(time.elapsed(), wanted, length) {
        for (entity, voice, _) in &voices {
            if Some(voice.0) == start.replaces {
                commands.entity(entity).try_despawn();
            }
        }
        let track = effects[start.effect as usize].0.clone();
        let settings = PlaybackSettings::DESPAWN.with_volume(volume);
        commands.spawn((Voice(start.number), AudioPlayer(track), settings));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::tests::{Desk, sounds};
    use bevy::audio::{AddAudioSource, AudioPlugin};

    fn count<T: Component>(desk: &mut Desk) -> usize {
        let world = desk.0.world_mut();
        world.query::<&T>().iter(world).count()
    }

    #[test]
    fn music_repeats_without_a_gap_and_effects_end() {
        let sound = || Sound {
            channels: 2,
            samples: vec![1, 2, 3, 4],
        };
        let read = |track: &Track| -> Vec<f32> {
            let samples = track.decoder().take(10);
            samples.map(|s| s * 32768.0).collect()
        };
        let music = Track::new(sound(), true);
        assert_eq!(read(&music), [1., 2., 3., 4., 1., 2., 3., 4., 1., 2.]);
        assert_eq!(read(&Track::new(sound(), false)), [1., 2., 3., 4.]);
        let reader = music.decoder();
        assert_eq!(reader.current_span_len(), None);
        assert_eq!(
            (reader.channels().get(), reader.sample_rate().get()),
            (2, 48_000)
        );
        let loudest = Sound {
            channels: 1,
            samples: vec![i16::MIN, i16::MAX],
        };
        let mut loudest = Track::new(loudest, false).decoder();
        assert!(loudest.all(|s| s.abs() <= 1.0));
    }

    /// "Mute while music plays" and "Effects without music", as far as a device is not needed.
    #[test]
    fn settings_decide_what_is_mixed() {
        let mut desk = Desk::new("volume");
        let mixed = |desk: &mut Desk| {
            let settings = desk.game().settings();
            [settings.music_volume(), settings.effects_volume()]
        };
        assert_eq!(mixed(&mut desk), [Some(1.0), Some(1.0)]);
        desk.press(KeyCode::KeyB);
        assert_eq!(mixed(&mut desk), [None, Some(1.0)]);
        desk.press(KeyCode::KeyB);
        assert_eq!(mixed(&mut desk), [Some(1.0), Some(1.0)]);
        desk.press(KeyCode::KeyV);
        assert_eq!(mixed(&mut desk), [None, None]);
        desk.press(KeyCode::KeyV);
        assert_eq!(mixed(&mut desk), [Some(1.0), Some(1.0)]);
    }

    /// "Reset" and "Rescue": there is one piece of music for the whole session, and an effect
    /// starts in the frame of its picture. This app has no device, so nothing may pile up.
    #[test]
    fn effects_start_with_their_picture_and_do_not_pile_up() {
        let mut desk = Desk::new("voices");
        // The effects that start in the frame of a key, and those that are left in the next one.
        let voices = |desk: &mut Desk, key| {
            desk.strike(key);
            let started = count::<Voice>(desk);
            desk.release(key);
            [started, count::<Voice>(desk)]
        };
        assert_eq!(voices(&mut desk, KeyCode::Digit4), [1, 0]);
        assert_eq!(desk.game().sim().walkers().len(), 1);
        for key in [KeyCode::KeyR, KeyCode::Space, KeyCode::F1, KeyCode::F1] {
            desk.press(key);
            assert_eq!(count::<Music>(&mut desk), 1);
        }
        desk.press(KeyCode::Space);
        // While the sound is off, an effect is neither started nor kept for later.
        desk.press(KeyCode::KeyV);
        assert_eq!(voices(&mut desk, KeyCode::Digit4), [0, 0]);
        assert_eq!(desk.game().sim().walkers().len(), 1);
        assert_eq!(voices(&mut desk, KeyCode::KeyV), [0, 0]);
        assert_eq!(voices(&mut desk, KeyCode::Digit8), [1, 0]);
    }

    /// The hash of each tick and the recording of a session in which much happens.
    fn session(mut desk: Desk, sound_keys: bool) -> (Vec<u64>, String) {
        let mut hashes = vec![];
        for frame in 0..600 {
            match frame {
                0 | 60 | 120 => desk.press(KeyCode::Digit4),
                200 | 210 => desk.press(KeyCode::Digit8),
                250 => desk.press(KeyCode::Digit6),
                300 | 330 | 360 if sound_keys => desk.press(KeyCode::KeyV),
                400 if sound_keys => desk.press(KeyCode::KeyB),
                300 | 330 | 360 | 400 => desk.frames(2), // as long as a key
                251..290 => desk.hold(&[KeyCode::Enter], 1),
                _ => desk.frames(1),
            }
            hashes.push(desk.game().sim().hash());
        }
        let text = desk.game().recording().to_text().unwrap();
        (hashes, text)
    }

    /// "Same inputs with and without sound", without a device. The test below adds one.
    #[test]
    fn sound_does_not_affect_the_simulation() {
        let silent = session(Desk::without_sound("none"), false);
        assert!(session(Desk::new("full"), false) == silent);
        assert!(session(Desk::new("keys"), true) == silent);
        let mut muted = Desk::new("off");
        muted.game().mute();
        assert!(session(muted, false) == silent);
    }

    /// The app with Bevy's own output. It would be heard on a real device.
    fn with_output(name: &str) -> Desk {
        assert!(
            std::env::var_os("ALSA_CONFIG_PATH").is_some(),
            "see docs/builds.md: this test needs a device that nobody hears"
        );
        Desk::with(name, |app| {
            app.add_plugins(AudioPlugin::default())
                .add_audio_source::<Track>();
            find_device(app);
            start(app.world_mut(), sounds());
        })
    }

    #[test]
    #[ignore = "needs a silent device: see docs/builds.md"]
    fn a_silent_device_plays_everything() {
        let mut desk = with_output("device");
        let music = |desk: &mut Desk| {
            let world = desk.0.world_mut();
            let mut query = world.query_filtered::<&AudioSink, With<Music>>();
            let sink = query.single(world).expect("the music has a device");
            (sink.is_paused(), sink.volume().to_linear())
        };
        assert_eq!(music(&mut desk), (false, 1.0));
        assert_eq!(desk.game().message(), None, "nothing is missing");
        desk.press(KeyCode::Digit4);
        // Down to half in the menu, from the next frame.
        for key in [KeyCode::Escape, KeyCode::ArrowDown, KeyCode::ArrowDown] {
            desk.press(key);
        }
        for key in [KeyCode::ArrowDown, KeyCode::Enter, KeyCode::ArrowDown] {
            desk.press(key);
        }
        for step in (5..10_u8).rev() {
            desk.press(KeyCode::ArrowLeft);
            let factor = (f32::from(step) / 10.0).powi(2);
            assert_eq!(music(&mut desk), (false, factor));
        }
        for _ in 0..5 {
            desk.press(KeyCode::ArrowRight);
        }
        desk.press(KeyCode::Escape);
        desk.press(KeyCode::Escape);
        desk.press(KeyCode::KeyB);
        assert!(music(&mut desk).0);
        desk.press(KeyCode::KeyB);
        assert!(!music(&mut desk).0);
        desk.press(KeyCode::KeyV);
        assert!(music(&mut desk).0);
        assert_eq!(count::<Voice>(&mut desk), 0);
        desk.press(KeyCode::KeyV);
        assert_eq!(music(&mut desk), (false, 1.0));
        desk.press(KeyCode::Digit8);
        std::thread::sleep(Duration::from_secs(2));
        desk.frames(2);
        assert_eq!(count::<Voice>(&mut desk), 0, "it ends by itself");

        // A refusal stops the oldest of eight others, here a long one. The clock of the test runs
        // only with the frames, so the catapult's sound first needs its time.
        desk.frames(60);
        let world = desk.0.world_mut();
        let now = world.resource::<Time<Real>>().elapsed();
        let mut speaker = world.resource_mut::<Speaker>();
        let mut others = Effect::ALL.to_vec();
        others.retain(|e| ![Effect::Refusal, Effect::Rescue, Effect::Loss].contains(e));
        let minute = |_| Duration::from_secs(60);
        let others = speaker.voices.start(now, others, minute);
        assert_eq!(others.len(), 8);
        let first = others[0].number;
        let mut music = world.query_filtered::<&AudioPlayer<Track>, With<Music>>();
        let track = music.single(world).unwrap().0.clone();
        let long = world.spawn(AudioPlayer(track)).id();
        desk.frames(1);
        let mut long = desk.0.world_mut().entity_mut(long);
        assert!(long.contains::<AudioSink>());
        let long = long.insert(Voice(first)).id();
        desk.frames(2);
        assert!(desk.0.world().get_entity(long).is_ok());
        desk.strike(KeyCode::Enter); // no tool is chosen
        assert!(desk.0.world().get_entity(long).is_err());
        assert_eq!(count::<Voice>(&mut desk), 1);
        desk.release(KeyCode::Enter);

        let silent = session(Desk::without_sound("device-none"), false);
        assert!(session(with_output("device-full"), false) == silent);
    }

    #[test]
    #[ignore = "needs a machine without a device: see docs/builds.md"]
    fn the_game_runs_without_a_device() {
        let mut desk = with_output("no-device");
        assert_eq!(count::<AudioSink>(&mut desk), 0, "there is a device");
        desk.frames(2);
        let said = "No sound device was found. The game goes on without sound.";
        assert_eq!(desk.game().message(), Some(said));
        let desk = with_output("no-device");
        let silent = session(Desk::without_sound("no-device-none"), false);
        assert!(session(desk, false) == silent);
    }
}
