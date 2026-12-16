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

        let library = app.window.global::<Library>();

        let music_player = Rc::clone(&app.music_player);
        library.on_get_track(move |id| {
            let music_player = music_player.borrow();

            let id = SlotKey::into_key(id);
            let track = music_player.get_track(id);

            to_track_item(id, track)
        });

        let music_player = Rc::clone(&app.music_player);
        library.on_get_release(move |id| {
            let music_player = music_player.borrow();

            let id = SlotKey::into_key(id);
            let release = music_player.get_release(id);

            to_release_item(id, release, &music_player)
        });

        let music_player = Rc::clone(&app.music_player);
        library.on_get_artist(move |id| {
            let music_player = music_player.borrow();

            let id = SlotKey::into_key(id);
            let artist = music_player.get_artist(id);

            to_artist_item(id, artist, &music_player)
        });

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
        self.on_track_selected();
        self.on_toggle_playback_button_pressed();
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
                    let tracks = map_tracks(music_player.tracks());
                    window.set_tracks(slint::ModelRc::new(tracks));
                    let releases = map_releases(music_player.releases());
                    window.set_releases(slint::ModelRc::new(releases));
                    let artists = map_artists(music_player.artists());
                    window.set_artists(slint::ModelRc::new(artists));
                }
                None => {
                    // TODO: Add error message for case filedialog fails.
                }
            }
        });
    }

    fn on_track_selected(&mut self) {
        let music_player = Rc::clone(&self.music_player);

        self.window.on_track_selected(move |track: TrackItem| {
            let mut music_player = music_player.borrow_mut();

            let track_id = SlotKey::into_key(track.data.id);

            // TODO: Add warning for case playback fails.
            let _ = music_player.play_track(track_id);
        });
    }

    fn on_toggle_playback_button_pressed(&mut self) {
        let music_player = Rc::clone(&self.music_player);

        self.window.on_toggle_playback_button_pressed(move || {
            let mut music_player = music_player.borrow_mut();

            music_player.toggle_playback();
        })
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

fn to_track_data(id: TrackID, track: &Track) -> TrackData {
    TrackData {
        id: id.into(),
        title: track.title().to_string().into(),
        duration: track.duration().as_secs_f32(),
    }
}

fn to_track_item(id: TrackID, track: &Track) -> TrackItem {
    TrackItem {
        data: to_track_data(id, track),
    }
}

fn to_release_data(id: ReleaseID, release: &Release) -> ReleaseData {
    ReleaseData {
        id: id.into(),
        name: release.name().to_string().into(),
    }
}

fn to_release_item(id: ReleaseID, release: &Release, music_player: &MusicPlayer) -> ReleaseItem {
    ReleaseItem {
        data: to_release_data(id, release),
        tracks: slint::ModelRc::from(
            music_player
                .get_tracks(release.tracks())
                .map(|track| to_track_data(track.0, track.1))
                .collect::<Vec<TrackData>>()
                .as_slice(),
        ),
    }
}

fn to_artist_data(id: ArtistID, artist: &Artist) -> ArtistData {
    ArtistData {
        id: id.into(),
        name: artist.name().to_string().into(),
    }
}

fn to_artist_item(id: ArtistID, artist: &Artist, music_player: &MusicPlayer) -> ArtistItem {
    ArtistItem {
        data: to_artist_data(id, artist),
        releases: slint::ModelRc::from(
            music_player
                .get_releases(artist.releases())
                .map(|release| to_release_data(release.0, release.1))
                .collect::<Vec<ReleaseData>>()
                .as_slice(),
        ),
    }
}

// TODO: Write efficient mapper. Current mapper duplicates tracks on every release, releases on every artist, etc.
fn map_tracks<'a>(tracks: impl Iterator<Item = (TrackID, &'a Track)>) -> VecModel<TrackData> {
    tracks.map(|(id, track)| to_track_data(id, track)).collect()
}

fn map_releases<'a>(
    releases: impl Iterator<Item = (ReleaseID, &'a Release)>,
) -> VecModel<ReleaseData> {
    releases
        .map(|(id, release)| to_release_data(id, release))
        .collect()
}

fn map_artists<'a>(artists: impl Iterator<Item = (ArtistID, &'a Artist)>) -> VecModel<ArtistData> {
    artists
        .map(|(id, artist)| to_artist_data(id, artist))
        .collect()
}
