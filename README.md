# Warpscout Core + GUI

A fork of [vernette/warpscout](https://github.com/vernette/warpscout) that adds a simple portable desktop GUI.

- **Core** (`/`): Go CLI for finding working Cloudflare WARP endpoints and generating WARP configs.
- **GUI** (`gui/`): Rust + egui desktop app for Linux, Windows and macOS. The core is embedded in the GUI, so no separate core file or installation is needed.
- **GUI author**: [RedemptionMHA](https://github.com/RedemptionMHA)
- **Original project**: [vernette/warpscout](https://github.com/vernette/warpscout). Core credits belong to vernette and contributors.

## Releases

Download files from the **Releases** page.

Core binaries:

- `warpscout_<version>_<os>_<arch>.tar.gz` or `.zip`

Portable GUI builds:

- `warpscout_gui_<version>_linux_amd64.tar.gz` -> `warpscout-gui`
- `warpscout_gui_<version>_windows_amd64.zip` -> `warpscout-gui.exe`
- `warpscout_gui_<version>_macos_universal.tar.gz` -> `Warpscout.app` (Intel + Apple Silicon)

Extract and run. No installation is needed. On first launch the GUI extracts its embedded core to the user cache directory.

On macOS, if Gatekeeper blocks the app, right-click `Warpscout.app` and choose **Open**, or run:

```sh
xattr -dr com.apple.quarantine Warpscout.app
```

## Core

Requires Go 1.26+.

```sh
go build -trimpath -o warpscout .
./warpscout register
./warpscout scan
./warpscout version
```

Commands: `scan`, `register`, `find-junk`, `find-sni`, `socks`, `version`. Run `./warpscout -h` or `./warpscout <command> -h` for flags.

## GUI

Tabs: **Scan**, **Register**, **Find junk**, **Find SNI**, **SOCKS**, **Settings**, **About**.

Build locally after building the core:

```sh
cd gui
cargo build --release
```

The GUI embeds `../warpscout` (`../warpscout.exe` on Windows) automatically. Output: `gui/target/release/warpscout-gui` (`warpscout-gui.exe` on Windows).

## Make a release

1. Commit and push your changes.
2. On GitHub open **Actions -> release -> Run workflow**.
3. Enter the version without `v`, for example `0.19.1`, and run it.

The workflow builds the core and GUI for Linux, Windows and macOS, creates tag/release `v0.19.1`, and uploads all files.

Pushing a tag also works:

```sh
git tag v0.19.1
git push origin v0.19.1
```

## Update the core from upstream

Keep your fork as `origin` and add the original repo once:

```sh
git remote add upstream https://github.com/vernette/warpscout.git
```

Then merge the latest core:

```sh
git fetch upstream
git merge upstream/master
```

Resolve conflicts if any, test, commit, and create a new release.
