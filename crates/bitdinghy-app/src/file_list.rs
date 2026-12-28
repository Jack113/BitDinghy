//! A download's Files list: tick boxes for which files to download, with a filter for torrents
//! with many files.

use std::collections::BTreeSet;

use dinghy_core::display::{format_bytes, fraction};
use dinghy_core::{DownloadId, FileChoice};
use eframe::egui;

use crate::Control;
use crate::widgets::{Tone, banner, button};

/// The filter box appears when a torrent has more files than fit in the list at once.
const FILTER_FROM: usize = 10;

/// The files whose name (or folder) contains every word typed in the filter box, in any order and
/// whatever the upper or lower case. An empty box shows them all.
fn matching<'a>(files: &'a [FileChoice], filter: &str) -> Vec<&'a FileChoice> {
    let filter = filter.to_lowercase();
    let words: Vec<&str> = filter.split_whitespace().collect();
    files
        .iter()
        .filter(|file| {
            words.is_empty() || {
                let name = file.path.to_string_lossy().to_lowercase();
                words.iter().all(|word| name.contains(word))
            }
        })
        .collect()
}

/// The files ticked after clicking the tick box of file `clicked`.
fn chosen_after_click(files: &[FileChoice], clicked: usize) -> BTreeSet<usize> {
    files
        .iter()
        .filter(|file| file.chosen != (file.number == clicked))
        .map(|file| file.number)
        .collect()
}

/// The files ticked after ticking (or unticking) all the ones `shown`; the others stay as they
/// are.
fn chosen_after_all(files: &[FileChoice], shown: &[&FileChoice], tick: bool) -> BTreeSet<usize> {
    let shown: BTreeSet<usize> = shown.iter().map(|file| file.number).collect();
    files
        .iter()
        .filter(|file| {
            if shown.contains(&file.number) {
                tick
            } else {
                file.chosen
            }
        })
        .map(|file| file.number)
        .collect()
}

/// A file's size, and how far it got when known: "1.5 GiB, 42%".
fn file_details(file: &FileChoice) -> String {
    match file.done_bytes {
        Some(done) => format!(
            "{}, {:.0}%",
            format_bytes(file.size),
            fraction(done, file.size) * 100.0
        ),
        None => format_bytes(file.size),
    }
}

/// A download's files with tick boxes. Changing a tick applies at once. The last ticked file
/// can't be unticked: to stop the whole download, pause or remove it. `filter` is the text in its
/// filter box.
pub fn draw(
    ui: &mut egui::Ui,
    id: DownloadId,
    files: &[FileChoice],
    filter: &mut String,
) -> Option<Control> {
    const ONE_STAYS: &str =
        "At least one file stays chosen. To stop the whole download, pause or remove it.";
    let mut chosen = None;
    banner(ui, Tone::Busy, |ui| {
        let chosen_count = files.iter().filter(|file| file.chosen).count();
        ui.horizontal(|ui| {
            ui.label(format!(
                "{} of {} files chosen. Unticked files are not downloaded.",
                chosen_count,
                files.len()
            ));
            if chosen_count < files.len() && button(ui, "Choose all").clicked() {
                chosen = Some(files.iter().map(|file| file.number).collect());
            }
        });
        ui.small(
            "What is left of unticked files in the folder is hidden (the engine needs it to \
             check the files next to them).",
        );
        if files.len() > FILTER_FROM {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(filter)
                        .id_salt(("filter", id.0))
                        .hint_text("Filter by name, such as .srt or season 2")
                        .desired_width(260.0),
                );
                if filter.trim().is_empty() {
                    return;
                }
                let shown = matching(files, filter);
                ui.label(format!("{} shown", shown.len()));
                if shown.iter().any(|file| !file.chosen) && button(ui, "Tick these").clicked() {
                    chosen = Some(chosen_after_all(files, &shown, true));
                }
                if shown.iter().any(|file| file.chosen) {
                    let left = chosen_after_all(files, &shown, false);
                    let untick = ui
                        .add_enabled_ui(!left.is_empty(), |ui| button(ui, "Untick these"))
                        .inner
                        .on_disabled_hover_text(ONE_STAYS);
                    if untick.clicked() {
                        chosen = Some(left);
                    }
                }
            });
        }
        let shown = matching(files, filter);
        if shown.is_empty() {
            ui.weak("No file has that in its name.");
        }
        let row_height = ui.spacing().interact_size.y;
        // Only the rows on screen are drawn, so a torrent with thousands of files stays quick.
        egui::ScrollArea::vertical()
            .id_salt(("files", id.0))
            .max_height(row_height * 10.0)
            .auto_shrink([false, true])
            .show_rows(ui, row_height, shown.len(), |ui, rows| {
                for file in &shown[rows] {
                    ui.horizontal(|ui| {
                        let mut ticked = file.chosen;
                        let only_one_left = file.chosen && chosen_count == 1;
                        let tick = ui
                            .add_enabled(
                                !only_one_left,
                                egui::Checkbox::new(&mut ticked, file.path.display().to_string()),
                            )
                            .on_disabled_hover_text(ONE_STAYS);
                        if tick.changed() {
                            chosen = Some(chosen_after_click(files, file.number));
                        }
                        ui.weak(file_details(file));
                    });
                }
            });
    });
    chosen.map(|chosen| Control::ChooseFiles { id, chosen })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(number: usize, path: &str, chosen: bool) -> FileChoice {
        FileChoice {
            number,
            path: path.into(),
            size: 1000,
            done_bytes: None,
            chosen,
        }
    }

    fn numbers(files: &[&FileChoice]) -> Vec<usize> {
        files.iter().map(|file| file.number).collect()
    }

    #[test]
    fn clicking_a_tick_box_flips_only_that_file() {
        let files = [file(1, "a", true), file(2, "b", false), file(3, "c", true)];
        assert_eq!(chosen_after_click(&files, 2), BTreeSet::from([1, 2, 3]));
        assert_eq!(chosen_after_click(&files, 1), BTreeSet::from([3]));
    }

    #[test]
    fn the_filter_finds_every_word_in_names_and_folders() {
        let files = [
            file(1, "Season 1/Episode 1.mkv", true),
            file(2, "Season 2/Episode 1.mkv", true),
            file(3, "Season 2/Episode 1.srt", true),
        ];
        assert_eq!(numbers(&matching(&files, "")), [1, 2, 3]);
        assert_eq!(numbers(&matching(&files, "   ")), [1, 2, 3]);
        assert_eq!(numbers(&matching(&files, ".SRT")), [3]);
        assert_eq!(numbers(&matching(&files, "mkv season 2")), [2]);
        assert!(matching(&files, "season 3").is_empty());
    }

    #[test]
    fn ticking_what_is_shown_leaves_the_other_files_alone() {
        let files = [
            file(1, "one.mkv", true),
            file(2, "two.mkv", false),
            file(3, "one.srt", true),
            file(4, "two.srt", false),
        ];
        let shown = matching(&files, ".srt");
        assert_eq!(
            chosen_after_all(&files, &shown, true),
            BTreeSet::from([1, 3, 4])
        );
        assert_eq!(chosen_after_all(&files, &shown, false), BTreeSet::from([1]));
        // Everything shown: nothing would be left (the button is greyed out then).
        let everything = matching(&files, "");
        assert!(chosen_after_all(&files, &everything, false).is_empty());
    }
}
