//! Small helpers that watch what happens between two pictures of the window: which downloads
//! have just finished (for the flashing taskbar button), and which button was pressed a moment ago
//! (so a double-click never presses the button that takes its place).

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use dinghy_core::{DownloadId, DownloadSnapshot, DownloadStatus};

/// Notices downloads that finish while BitDinghy runs.
#[derive(Debug, Default)]
pub struct FinishedWatch {
    /// Seen downloading in this run, and not finished yet.
    downloading: HashSet<DownloadId>,
}

impl FinishedWatch {
    /// How many downloads have finished since the last call. A download that was already complete
    /// when BitDinghy started, or that "Check files" finds complete, doesn't count.
    pub fn newly_finished(&mut self, downloads: &[DownloadSnapshot]) -> usize {
        self.downloading
            .retain(|id| downloads.iter().any(|download| download.id == *id));
        let mut finished = 0;
        for download in downloads {
            match download.status {
                DownloadStatus::Downloading => {
                    self.downloading.insert(download.id);
                }
                DownloadStatus::Finished if self.downloading.remove(&download.id) => finished += 1,
                _ => {}
            }
        }
        finished
    }
}

/// How long a download's main button (Pause, Resume, Share again) rests after a press.
const REST: Duration = Duration::from_millis(700);

/// How long "Share again" rests after a press on Resume. A download that has already reached a
/// sharing limit stops again a second or two after it is resumed, and "Share again" then takes
/// Resume's place; it frees the download from the limits for good, so it must be meant.
const SHARE_AGAIN_REST: Duration = Duration::from_secs(4);

/// Remembers the last press on each download's main button.
#[derive(Debug, Default)]
pub struct Presses {
    last: HashMap<DownloadId, (Instant, bool)>,
}

impl Presses {
    /// The button was pressed; `resume`: it said Resume, Try again or Share again.
    pub fn pressed(&mut self, id: DownloadId, resume: bool, now: Instant) {
        self.last.insert(id, (now, resume));
    }

    /// What the press started is done only now (pausing can take many seconds), so the rest
    /// starts now.
    pub fn done(&mut self, id: DownloadId, now: Instant) {
        if let Some((at, _)) = self.last.get_mut(&id) {
            *at = now;
        }
    }

    /// Whether the download's main button is still resting, so a click on it isn't counted.
    pub fn resting(&self, download: &DownloadSnapshot, now: Instant) -> bool {
        let Some((at, resume)) = self.last.get(&download.id) else {
            return false;
        };
        let share_again = download.status == DownloadStatus::Finished && download.sharing_stopped;
        let rest = if *resume && share_again {
            SHARE_AGAIN_REST
        } else {
            REST
        };
        now.saturating_duration_since(*at) < rest
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::snapshot;

    fn with_id(id: u64, status: DownloadStatus) -> DownloadSnapshot {
        DownloadSnapshot {
            id: DownloadId(id),
            ..snapshot(status, 0, 0)
        }
    }

    #[test]
    fn only_downloads_that_finish_in_this_run_are_noticed_and_only_once() {
        use DownloadStatus::*;
        let mut watch = FinishedWatch::default();
        // At the start: one is already complete, one is being checked, one is downloading.
        let start = [
            with_id(1, Finished),
            with_id(2, Checking),
            with_id(3, Downloading),
        ];
        assert_eq!(watch.newly_finished(&start), 0);
        // The check finds the second complete; the third finishes.
        let later = [
            with_id(1, Finished),
            with_id(2, Finished),
            with_id(3, Finished),
        ];
        assert_eq!(watch.newly_finished(&later), 1);
        assert_eq!(watch.newly_finished(&later), 0);
        // "Check files" on a complete download is no news; repairing a damaged one is.
        assert_eq!(watch.newly_finished(&[with_id(1, Checking)]), 0);
        assert_eq!(watch.newly_finished(&[with_id(1, Finished)]), 0);
        assert_eq!(watch.newly_finished(&[with_id(1, Downloading)]), 0);
        assert_eq!(watch.newly_finished(&[with_id(1, Paused)]), 0);
        assert_eq!(watch.newly_finished(&[with_id(1, Finished)]), 1);
        // Removed before it finished: forgotten.
        assert_eq!(watch.newly_finished(&[with_id(4, Downloading)]), 0);
        assert_eq!(watch.newly_finished(&[]), 0);
        assert_eq!(watch.newly_finished(&[with_id(4, Finished)]), 0);
    }

    #[test]
    fn a_double_click_on_resume_never_presses_share_again() {
        let start = Instant::now();
        let after = |millis| start + Duration::from_millis(millis);
        let mut presses = Presses::default();
        let mut stopped = with_id(1, DownloadStatus::Finished);
        stopped.sharing_stopped = true;
        assert!(!presses.resting(&stopped, start), "nothing pressed yet");
        presses.pressed(stopped.id, true, start);
        // Resume took half a second; its limit stops the download again at once.
        presses.done(stopped.id, after(500));
        assert!(presses.resting(&stopped, after(4_000)));
        assert!(!presses.resting(&stopped, after(4_500)));
        // Another download's button is not affected.
        assert!(!presses.resting(&with_id(2, DownloadStatus::Paused), after(600)));
    }

    #[test]
    fn a_double_click_on_pause_doesnt_resume() {
        let start = Instant::now();
        let mut presses = Presses::default();
        let paused = with_id(1, DownloadStatus::Paused);
        presses.pressed(paused.id, false, start);
        assert!(presses.resting(&paused, start + Duration::from_millis(400)));
        assert!(!presses.resting(&paused, start + Duration::from_millis(800)));
    }
}
