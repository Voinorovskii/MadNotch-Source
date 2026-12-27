# Contributing to MadNotch

Thanks for wanting to help. Bug fixes, features, translations, and documentation are all welcome. MadNotch is licensed under the [MIT license](LICENSE), and by contributing you agree your work is licensed the same way.

## Before you start

For anything larger than a small fix, open an [issue](https://github.com/madriztra/MadNotch/issues) first so we can agree on the approach before you spend time on it.

## Making a change

1. Fork this repository and create a branch for your change.
2. Build on 64-bit Windows with the MSVC Rust toolchain:
   ```powershell
   .\build.ps1
   ```
   See the [README](README.md#build) for build details and the project layout. Run the app and check your change works.
3. Keep the change focused, and match the style of the surrounding code.
4. Open a pull request that says what changed and why.

## Translations

The interface is in English, Indonesian, Persian, Turkish, Azerbaijani, and Russian. English text is the key, and each key lists its translations in the order `id, fa, tr, az, ru`. Update `TR` in `ui/index.html` and `setup/ui.html`, and the menu text in `src/tray.rs`.

Corrections from native speakers are very welcome.

## Security

Please do not open a public issue for a security problem. Use [private vulnerability reporting](https://github.com/madriztra/MadNotch/security/advisories/new) instead.
