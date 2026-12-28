# Packages for Scoop and winget

With these, people install and update BitDinghy with one command. Nothing here is used by the build.

## After publishing a release

1. `.\packaging\update.ps1 <version>` (for example `0.2.1`). It downloads the published zip, checks
   it, and updates `bucket\bitdinghy.json` and the files in `packaging\winget`.
2. Commit to a branch. The **Packages** check (`.github/workflows/packages.yml`) installs, updates
   and removes BitDinghy with both on a real Windows computer. Then merge.

**Scoop** users have the new version as soon as it is on `main`. **winget** also needs step 3.

3. winget: **owner's step**, because it is a pull request to Microsoft's `microsoft/winget-pkgs`
   from the owner's GitHub account, with the three files of `packaging\winget` in
   `manifests/b/BitDinghy/BitDinghy/<version>/`. The first time, Microsoft asks for an agreement
   (CLA) to be accepted, and a person there looks at it.

**Never submit 0.1.0 or 0.2.0 to winget**: with those, an update throws the download list away (see
below). 0.2.1 is the first version made for it.

## Scoop

This repository is its own Scoop "bucket" (Scoop looks in the `bucket` folder):

```powershell
scoop bucket add bitdinghy https://github.com/Jack113/BitDinghy
scoop install bitdinghy
```

Scoop's own big list, **Extras**, wants a project to have at least 100 stars or 50 forks (looked up
2026-12-28), so that is for later.

## How the download list and settings survive updates

Tried on Windows on 2026-12-28, and by the Packages check since then:

- **Scoop** keeps the `data` folder outside the version's folder (`"persist": "data"`).
- **winget** deletes the program's folder at every update, `data` folder included. It also starts
  programs through links in a folder that all its programs share. So a BitDinghy installed by winget
  (`crates/dinghy-core/src/program.rs` tells) keeps its data in the user profile instead.
