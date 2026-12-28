# Changelog

All notable changes are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

Saved settings and download lists from older versions must keep working. Any change to a saved
format is called out here.

## [Unreleased]

## [0.2.1] - 2026-12-28

A small release: updating BitDinghy is simpler and safer.

### Added
- **Install and update with Scoop**: `scoop bucket add bitdinghy https://github.com/Jack113/BitDinghy`,
  then `scoop install bitdinghy`. Your settings and downloads stay when you update.

### Changed
- **The zip has no folder inside any more.** Choose the folder BitDinghy is in when you unzip a new
  version, and it replaces the old programs and leaves the `data` folder alone. Until now the
  programs came out in a new folder next to it, where the download list looked empty.
- A BitDinghy installed with winget keeps its settings and download list in your user profile:
  winget deletes a program's folder at every update. (BitDinghy isn't in winget yet; this is the
  first version made for it.) "Check for updates" then says how to update with winget.

## [0.2.0] - 2026-12-28

### Security
- **A stranger could crash BitDinghy** by sending it one specially made message: the engine
  (librqbit 9.0.1) had no limit on how deeply such data may be nested. librqbit 9.1.0 has one, and
  fixes two more ways to crash it from outside. As far as we know it could only close the program,
  not read or change anything. **Everyone on 0.1.0 should update.**
- Other packages with security reports are updated too (SQLite, `url`, `serde_json`). None of
  them could be reached from outside in BitDinghy, as far as we could find.

### Changed
- **A redesigned window.** A sidebar with the three pages (Downloads, History, Settings), the
  total speeds and the version; each download on its own card with a colored status badge and
  its buttons grouped; History with four totals tiles and the charts in cards; Settings in groups.
  The text uses the brand typeface, Inter. Everything the window did before, it still does.
- **A moving logo** at the top of the sidebar, the same as on the website: the boat sails while
  something is downloading and stands still otherwise (and always when Windows' "Show
  animations" is off).
- Settings > **Magnet links and .torrent files** now says which program Windows really opens each
  with (this BitDinghy, another copy, or another program), not only whether BitDinghy is
  registered. Windows itself isn't changed until you press a button.
- A download stopped by a sharing limit now says "Stopped sharing, as chosen in Settings (...)".

### Added
- **Keep running with the window closed.** The first time you press the X, BitDinghy asks: keep
  running, or quit? Kept running, downloads go on and BitDinghy waits as an icon next to the clock:
  click it to open the window, right-click it to quit, and rest the mouse on it to see what is
  going on. An orange dot on it means a download finished. Settings > **Closing the window**
  changes the choice, and has a button to quit.
- **Color themes.** Settings > Look: Green (the standard), Teal, Blue, Purple, Pink, Orange or
  Gold, each with a dark or a light background, or like Windows.
- **The computer stays awake** while something is downloading. The screen may still turn off, and
  if nothing arrives for 10 minutes the computer may sleep. `dinghy get` does it too. Turn it off
  in Settings, or with `dinghy settings set keep-awake off`.
- **The taskbar button flashes** when a download finishes while you are in another program. No
  pop-ups, no sounds; it can be turned off in Settings.
- **Check for updates**, a button in Settings > About. It asks GitHub which version is the newest,
  only when you press it. BitDinghy still never checks by itself, and it downloads and installs
  nothing.
- **A filter for long file lists.** The Files list of a torrent with more than 10 files has a box to
  filter by name or folder, and buttons to tick or untick everything shown.
- **Browse...** for the download folder, and **Open folder** on each download.
- **What happens when a download is finished** (Settings > Sharing, or `dinghy settings set
  when-finished keep-sharing|stop|stop-after-check`): keep sharing it (the standard), stop it
  right away, or stop it once "Check files" finds it complete and correct.
- **A one-time question** at the first start: "Open magnet links and .torrent files with
  BitDinghy?" (Yes opens Windows' Default apps, as the Settings button does; Not now doesn't ask
  again). It isn't asked when this copy already opens both.
- "Open folder" (the download folder) on the Downloads page, and "Open data folder" and a
  "Support BitDinghy" link (bitdinghy.com/support) in Settings > About.

### Fixed
- A setting changed with `dinghy settings set` while the window was open showed its old value on
  the Settings page until the next start, and the window could even save the old value back.
- A double-click on **Resume** could press **Share again**, which takes its place when a sharing
  limit is already reached, and so free the download from the limits for good.
- A magnet link or `.torrent` file opened from another program did nothing while BitDinghy was
  minimized. The window now comes back and asks.
- Starting BitDinghy while it was already running opened a second window that only said so. Now the
  first window comes to the front.
- `dinghy` crashed if Windows couldn't say who made the channel to the open window. It now refuses
  that channel with a message.
- On Linux, closing BitDinghy while it was starting another program could make the next one say
  "already running" for a moment.

### Saved formats
- New settings: `theme`, `look`, `keep_awake`, `finished_alert`, `close_button`,
  `asked_about_default_app` and `when_finished`. Each is only written when it differs from the standard, so older settings files
  load unchanged; a word this version doesn't know (written by a newer one) reads as the standard
  instead of making the file unreadable. The download list is unchanged.
- The messages between `dinghy` and the window are version 3, so use the `dinghy.exe` that came
  with your `BitDinghy.exe`.

## [0.1.0] - 2026-11-01

The first release.

### Added
- The version is 0.1.0. A release workflow builds the Windows zip, a checksum file and the
  debug symbols, and makes a draft release from a version tag. `THIRD-PARTY-NOTICES.html` lists
  the licences of everything BitDinghy is built from. The window works with screen readers.
- Settings and `dinghy settings` say plainly that connections aren't encrypted yet (the engine
  BitDinghy is built on doesn't support BitTorrent encryption; it comes when the engine does).
- **Open magnet links and .torrent files with BitDinghy.** Settings has **Make BitDinghy the
  default...**: it registers BitDinghy (for your Windows user only) and opens Windows' Default
  apps, where you choose it (Windows doesn't let programs choose themselves). **Undo** removes the
  registration. Then a magnet link in the browser or a double-clicked `.torrent` opens BitDinghy,
  which asks before adding it; if the window is already open, it comes to the front and asks
  there. On the command line: `dinghy default-app on|off|status`.
- **Recommended settings.** BitDinghy learns the fastest download and upload speeds of your line
  from your own downloads (never with a speed test) and suggests speed limits and how many
  downloads to run at once. Settings shows them with a **Use these** button; on the command
  line, `dinghy recommend` (and `--apply`). The saved download list moves to **version 6**.
- **History.** A History section in the window shows the download and upload speed of the last
  ten minutes, how much was downloaded and uploaded each day of the last 30 days, and the
  downloads you removed. `dinghy history` shows the days and the removed downloads too. The saved
  download list moves to **version 5**; older lists are upgraded the first time BitDinghy opens
  them.
- **Crash reports.** If BitDinghy or `dinghy` crashes, it saves a short report (version, Windows
  version, what went wrong and where) in the data folder's `crash-reports`. It never leaves your
  computer. The next time the window opens it tells you, with a button to open the folder.
- **Problems in plain words.** A full disk, a file another program has open, no permission to
  write, or an unplugged drive now say what happened and what to do (the technical details stay
  at the end). A download with a file of 4 GB or more is refused at once on a FAT32 drive,
  instead of failing halfway, and a new download that won't fit on the drive gets a warning.
- `dinghy get --no-dht` on a link without trackers (and without `--peer`) says straight away
  that it can't find anyone. A paused download followed by `dinghy get` shows "paused at N%".
- **Connection settings**: accept connections from other people (on), a fixed port for them (or
  automatic), and asking the router to forward that port (UPnP, off unless you turn it on). In
  the window's Settings, which also show the port in use right now, or with `dinghy settings set
  accept-incoming / listen-port / upnp`. They apply the next time BitDinghy starts. If the chosen
  port is busy, BitDinghy uses a free one and says so.
- Settings explain the Windows Firewall question that appears the first time BitDinghy accepts
  connections.

### Fixed
- A new download removed while it was still starting could leave its (empty) files behind, so
  adding it again was refused as "a file with the same name is already there". Found by an
  occasional test failure on the build server.
- Pausing a download while its files were being checked left it showing "Checking files..."
  forever, and Resume didn't help (librqbit stops the check when paused). It now shows as paused,
  and Resume checks again and carries on. Found by an occasional test failure on the build server.
- `dinghy get` accepted connections even when that was turned off in Settings.
- **Sharing limits.** In Settings (or `dinghy settings set stop-sharing-at-ratio 1.5` /
  `stop-sharing-after 120`), a finished download can stop sharing once it has shared a number of
  times its size, or after so many minutes of sharing. Off unless you choose. A download that
  stopped this way stays stopped after a restart; **Share again** (or `dinghy resume <n>`) shares
  it again. The window and `dinghy list` now show how much each finished download has uploaded
  in total (over all runs), its ratio and how long it has shared. The saved download list moves
  to **version 4**; older lists are upgraded the first time BitDinghy opens them.

### Fixed
- Five messages had a long gap of spaces in the middle (a broken line join); a test now checks
  every message for this.

### Added
- **Speed limits** for all downloads together: download and upload, in KiB/s, in the window's
  Settings or with `dinghy settings set download-limit <n>` / `upload-limit <n>` (0 or `none`
  for no limit; at least 32 KiB/s, because lower would stop downloads). They apply at once. The
  window shows the total download and upload speed, with the limits.
- **A queue.** Only so many downloads run at the same time (3 unless you change it in Settings,
  or with `dinghy settings set max-active-downloads <n>`; 0 means no limit). The others show
  **Queued** and start, in list order, when a place frees up. Finished downloads that are only
  sharing don't count. Move downloads with the new up and down buttons, or `dinghy move <n>
  up|down|top|bottom`. The order is remembered: the saved download list moves to **version 3**,
  and older lists are upgraded the first time BitDinghy opens them.
- A setting changed with `dinghy settings set` while the window is open now applies in the
  window straight away.
- **Check files.** A **Check files** button on each download (and `dinghy check <n>`) reads its
  files on disk again and compares them with the torrent. It says whether everything is complete
  and correct, or how much was missing or damaged; that part is downloaded again. With the window
  closed, `dinghy check` downloads nothing and contacts nobody.
- **Use the files already there.** A new download refused because a file with the same name is
  already in the folder now offers **Use the files already there** (`dinghy get <link>
  --use-existing-files`): BitDinghy checks those files and completes them instead.
- BitDinghy never saves through a link (a symbolic link or junction) inside the download folder
  that points somewhere else.
- **Choose which files to download.** A torrent with several files gets a **Files** button in the
  window: a list with tick boxes, each file's size and how far it got. Untick the files you don't
  want, at any time, while the download runs or is paused. On the command line,
  `dinghy files <n>` shows the list and `dinghy files <n> --pick 1,3-5` (or `all`) chooses. The
  choice is remembered. At least one file stays chosen (to stop everything, pause or remove it).
  The engine still creates unticked files in the folder (empty, or holding a little data it needs
  to check the files next to them), so BitDinghy marks them **hidden**, and folders holding only
  unticked files too. Ticking a file again shows it. **Remove, keep the files** now also shows
  any hidden leftovers again.
- The saved download list moves to **version 2** (it remembers unticked files). Older lists are
  upgraded the first time BitDinghy opens them; `dinghy list` can still read an older list without
  changing it. The messages between `dinghy` and the window are version 2 too, so use the
  `dinghy.exe` that came with your `BitDinghy.exe`.
- **.torrent files.** Open them with the window's new **Open .torrent file...** button (Windows'
  own file dialog), drag them onto the window, paste their path into the link box, or give them to
  `dinghy get`. Every `.torrent` is rebuilt from checked parts only (its file list, plus trackers
  that pass the same filter as magnet links), so trackers pointing at your own PC or home network
  are dropped, and the extra fields in the file are left out.
- **Web links to .torrent files**, in the window's link box and with `dinghy get`. BitDinghy
  fetches them itself, carefully: secure `https://` links only (plain `http://` only if you allow
  it in Settings or with `dinghy settings set allow-http-links on`), never addresses on your own
  PC or home network (also after a redirect), at most 5 redirects, 30 seconds and 16 MB. The
  window fetches in the background, so it never freezes.
- New setting `allow-http-links` (off unless turned on). Older settings files load unchanged.
- `.torrent` files on network locations (`\\server\share\...`) are refused: opening one makes
  Windows contact that computer. Copy the file to this PC first.
- **The command line works while the window is open.** `dinghy list` shows the window's live list
  (with each download's state right now), and `dinghy get <link>` hands the link to the window and
  follows its progress in the terminal (Ctrl+C only stops following). They talk over a local
  channel that only this computer can use: a named pipe that refuses network connections, never a
  network port. With the window closed, `dinghy` works on its own as before.
  `dinghy pause`, `resume` and `remove` work through the open window too. `remove --delete-files`
  first shows exactly which files the window would delete and asks for `yes`; the removal then
  names the download by its fingerprint, so a list that changed in the meantime can't make it
  remove a different download.
- **Downloads are remembered.** Every download goes into a saved list (`downloads.db` in the data
  folder) as soon as it is added. When the window opens again, everything in the list comes back
  and carries on where it stopped, in the folder it was started in. The list is versioned, a
  damaged one is kept aside (`downloads.db.broken-<time>`) and never deleted, and a list from a
  newer BitDinghy is never changed.
- **`dinghy list`** shows the saved list, numbered, with each download's folder. It works while
  the window is open.
- **Only one BitDinghy at a time.** A second window, or `dinghy get` while the window is open, is
  refused with a plain message, so two engines can never write into the same files.
- `dinghy get` on a link that is already in the list carries on in its own folder, using the file
  list saved last time (and resumes it if it was paused).
- **Pause and resume**, in the window (a button on each download) and with `dinghy pause <n>` and
  `dinghy resume <n>` (numbers from `dinghy list`; while the window is closed). A paused download
  stays paused after a restart; one paused before its file list arrived contacts nobody until it
  is resumed. On a download that failed, the button says **Try again**.
- **Remove**, in the window (a **Remove** button that asks: keep the files, delete the files too,
  or cancel) and with `dinghy remove <n>` (add `--delete-files` to delete them; it lists them and
  asks you to type `yes`, or `--yes` for scripts). Only the files BitDinghy downloaded for that
  download are ever deleted, plus folders they leave empty; never the download folder, and never
  anything else in it.
- **Your files are never overwritten.** A new download whose file name already exists in the
  folder is refused with a message naming the file, and nothing is changed. Move the file away and
  press **Try again**. A download that carries on always stays in the folder it was started in,
  and a torrent with several files but no name for their folder is refused (found by the M3
  security review: such a torrent could otherwise move into another folder after a restart).
- **Portable data folder.** BitDinghy keeps its files in a `data` folder next to the program, so you
  can copy the whole folder to a USB stick. If that folder can't be written to, it uses your user
  settings folder instead. `BitDinghy.exe` and `dinghy.exe` share it.
- **Remembered settings.** The download folder is remembered between runs, from the window
  (**Settings**) or the command line (`dinghy settings`, `dinghy settings set download-dir <folder>`).
  The settings file is versioned, saved safely, and never destroyed: a damaged file is kept aside,
  and a file from a newer BitDinghy is left untouched. `dinghy get --dir` still overrides the folder
  for one run.
- The DHT (the shared phone book of peers) now keeps its saved contacts inside the data folder.
- **Brand look.** The window uses the BitDinghy logo, colors and icon, in the brand's dark theme
  (dark only for now). `BitDinghy.exe` and `dinghy.exe` have the brand icon and a
  Details tab with the product name, description and version.
- **Download from a magnet link**, in both the window and the command line
  (`dinghy get "<link>"`). Shows progress, speed, time left and how many people you are connected
  to. An interrupted download carries on where it stopped when you run it again.
- **File-name safety.** Every file name in a torrent is checked before anything is written, so a
  torrent can never put files outside your download folder. This covers Windows-only tricks that
  the download engine itself misses, such as drive-letter names (`C:evil`) and device names
  (`NUL`, `CON`).
- **Magnet links are cleaned before use.** Only the torrent fingerprint, a tidied name and a few
  ordinary internet trackers are kept. This blocks a hostile `so=` file-range that could make the
  engine run out of memory, and trackers written as an address on your own computer or local
  network. (A host name that is secretly pointed at a local address is not caught yet.)
- Project skeleton: a Cargo workspace with the shared engine (`dinghy-core`), the `dinghy`
  command line and the `BitDinghy` window.
- Automatic checks on Windows and Linux: formatting, lints, tests, plus a license and
  vulnerability check of all dependencies.
- Dual license: MIT OR Apache-2.0.

### Fixed
- The window's busy spinners ("Fetching...", "Looking for people...", "Checking files...") were
  invisible, dark on the dark background. They are teal now, like the line beside them.
- Closing the window no longer crashes the program (it panicked while shutting down).

### Known limits
- A new download folder is used from the next start, not immediately.
- A change made with `dinghy settings set allow-http-links` while the window is open reaches the
  window at its next start (the window's own checkbox applies at once).
- The torrent engine does not support encrypted connections yet.
