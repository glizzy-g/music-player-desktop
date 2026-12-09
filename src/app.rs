use rfd::FileDialog;
use slint::VecModel;
use slotmap::KeyData;
use std::{cell::RefCell, rc::Rc};

use music_player::*;

slint::include_modules!();

pub struct App {
    window: MainWindow,
    music_player: Rc<RefCell<MusicPlayer>>,
}

impl App {
    pub fn new() -> Result<Self, slint::PlatformError> {
        let app = Self {
            window: MainWindow::new()?,
            music_player: Rc::new(RefCell::new(MusicPlayer::new())),
        };

        Ok(app)
    }
}

impl App {
    pub fn init(&mut self) -> Result<(), slint::PlatformError> {
        self.add_handlers();

        self.window.run()
    }

    fn add_handlers(&mut self) {
        self.on_scan_folder_button_pressed();
        self.on_toggle_playback_button_pressed();
        self.on_track_selected();
        self.on_release_selected();
        self.on_progress_update_requested();
    }

    fn on_scan_folder_button_pressed(&mut self) {
        let window = self.window.as_weak();
        let music_player = Rc::clone(&self.music_player);

        self.window.on_scan_folder_button_pressed(move || {
            let window = window.upgrade().unwrap();
            let mut music_player = music_player.borrow_mut();

            let sel = FileDialog::new().pick_folder();

            match sel {
                Some(path) => {
                    // TODO: Add error message for case scan fails.
                    let _ = music_player.scan(&path);
                    let tracks = map_tracks(music_player.get_tracks());
                    window.set_tracks(slint::ModelRc::new(tracks));
                    let releases = map_releases(music_player.get_releases());
                    window.set_releases(slint::ModelRc::new(releases));
                }
                None => {
                    // TODO: Add error message for case filedialog fails.
                }
            }
        });
    }

    fn on_toggle_playback_button_pressed(&mut self) {
        let music_player = Rc::clone(&self.music_player);

        self.window.on_toggle_playback_button_pressed(move || {
            let mut music_player = music_player.borrow_mut();

            music_player.toggle_playback();
        })
    }

    fn on_track_selected(&mut self) {
        let window = self.window.as_weak();
        let music_player = Rc::clone(&self.music_player);

        self.window.on_track_selected(move || {
            let window = window.upgrade().unwrap();
            let mut music_player = music_player.borrow_mut();

            let track_id = SlotKey::into_key(window.get_selected_track_id());

            // TODO: Add warning for case playback fails.
            let _ = music_player.play_track(track_id);
        });
    }

    fn on_release_selected(&mut self) {
        let window = self.window.as_weak();
        let music_player = Rc::clone(&self.music_player);

        self.window.on_release_selected(move || {
            let window = window.upgrade().unwrap();
            let music_player = music_player.borrow_mut();

            let release_id = SlotKey::into_key(window.get_selected_release_id());
            let release = music_player.get_release(release_id);

            let tracks = map_tracks(tracks_from_ids(&music_player, release.get_tracks()));
            window.set_selected_release_tracks(slint::ModelRc::new(tracks));
        });
    }

    fn on_progress_update_requested(&mut self) {
        let window = self.window.as_weak();
        let music_player = Rc::clone(&self.music_player);

        self.window.on_progress_update_requested(move || {
            let window = window.upgrade().unwrap();
            let music_player = music_player.borrow_mut();

            if let Some(track_id) = music_player.currently_playing() {
                let track = music_player.get_track(track_id);
                let position = music_player.position().as_secs_f32();
                let duration = track.duration().as_secs_f32();
                let progress = position / duration;

                window.set_playback_progress(progress);
            } else {
                window.set_playback_active(false);
            }
        });
    }
}

impl<K: slotmap::Key> From<K> for SlotKey {
    fn from(key: K) -> Self {
        let raw = key.data().as_ffi();
        SlotKey {
            high: (raw >> 32) as i32,
            low: raw as i32,
        }
    }
}

impl SlotKey {
    pub fn into_key<K>(self) -> K
    where
        K: slotmap::Key + From<KeyData>,
    {
        let raw = ((self.high as u64) << 32) | (self.low as u64 & 0xFFFF_FFFF);
        K::from(KeyData::from_ffi(raw))
    }
}

fn tracks_from_ids<'a>(
    music_player: &'a MusicPlayer,
    track_ids: &'a [TrackID],
) -> impl Iterator<Item = (TrackID, &'a Track)> {
    track_ids
        .iter()
        .map(|id| (*id, music_player.get_track(*id)))
}

fn map_tracks<'a>(tracks: impl Iterator<Item = (TrackID, &'a Track)>) -> VecModel<TrackItem> {
    tracks
        .map(|(id, track)| TrackItem {
            id: id.into(),
            name: track.title().to_string().into(),
            length: track.duration().as_secs_f32(),
        })
        .collect()
}

fn map_releases<'a>(
    releases: impl Iterator<Item = (ReleaseID, &'a Release)>,
) -> VecModel<ReleaseItem> {
    releases
        .map(|(id, release)| ReleaseItem {
            id: id.into(),
            name: release.name().to_string().into(),
            tracks: slint::ModelRc::from(
                release
                    .get_tracks()
                    .iter()
                    .map(|id| (*id).into())
                    .collect::<Vec<SlotKey>>()
                    .as_slice(),
            ),
        })
        .collect()
}
