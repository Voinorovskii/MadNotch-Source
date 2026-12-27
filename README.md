<p align="center"><img src="assets/icon.png" width="112" alt="MadNotch icon"></p>

<h1 align="center">MadNotch</h1>

<p align="center"><b>Source code of MadNotch — an iPhone-style notch for Windows 10 and 11, built in Rust.</b></p>

<p align="center">
  <a href="https://github.com/madriztra/MadNotch/releases/latest"><b>Download</b></a>
  &nbsp;·&nbsp; <a href="https://github.com/madriztra/MadNotch">Releases &amp; issues</a>
  &nbsp;·&nbsp; <a href="#contributing">Contributing</a>
</p>

MadNotch is a free, floating notch that sits at the top of your screen, like the one on an iPhone. It shows what's playing (with synced lyrics and music controls), alarms, a clock, and the weather. The app is native Rust; the notch itself is drawn with WebView2 (via [wry](https://github.com/tauri-apps/wry)), which Windows 10 and 11 already include.

This repository holds the full source. Releases, the download, and the issue tracker live in the [madriztra/MadNotch](https://github.com/madriztra/MadNotch) repository.

## Build

You need [Rust](https://rustup.rs/) with the MSVC toolchain on 64-bit Windows.

```powershell
.\build.ps1
```

This writes `MadNotch.exe` and `MadNotch-Setup.exe` to `dist\`. To build just the app binary:

```powershell
cargo build --release -p madnotch
```

## Project layout

| Path | What it is |
| --- | --- |
| `src/main.rs` | The notch window, panels, and app logic |
| `src/media.rs` | Now playing — reads and controls the current song through the Windows media session (Spotify, browser players, and more) |
| `src/update.rs` | Automatic updates: checks the latest release, verifies its SHA-256, and runs the installer |
| `src/tray.rs` | The system-tray icon: open the panel, show/hide, settings, language, quit |
| `ui/index.html` | The notch interface (HTML/CSS/JS rendered in WebView2) |
| `setup/` | The installer and uninstaller (one self-drawn exe that embeds the app) |
| `assets/` | Icon and build helper |

The interface is available in English, Indonesian, Persian, Turkish, Azerbaijani, and Russian.

## Releasing

Installed apps update themselves from the latest release in [madriztra/MadNotch](https://github.com/madriztra/MadNotch/releases). For a new version:

1. Raise `version` in `Cargo.toml` and `setup/Cargo.toml`.
2. Build, then publish a release tagged `vX.Y.Z` with the file named `MadNotch-Setup.exe`.

GitHub adds the SHA-256 that the app checks. Draft releases and pre-releases are ignored.

## Contributing

Contributions are welcome — bug fixes, features, translations, and documentation.

1. Open an [issue](https://github.com/madriztra/MadNotch/issues) first for anything larger than a small fix, so we can agree on the approach.
2. Fork, create a branch, and make your change. Keep it focused.
3. Build with `.\build.ps1` and make sure the app runs.
4. Open a pull request describing what changed and why.

Please keep the code style consistent with what is already there. By contributing you agree that your contribution is licensed under the project's MIT license.

## Contributors

<table>
  <tr>
    <td align="center"><a href="https://github.com/Vahid2585"><img src="https://github.com/Vahid2585.png?size=96" width="64" alt="Vahid2585"><br><b>Vahid2585</b></a></td>
    <td>Persian, Turkish, and Azerbaijani, multi-file playback, shuffle, repeat, mouse wheel volume, and the build workflow</td>
  </tr>
  <tr>
    <td align="center"><a href="https://github.com/Voinorovskii"><img src="https://github.com/Voinorovskii.png?size=96" width="64" alt="Voinorovskii"><br><b>Voinorovskii</b></a></td>
    <td>Proposed Russian language support</td>
  </tr>
</table>

## License

[MIT](LICENSE) © 2026 madriztra.

MadNotch draws its interface with Microsoft WebView2, which is made by Microsoft and governed by Microsoft's own terms.
