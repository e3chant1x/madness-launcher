use crate::api::base_dir;
use rodio::{Decoder, OutputStream, Sink, Source};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy)]
pub enum SfxEvent { Click, Notify, GameLaunch, IceCrack, IceShatter }

pub enum AudioCmd {
    Sfx(SfxEvent),
    PlayTrack(PathBuf),
    Pause,
    Resume,
    SetVolume(f32),
    SetSpeed(f32),
    SetBass(f32),
}

#[derive(Clone, Debug)]
pub struct TrackEntry {
    pub title: String,
    pub path: PathBuf,
}

#[derive(Default)]
pub struct MusicSharedState {
    pub playlist: Vec<TrackEntry>,
    pub current_idx: usize,
    pub is_playing: bool,
    pub muted: bool,
    pub volume: f32,
    pub speed: f32,
    pub bass_boost: f32,
    pub sfx_volume: f32,
    pub play_in_game_bg: bool,
}

#[derive(Clone)]
pub struct AudioEngine {
    tx: Sender<AudioCmd>,
    pub state: Arc<Mutex<MusicSharedState>>,
}

fn scan_all_music_tracks() -> Vec<TrackEntry> {
    let mut tracks = Vec::new();
    // 1. Пользовательская папка музыки
    for dir in [base_dir().join("music"), PathBuf::from("assets/music")] {
        if let Ok(rd) = fs::read_dir(&dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if let Some(ext) = p.extension().and_then(|s| s.to_str()) {
                    if matches!(ext.to_ascii_lowercase().as_str(), "ogg" | "mp3" | "wav" | "flac") {
                        let title = p.file_stem().and_then(|s| s.to_str()).unwrap_or("Track").to_owned();
                        tracks.push(TrackEntry { title, path: p });
                    }
                }
            }
        }
    }
    // 2. Оригинальные саундтреки Minecraft из кэша assets/indexes/*.json (C418, Lena Raine и др.)
    let indexes_dir = base_dir().join("assets/indexes");
    let objects_dir = base_dir().join("assets/objects");
    if let Ok(rd) = fs::read_dir(&indexes_dir) {
        if let Some(idx_file) = rd.flatten().map(|e| e.path()).find(|p| p.extension().and_then(|s| s.to_str()) == Some("json")) {
            if let Ok(raw) = fs::read_to_string(&idx_file) {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                    if let Some(objs) = val.get("objects").and_then(|o| o.as_object()) {
                        for (key, meta) in objs {
                            if key.contains("sounds/music/") && key.ends_with(".ogg") {
                                if let Some(hash) = meta.get("hash").and_then(|h| h.as_str()) {
                                    if hash.len() >= 2 {
                                        let obj_path = objects_dir.join(&hash[..2]).join(hash);
                                        if obj_path.is_file() {
                                            let raw_name = Path::new(key).file_stem().and_then(|s| s.to_str()).unwrap_or("MC Music");
                                            let pretty = raw_name.replace('_', " ");
                                            if !tracks.iter().any(|t| t.title.eq_ignore_ascii_case(&pretty)) {
                                                tracks.push(TrackEntry { title: pretty, path: obj_path });
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    tracks.sort_by(|a, b| a.title.cmp(&b.title));
    tracks
}

impl Default for AudioEngine {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel::<AudioCmd>();
        let playlist = scan_all_music_tracks();
        let state = Arc::new(Mutex::new(MusicSharedState {
            playlist,
            current_idx: 0,
            is_playing: false,
            muted: false,
            volume: 0.45,
            speed: 1.0,
            bass_boost: 0.5,
            sfx_volume: 0.75,
            play_in_game_bg: false,
        }));
        let st_bg = Arc::clone(&state);

        thread::spawn(move || {
            let Ok((_stream, handle)) = OutputStream::try_default() else { return };
            let mut music_sink: Option<Sink> = None;

            while let Ok(cmd) = rx.recv() {
                match cmd {
                    AudioCmd::Sfx(ev) => {
                        if let Ok(sink) = Sink::try_new(&handle) {
                            match ev {
                                SfxEvent::Click => sink.append(rodio::source::SineWave::new(520.0).take_duration(Duration::from_millis(24)).amplify(0.08)),
                                SfxEvent::Notify => {
                                    sink.append(rodio::source::SineWave::new(587.33).take_duration(Duration::from_millis(75)).amplify(0.14));
                                    sink.append(rodio::source::SineWave::new(880.00).take_duration(Duration::from_millis(120)).amplify(0.16));
                                }
                                SfxEvent::GameLaunch => {
                                    sink.append(rodio::source::SineWave::new(110.0).take_duration(Duration::from_millis(380)).amplify(0.22));
                                    sink.append(rodio::source::SineWave::new(220.0).take_duration(Duration::from_millis(380)).amplify(0.16));
                                }
                                SfxEvent::IceCrack => {
                                    sink.append(rodio::source::SineWave::new(3100.0).take_duration(Duration::from_millis(14)).amplify(0.09));
                                    sink.append(rodio::source::SineWave::new(4200.0).take_duration(Duration::from_millis(18)).amplify(0.07));
                                }
                                SfxEvent::IceShatter => {
                                    sink.append(rodio::source::SineWave::new(3600.0).take_duration(Duration::from_millis(12)).amplify(0.08));
                                    sink.append(rodio::source::SineWave::new(4800.0).take_duration(Duration::from_millis(15)).amplify(0.06));
                                    sink.append(rodio::source::SineWave::new(5400.0).take_duration(Duration::from_millis(12)).amplify(0.05));
                                }
                            }
                            sink.detach();
                        }
                    }
                    AudioCmd::PlayTrack(path) => {
                        if let Some(old) = music_sink.take() { old.stop(); }
                        if let Ok(file) = File::open(&path) {
                            if let Ok(dec) = Decoder::new(BufReader::new(file)) {
                                if let Ok(sink) = Sink::try_new(&handle) {
                                    let (vol, muted) = { let s = st_bg.lock().unwrap_or_else(|e| e.into_inner()); (s.volume, s.muted) };
                                    sink.set_volume(if muted { 0.0 } else { vol });
                                    sink.append(dec.repeat_infinite());
                                    sink.play();
                                    music_sink = Some(sink);
                                    if let Ok(mut s) = st_bg.lock() { s.is_playing = true; }
                                }
                            }
                        }
                    }
                    AudioCmd::Pause => {
                        if let Some(ref s) = music_sink { s.pause(); }
                        if let Ok(mut st) = st_bg.lock() { st.is_playing = false; }
                    }
                    AudioCmd::Resume => {
                        if let Some(ref s) = music_sink { s.play(); }
                        if let Ok(mut st) = st_bg.lock() { st.is_playing = true; }
                    }
                    AudioCmd::SetVolume(v) => {
                        if let Some(ref s) = music_sink { s.set_volume(v.clamp(0.0, 1.0)); }
                    }
                    AudioCmd::SetSpeed(sp) => {
                        if let Some(ref s) = music_sink { s.set_speed(sp.clamp(0.2, 2.5)); }
                    }
                    AudioCmd::SetBass(b) => {
                        if let Some(ref s) = music_sink {
                            let vol = { let st = st_bg.lock().unwrap_or_else(|e| e.into_inner()); if st.muted { 0.0 } else { st.volume * (0.85 + b * 0.3) } };
                            s.set_volume(vol.clamp(0.0, 1.0));
                        }
                    }
                }
            }
        });
        Self { tx, state }
    }
}

impl AudioEngine {
    pub fn play(&self, ev: SfxEvent) { let _ = self.tx.send(AudioCmd::Sfx(ev)); }

    pub fn toggle_play_pause(&self) {
        let (playing, track_path) = {
            let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            (st.is_playing, st.playlist.get(st.current_idx).map(|t| t.path.clone()))
        };
        if playing {
            let _ = self.tx.send(AudioCmd::Pause);
        } else if let Some(p) = track_path {
            let _ = self.tx.send(AudioCmd::PlayTrack(p));
        }
    }

    pub fn next_track(&self) {
        let path = {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.playlist.is_empty() { return; }
            st.current_idx = (st.current_idx + 1) % st.playlist.len();
            Some(st.playlist[st.current_idx].path.clone())
        };
        if let Some(p) = path { let _ = self.tx.send(AudioCmd::PlayTrack(p)); }
    }

    pub fn prev_track(&self) {
        let path = {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.playlist.is_empty() { return; }
            st.current_idx = if st.current_idx == 0 { st.playlist.len() - 1 } else { st.current_idx - 1 };
            Some(st.playlist[st.current_idx].path.clone())
        };
        if let Some(p) = path { let _ = self.tx.send(AudioCmd::PlayTrack(p)); }
    }

    pub fn set_speed(&self, sp: f32) {
        if let Ok(mut st) = self.state.lock() { st.speed = sp.clamp(0.2, 2.5); }
        let _ = self.tx.send(AudioCmd::SetSpeed(sp));
    }
    pub fn reload_tracks(&self) { let f = scan_all_music_tracks(); if let Ok(mut s) = self.state.lock() { s.playlist = f; s.current_idx = 0; } }
    pub fn set_bass(&self, b: f32) {
        if let Ok(mut st) = self.state.lock() { st.bass_boost = b.clamp(0.0, 1.0); }
        let _ = self.tx.send(AudioCmd::SetBass(b));
    }
    pub fn set_volume(&self, v: f32) {
        let actual = {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            st.volume = v.clamp(0.0, 1.0);
            if st.muted { 0.0 } else { st.volume }
        };
        let _ = self.tx.send(AudioCmd::SetVolume(actual));
    }

    pub fn toggle_mute(&self) {
        let vol = {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            st.muted = !st.muted;
            if st.muted { 0.0 } else { st.volume }
        };
        let _ = self.tx.send(AudioCmd::SetVolume(vol));
    }

    pub fn on_game_launch(&self) {
        let bg = self.state.lock().unwrap_or_else(|e| e.into_inner()).play_in_game_bg;
        if !bg {
            let _ = self.tx.send(AudioCmd::Pause);
        }
    }
}
