//! Keeps the computer awake while something is downloading.
//!
//! Without this, Windows goes to sleep after its usual idle time and a long download simply stops.
//! BitDinghy tells Windows "I'm busy" (`SetThreadExecutionState`), the way a video player does. The
//! screen may still turn off, and closing the lid or choosing Sleep still works.
//!
//! * **Only while data is really coming in.** A download that nobody shares could otherwise keep a
//!   computer awake for days, so after [`PATIENCE`] without any data BitDinghy lets it sleep.
//! * **Not for sharing.** Finished downloads that only share don't count.
//! * **Nothing is left behind.** Windows forgets the request when BitDinghy closes, even after a
//!   crash. No Windows setting is changed.
//! * On Linux it does nothing yet (it comes with the Linux version).

use std::time::{Duration, Instant};

use crate::engine::{DownloadSnapshot, DownloadStatus};

/// How long a download may go without any data before the computer is allowed to sleep again.
pub const PATIENCE: Duration = Duration::from_secs(10 * 60);

/// Asks Windows to stay awake, and stops asking when it isn't needed any more.
///
/// Windows ties the request to the thread that made it, so use it from one long-lived thread only
/// (the window's own thread; the main thread of `dinghy get`).
#[derive(Debug, Default)]
pub struct Keeper {
    /// Whether Windows has been asked to stay awake.
    asked: bool,
    /// When data last came in; `None` while nothing is downloading.
    last_data: Option<Instant>,
}

impl Keeper {
    /// Call this about once a second. `allowed` is the person's choice in Settings.
    pub fn update(&mut self, allowed: bool, downloads: &[DownloadSnapshot], now: Instant) {
        // Worked out even when it isn't allowed, so turning the setting on later starts right.
        let needed = self.needed(downloads, now);
        self.ask(allowed && needed);
    }

    /// Whether anything is being checked, or downloading with data in the last [`PATIENCE`].
    fn needed(&mut self, downloads: &[DownloadSnapshot], now: Instant) -> bool {
        let mut checking = false;
        let mut downloading = false;
        let mut data = false;
        for download in downloads {
            match download.status {
                DownloadStatus::Checking => checking = true,
                DownloadStatus::Downloading | DownloadStatus::GettingInfo => {
                    downloading = true;
                    data |= download.download_bytes_per_second > 0;
                }
                _ => {}
            }
        }
        if !downloading {
            self.last_data = None;
        } else if data || self.last_data.is_none() {
            // One that has only just started gets the same patience.
            self.last_data = Some(now);
        }
        checking
            || self
                .last_data
                .is_some_and(|last| now.saturating_duration_since(last) < PATIENCE)
    }

    fn ask(&mut self, awake: bool) {
        if awake != self.asked {
            self.asked = awake;
            platform::stay_awake(awake);
        }
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        self.ask(false);
    }
}

#[cfg(windows)]
mod platform {
    use windows_sys::Win32::System::Power::{
        ES_CONTINUOUS, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
    };

    pub fn stay_awake(awake: bool) {
        let state = if awake {
            ES_CONTINUOUS | ES_SYSTEM_REQUIRED
        } else {
            ES_CONTINUOUS
        };
        // SAFETY: takes a number and returns one; it only affects this thread's own request. If
        // Windows refuses (it returns 0), the computer sleeps as it would without BitDinghy.
        unsafe {
            SetThreadExecutionState(state);
        }
    }
}

#[cfg(not(windows))]
mod platform {
    pub fn stay_awake(_awake: bool) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::DownloadId;

    fn download(status: DownloadStatus, speed: u64) -> DownloadSnapshot {
        DownloadSnapshot {
            id: DownloadId(1),
            info_hash: String::new(),
            name: "Example".to_string(),
            status,
            progress_bytes: 0,
            total_bytes: 100,
            download_bytes_per_second: speed,
            upload_bytes_per_second: 0,
            eta: None,
            peers_connected: 0,
            peers_known: 0,
            uploaded_bytes: 0,
            shared_seconds: 0,
            sharing_stopped: false,
            waiting_for: None,
            save_folder: None,
            error: None,
            files_total: 1,
            files_chosen: 1,
            note: None,
            note_is_warning: false,
            can_use_existing_files: false,
            warning: None,
        }
    }

    #[test]
    fn awake_while_data_comes_in_and_not_for_the_rest() {
        let start = Instant::now();
        let mut keeper = Keeper::default();
        let mut asked = |allowed, downloads: &[DownloadSnapshot]| {
            keeper.update(allowed, downloads, start);
            keeper.asked
        };
        assert!(!asked(true, &[]));
        assert!(asked(true, &[download(DownloadStatus::Downloading, 5)]));
        assert!(asked(true, &[download(DownloadStatus::Checking, 0)]));
        for status in [
            DownloadStatus::Finished, // only sharing
            DownloadStatus::Paused,
            DownloadStatus::Queued,
            DownloadStatus::Failed,
        ] {
            assert!(!asked(true, &[download(status, 0)]), "{status:?}");
        }
        // Turned off in Settings: never.
        assert!(!asked(false, &[download(DownloadStatus::Downloading, 5)]));
    }

    #[test]
    fn a_download_nobody_shares_lets_the_computer_sleep_after_a_while() {
        let start = Instant::now();
        let after = |minutes: u64| start + Duration::from_secs(minutes * 60);
        let stuck = [download(DownloadStatus::Downloading, 0)];
        let going = [download(DownloadStatus::Downloading, 1)];
        let mut keeper = Keeper::default();
        let mut asked = |downloads: &[DownloadSnapshot], now| {
            keeper.update(true, downloads, now);
            keeper.asked
        };
        assert!(asked(&stuck, start), "just started: patience");
        assert!(asked(&stuck, after(9)));
        assert!(!asked(&stuck, after(10)));
        // Somebody turned up: awake again, and the patience starts again.
        assert!(asked(&going, after(20)));
        assert!(asked(&stuck, after(29)));
        assert!(!asked(&stuck, after(31)));
        // Paused and resumed: a fresh start.
        assert!(!asked(&[], after(32)));
        assert!(asked(&stuck, after(33)));
    }
}
