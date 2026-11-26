//! Library › Local: the music found in the music folder (see `crate::local`), as albums and
//! as one list of songs, and Settings › General › Local music. The page itself is drawn with
//! the Library's other tabs in `pages.rs`; what it shows is kept here.

use egui::Ui;

use super::pages::{setting_row, settings_section};
use super::widgets::pill;
use crate::model::{Card, Track};
use crate::theme::icon;

/// How Library › Local lists the music.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(super) enum View {
    /// Album cards, which open the album's page.
    #[default]
    Albums,
    /// Every song in one list.
    Songs,
}

/// What the tab shows, worked out again whenever the library changes (while it scans, and when
/// the folder is scanned again).
#[derive(Default)]
pub(super) struct State {
    pub(super) view: View,
    /// `crate::local::looks()` as of what's kept below.
    looks: Option<u64>,
    pub(super) cards: Vec<Card>,
    pub(super) songs: Vec<Track>,
}

impl State {
    /// Work out what to show from the library as it is now, if it changed since last time.
    pub(super) fn refresh(&mut self) {
        self.refresh_with(crate::local::looks(), crate::local::snapshot);
    }

    /// `refresh` for the library as of `looks`, whose contents `snapshot` gives: asked for only
    /// when `looks` isn't what's kept.
    fn refresh_with(&mut self, looks: u64, snapshot: impl FnOnce() -> std::sync::Arc<crate::local::Snapshot>) {
        if self.looks == Some(looks) {
            return;
        }
        let snapshot = snapshot();
        self.cards = crate::local::cards(&snapshot);
        self.songs = crate::local::songs(&snapshot);
        self.looks = Some(looks);
    }
}

/// The line under the tab's buttons: how far a scan is, or what the music is.
pub(super) fn note(status: crate::local::Status, albums: usize, songs: usize) -> String {
    if status.scanning {
        crate::tr!("nav-local-scanning", seen = status.seen, total = status.total)
    } else if songs == 0 {
        String::new()
    } else {
        crate::tr!("nav-local-found", albums = albums, songs = songs)
    }
}

/// Settings › General › Local music: which folder is watched.
pub(super) fn settings(ui: &mut Ui) {
    settings_section(ui, crate::tr!("settings-local-music"), None, Some(crate::tr!("settings-local-music-note")), |ui| {
        let folder = crate::local::folder().display().to_string();
        setting_row(ui, crate::tr!("settings-music-folder"), Some(&folder), |ui| {
            if pill(ui, crate::tr!("settings-change"), None, false).clicked() {
                crate::local::pick_folder(ui.ctx());
            }
            ui.add_space(6.0);
            if pill(ui, crate::tr!("settings-open"), Some(icon::FOLDER_OPEN), false).clicked() {
                crate::local::open_folder();
            }
            ui.add_space(6.0);
            if pill(ui, crate::tr!("nav-local-rescan"), None, false).clicked() {
                crate::local::scan();
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local::Status;

    #[test]
    fn the_note_says_how_far_a_scan_is_or_what_was_found() {
        let idle = Status { scanning: false, seen: 0, total: 0 };
        assert_eq!(note(idle, 0, 0), "", "nothing found: the page says so itself");
        let scanning = Status { scanning: true, seen: 120, total: 5000 };
        assert!(note(scanning, 0, 0).contains("120") && note(scanning, 0, 0).contains("5000"));
        let found = note(idle, 3, 50);
        assert!(found.contains('3') && found.contains("50"), "{found}");
    }

    #[test]
    fn the_tab_works_out_its_lists_only_when_the_library_changed() {
        use crate::local::{build, Tags};
        let calls = std::cell::Cell::new(0);
        let songs = |n: usize| {
            let files: Vec<_> = (0..n).map(|i| (std::path::PathBuf::from(format!("/m/a/{i}.mp3")), Tags { title: format!("t{i}"), album: "A".into(), album_artist: "X".into(), codec: "mp3".into(), ..Tags::default() })).collect();
            std::sync::Arc::new(build(&files, std::path::Path::new("/covers")))
        };
        let mut state = State::default();
        assert!(state.looks.is_none());
        state.refresh_with(1, || {
            calls.set(calls.get() + 1);
            songs(2)
        });
        assert_eq!((state.songs.len(), state.cards.len(), calls.get()), (2, 1, 1));
        // The same look: what's kept stays, and the library isn't asked.
        state.refresh_with(1, || {
            calls.set(calls.get() + 1);
            songs(5)
        });
        assert_eq!((state.songs.len(), calls.get()), (2, 1));
        // A new look: worked out again.
        state.refresh_with(2, || {
            calls.set(calls.get() + 1);
            songs(5)
        });
        assert_eq!((state.songs.len(), calls.get()), (5, 2));
        assert_eq!(state.view, View::Albums);
    }
}
