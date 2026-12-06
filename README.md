<p align="center">
  <img src="Resources/AppIcon.png" width="128" height="128" alt="Pipette icon">
</p>

<h1 align="center">Pipette</h1>

<p align="center">
  <b>Pick any color on your screen.</b><br>
  A tiny macOS menu bar color picker, written in Rust with <a href="https://github.com/anomalyco/rune">Rune</a>.
</p>

Press ⌃⌥C, click a pixel in the magnifier, and its color is on your clipboard.

## Features

- **System magnifier.** Uses macOS's own color sampler, so it needs no Screen Recording permission. Esc cancels.
- **Three formats**: HEX `#1E90FF`, RGB `rgb(30, 144, 255)` and HSL `hsl(210, 100%, 56%)`. Pick one from the menu; it is remembered.
- **Recent colors**: the last 8 picks are in the menu. Click one to copy it again in the current format.
- **Feedback**: the copied value shows next to the menu bar icon for a moment.
- **Open at Login** from the menu (works from the installed app).
- **Stays out of the way**: menu bar only, no Dock icon, no windows.

## Install

Requires macOS 13+.

```sh
brew install --cask timrekelj/tap/pipette
```

## Build from source

Requires a recent Rust toolchain and Xcode's command line tools.

```sh
./build.sh           # builds build/Pipette.app
./build.sh install   # also copies it to /Applications and launches it
cargo test           # color conversion and persistence tests
```

Set `SIGN_IDENTITY` to sign with a Developer ID certificate instead of ad-hoc. `./release.sh <version>` signs, notarizes, publishes a GitHub release and updates the Homebrew tap.

`scripts/make_assets.sh` regenerates the tray glyph and app icon from the SVGs in `assets/`.

## Data

Settings and recent colors are stored in `~/Library/Application Support/si.timrekelj.pipette/state.json`.

## License

MIT
