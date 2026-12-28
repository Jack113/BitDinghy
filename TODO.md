# TODO

Things noticed along the way. They are written here instead of being built early, because the
project is built **one feature at a time**.

## Owner checks still open
- Done: M2 tested OK by the owner, window included (2026-10-10).
- Done: the original source boards are not published (owner's decision, 2026-11-01).
- Done: the project folder is renamed to `BitDinghy`.
- Done: the M1 download was checked against the published SHA256 and matched (2026-10-09).

## Revisit at the end (owner's decision, 2026-10-10)
- The window is **dark only** for now. The light theme and the "follow Windows' light/dark setting"
  behaviour are still in the code (`brand.rs`, one line in `apply`: `ctx.set_theme(Dark)`), so
  bringing them back means choosing: follow the system, a Settings choice, or stay dark.
  **Decided 2026-11-01: v0.1.0 ships dark only**; the light theme is for a later version (it's on
  the website's roadmap). Update `docs/BRAND.md`, `CLAUDE.md` and the website wording then.
  **Done in 0.2.0:** Settings > Look offers Dark (the standard), Light and Like Windows, and seven
  color themes.

## When 0.2.0 is released: the website
- The privacy page: BitDinghy now has a **Check for updates** button that asks GitHub, only when
  pressed (GitHub sees the internet address, as for any web page).
- The roadmap (light theme and update button are done), the guide (themes, staying awake, the
  icon next to the clock, the finished alert, the file filter, Browse) and new screenshots.
- Tell people on 0.1.0 to update: it has a crash that strangers can cause (see the changelog).

## Next (v0.2.1): Scoop and winget
- Release it, then `packaging/README.md`. winget needs 0.2.1 or newer (0.1.0 and 0.2.0 lose the
  download list when winget updates them); the pull request to Microsoft is the owner's.
- Somebody who installs with `winget install --location <folder>` and starts BitDinghy straight from
  that folder isn't recognized as a winget user, so their `data` folder would go at an update.

## Next (v0.3.0)
- eframe 0.36 to 0.38 together with egui_plot (0.38 is made for a newer egui, so Dependabot's pull
  request for egui_plot alone can't go in). That may also bring zbus 6, which ends four
  exceptions in `deny.toml`.

## Noticed while building 0.2.0
- **BitDinghy needs IPv6 to exist.** On a computer where IPv6 is switched off completely (seen on a
  Linux machine started with `ipv6.disable=1`), the engine doesn't start: librqbit (9.0.1 and
  9.1.0) always opens an IPv6 socket for UDP trackers. Not checked on Windows, where IPv6 sockets
  normally still work when it is turned off for a network. Worth reporting upstream: it should
  fall back to IPv4 (9.1.0 has an `ipv4_only` option, but not for this socket).
- Staying awake, the icon next to the clock and the hidden mark are Windows only; add them with the
  Linux port (`tray-icon` can do Linux, with extra libraries).
- Starting with Windows (hidden, next to the clock) would fit now that BitDinghy can run closed.
  Not planned until somebody asks.
- **Testing in Wine works** (Windows programs on Linux, cross-built for `x86_64-pc-windows-gnu`),
  with three gaps of Wine's own: a pipe has no owner there (so `dinghy` refuses the window), clicks
  on the icon aren't passed on (`Shell_NotifyIconGetRect` is missing), and its desktop's taskbar
  doesn't draw icons.

## Found in the big guided test (2026-10-11 to 2026-10-14)
- librqbit can take many seconds to pause a busy download (26 s measured at 200 KiB/s; usually
  instant). 9.1.0 fixes a deadlock between a leaving peer and the state lock, which may have been
  this: measure again. The window no longer waits for it, but `dinghy pause` still does. Find out why (a
  lock held while waiting for the speed limiter?) and report it upstream if it is librqbit's.
- After fast pause/resume clicking during that freeze (fixed), Arch found nobody for the rest of
  that window session, even after remove and re-add (other torrents were fine; a fresh session
  found ~40 people). Not reproduced since the freeze fix; watch for it.
- librqbit's sockets set SO_REUSEADDR on Windows, so it shares a port another program listens on
  (BitDinghy now checks first). Worth reporting upstream: two programs on one port is never wanted.
- The development build of the window has a console window (on purpose, for messages); opened
  by a double-click it shows a black window behind it. The release build has none.

## Noticed while building M10
- In a test, a leecher that connected while BitDinghy was still downloading never learned about
  the pieces BitDinghy got afterwards (it stayed at 0%). Connected when BitDinghy already had
  everything, it downloaded normally. Check whether librqbit announces new pieces ("have"
  messages) to peers connected earlier; if not, report it upstream.
- A per-download sharing limit (different from the setting for all) could come later.

## Noticed while building M6
- The proper home for the leftovers of unticked files: a hidden "parts" file of BitDinghy's own
  (like qBittorrent), so unticked files never appear in the folder at all. Needs our own storage
  layer under librqbit (its `StorageFactory`), and moving data between the parts file and the
  real file when a file is ticked or unticked. Until then they are marked hidden (owner's
  decision, 2026-10-11).
- Linux has no "hidden" mark; the leftovers stay visible there. Decide with the Linux port (the
  parts file above would solve it everywhere).
- FAT32 and exFAT drives can't hold "sparse" files, so a big unticked file next to a ticked one
  takes its full size on such a drive. (M12 refuses 4 GB files on FAT32 and warns when a new
  download won't fit; it doesn't yet count unticked neighbours.)
- The drive checks (`drive.rs`) only work on Windows; add Linux (`statvfs`) with the port.
- The Files list adds up file sizes (4.3 MiB) while the progress total counts whole pieces
  (4.4 MiB), because a piece can spill into an unticked neighbour. Explain it if people ask.
- A big torrent's file list could use a folder tree. (Done in 0.2.0: a filter box, which also
  finds folders, with "Tick these" and "Untick these".)

## Noticed while building M5
- Web links to `.torrent` files check addresses as WRITTEN (like trackers): a public-looking name
  that resolves to a home-network address would still be fetched. (The M5 review's other
  written-address gaps are closed: IPv4-mapped IPv6, `localhost.`, dotless names, 100.64/10.) Closing it needs a custom DNS
  resolver in `reqwest` that refuses private addresses (`reqwest::dns::Resolve`). Do it with the
  tracker gap.
- Done in M8: `dinghy settings set` reaches an open window straight away (allow-http-links and
  max-active-downloads; the download folder still applies at the next start).
- Done in M16: opening `.torrent` files and magnet links from Explorer or a browser.
- Done in M12: `dinghy get` following a paused download says "paused at N%".

## Noticed while building M4
- Done before v0.1.0 (2026-10-31): `dinghy` reads the pipe's owner (`GetSecurityInfo`) and talks
  only to a pipe made by its own user (or, run as administrator, by the Administrators group =
  its own default owner), so another user's look-alike pipe is refused (`remote::platform::
  check_owner`).
- Linux: the socket gets mode 0600 just after `bind`; for the Linux port, create it inside a
  0700 folder or check the caller with `SO_PEERCRED`.
- `dinghy get --no-dht/--no-listen` with the window open: the window's settings apply (a note is
  printed). If they should be strict, refuse them like `--dir`.
- Linux: a socket file's path is limited to about 108 bytes. A deeply nested portable data folder
  could exceed it; fall back to a short path under `$XDG_RUNTIME_DIR` with the Linux port.
- `dinghy get` while a `dinghy get` runs in another terminal is still refused ("already
  running"); only the window answers requests. Fine for now.

## Noticed while building M3
- Done in M7: "Use the files already there" (window button, `dinghy get --use-existing-files`)
  answers both the re-add after "Remove, keep the files" and `dinghy get` without a data folder.
- Removing with "delete the files" can hold the window for up to two seconds when Windows keeps
  a file busy. Fine for now; revisit if it ever shows.
- Done in M12: `dinghy get --no-dht` on a link with no trackers and no `--peer` says at once.
- `rusqlite` with `bundled` compiles SQLite into both programs. Re-measure the exe sizes against
  the M0b baseline at the first release.

## Noticed while building M2
- Changing the download folder only applies on the next start. Applying it live fits M3, when the
  engine and the saved list get reworked.
- Done in 0.2.0: a folder-picker button (Browse...).
- Done (redesigned window): the Inter font from the brand sheet is used (Regular and SemiBold).
- The moving logo's digits are tiny at sidebar size (as on the website's header). If people
  notice nothing moving, they could be drawn bigger than the website's.
- Done in 0.2.0: the Settings page follows a setting changed with `dinghy settings set`.
- Done in 0.2.0 (the button rests a moment after a press): **Resume** and **Share again** sit in the same spot on a card. With "stop right away" (or a
  sharing limit already reached), a double-click on Resume resumes, the download is stopped
  within a second, and the second click lands on Share again, which exempts it from the limits
  for good (seen in the redesign's guided test). Still open: choosing "keep sharing" doesn't undo an
  earlier Share again (it doesn't need to, but it can't be undone in the window either).
- "Stop it right away" (when a download is finished) stops downloads that are already finished
  and sharing too, the moment it is chosen. If people find that surprising, it could apply only
  to downloads that finish from then on.
- Linux AppImage: the program sits inside a read-only image, so the portable data folder must be
  placed next to the `.AppImage` file itself (use the `APPIMAGE` environment variable), not next to
  the program inside it.
- The icon and Details tab are added by `build.rs`; if the Windows resource compiler is missing it
  only warns. The release workflow should fail instead, and check the Details tab exists.
- Brand pack extras not used yet: `web/` (favicons, OG image, manifest) and `themes/*.css` are for
  the website milestone.

## Planned later (from the original brief)
- Done in 0.2.0: a "Check for updates" button (it asks GitHub, where the releases are).
- "Only download while my VPN is connected".

## Encryption (M17, waiting for upstream)
- librqbit 9.1.0 (the newest, checked 2026-12-28) still has no Message Stream Encryption; the pull
  request ikatson/rqbit#633 is still open, now conflicts with upstream, and was last updated
  2026-09-18 (reviewed, changes made, not approved yet). Settings and `dinghy settings`
  say connections aren't encrypted. When it is merged and released: upgrade librqbit (a
  deliberate step: re-run every test and the security review), add an "Encryption: prefer /
  require / off" setting, and update the note and the website. About a day of work then.
- Other routes, looked at 2026-11-01 and not chosen: (1) our own copy of librqbit with #633 on
  top (2-4 days, then re-merged at every librqbit update; ships unapproved network code);
  (2) a small encrypting middleman inside BitDinghy using librqbit's SOCKS5 proxy setting for
  outgoing connections and a front listener for incoming ones (fragile: librqbit would see every
  peer as 127.0.0.1, and uTP (UDP) connections aren't covered); (3) a different engine
  (libtorrent, C++): weeks of work and a harder portable build; (4) helping #633 upstream by
  testing it on Windows (cheap, the owner posts).

## Features noted during planning
- Let the window attach to an engine already running in the command line (v1 just says so).
- Done in M12: the FAT32 4 GB limit is checked before a download starts.
- Encryption (MSE) once upstream librqbit merges it (rqbit PR #633). v1 ships without, and
  Settings says so honestly.
- "Auto" speed becomes "Recommended settings", learned from real downloads. No speed-test server,
  because that would break the privacy promise.
- Optional download source types (web links, PC-to-PC) can reuse the same engine slot. Not planned.

## Noticed while building M1
- Names that are fine on Linux but impossible on Windows (for example `Album: Title.mp3`) are
  currently refused with a clear message. A friendlier fix is to rename them while saving, which
  needs a custom storage layer in `dinghy-core`.
- Overwrite policy: files that already exist in the download folder are reused or overwritten,
  which is what makes resuming work. Consider a folder per torrent for single-file torrents, or
  remembering which files we created (M3).
- Seeds versus peers: librqbit reports connected and known peers but not which of them are seeds.
  The brief asks for both, so compute it from the peers' progress if the engine allows.
- Cancel/remove a download (M3 together with pause and resume).
- Report to the librqbit project that `Magnet::parse` accepts an unbounded `so=` range (memory
  exhaustion). We already work around it; whether to report it is the owner's call.
- Keep the DHT's saved contacts in the data folder (M2). A cold start sometimes takes 30 s or more
  to find peers.
- Tracker filter gap (found in the M1 security review): we drop trackers written as a local
  address, but a normal-looking host name that an attacker points at `192.168.x.x` still gets
  through, and the engine would send a web request to it. Closing it properly needs control over
  the engine's own connections (a custom connector that checks the address it resolved to).
  Peers handed out by trackers, the DHT or PEX can also be local addresses; that is true of every
  BitTorrent client.
- Allow trackers on a private network (we drop them by default).
- Same-name overwrite (M1 security review): because downloads reuse files that already exist
  (needed for resuming), a torrent that has a file with the same name as an earlier download in
  the same folder will replace it. Fix with M3: remember which files each torrent created, or give
  every torrent its own folder.
- Done in 0.2.0: "Open folder" button on each download.
- Done in M11: Settings explain the Windows Firewall prompt.
- Done in M12: a full disk and FAT32 give plain messages (and a warning before starting).

## Engineering
- Done in M18: screen-reader support (`accesskit`) is on (about +0.2 MB).
- Test the window on a VM or Remote Desktop session without a GPU. If OpenGL fails, add a `wgpu`
  fallback.
- Done in M18: release profile (line-number debug info in separate .pdb files, unwind), MSRV CI
  job, Dependabot (librqbit excluded), release workflow (draft only), docs/RELEASE.md.
- Size: BitDinghy.exe 19.9 MB, dinghy.exe 14.3 MB (both contain the engine, rustls with aws-lc,
  SQLite). Smaller later: rustls with the `ring` provider instead of aws-lc, `opt-level = "s"`
  for cold code; measure the speed cost first.
- Native crash handling (access violations) beyond Rust panics. (M13 catches Rust panics.)
- Done in M18: the release workflow keeps the `.pdb` files in a separate zip (not shipped).
- Hardening: reject tracker URLs that point at localhost or the LAN, cap `.torrent` size and
  file counts, and fuzz the torrent and magnet parsers.
- Done in M18: `THIRD-PARTY-NOTICES.html` (cargo-about 0.9.2, `about.toml`, `about.hbs`).
  Regenerate it before every release (docs/RELEASE.md).
- Privacy check before the first release: confirm with a network monitor that BitDinghy only
  talks to peers, trackers, the DHT and the router.
- Optional: rename the local folder `E:\BitDinghy` to `BitDinghy`. The dev drive is a FAT32 USB stick;
  builds already go to `C:\cargo-target`.

## Website and release milestone
- Make the repo public. Required for free signing and free GitHub Pages and Releases.
- Apply for free code signing from SignPath Foundation. It needs an OSI license, a code signing
  policy page with a privacy statement, and manual approval of each release. Fallback: a paid OV
  certificate or Certum open-source certificate. Microsoft's Artifact Signing is not available in
  every country.
- Donations: GitHub Sponsors plus Ko-fi. Ask an accountant about
  tax on donations. No pop-ups, only a small "Support BitDinghy" link in Settings/About and on the site.
- Website on Cloudflare Pages (free, works with private repos), DNS for `bitdinghy.com` at
  Cloudflare, and a `bitdingy.com` redirect for the common misspelling. Keep the wording neutral:
  a fast, general download tool.
- Trademark: do a free search (WIPO Global Brand Database, USPTO) before release. A local trademark filing
  costs a fee per class and takes years, so registering is optional.
- Enable GitHub private vulnerability reporting once the repo is public.
- Checksums shown on the download page for every file, built automatically on GitHub.

## Linux port (after all Windows features)
- AppImage as the portable format (note: needs FUSE 2 on newer Ubuntu).
- Linux "make default for magnet and .torrent" via a `.desktop` file and `xdg-mime`.
- Local channel uses a Unix socket in the runtime folder instead of a Windows named pipe.
