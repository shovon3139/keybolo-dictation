# keybolo

<p align="center"><img src="assets/onboarding/keybolo-logo.png" width="88" alt="keybolo"></p>

<p align="center"><b>Free, local dictation for Windows.</b><br>
Hold a shortcut, speak, and the text lands at the cursor in whatever app you're in.</p>

<p align="center">No account · No cloud · No subscription · MIT licensed</p>

![keybolo General settings, dark theme](docs/images/keybolo/general-dark.png)

## What it does

- **Dictation anywhere** - hold-to-talk or tap-to-toggle with a global shortcut;
  live text while you speak, pasted at the cursor.
- **100% local** - speech is transcribed on your own PC. Models download once,
  then everything works offline.
- **Multilingual** - many languages, plus "Only my languages" mode that
  auto-detects between the ones you speak.
- **History** - every dictation saved locally: search, copy, re-paste.
- **Output & text tools** - modes (clean prose, notes writer, code & tech),
  vocabulary, translation, and a per-dictation processing pipeline.
- **Meetings** - record and transcribe calls locally, with summary capsules.
- **Annotate (Scrawl)** - capture the screen, draw on it, talk over it.
- **Practice** - try dictation safely before using it everywhere.
- **Themes** - eight themes, each in dark and light: Signature, Frost Glass,
  Apple Precision, 1980s Synth CRT, Windows XP Luna, Cartoon Cel, Nothing
  Dot-Matrix, Alena Warm Mist.
- **Agent-friendly** - a `keybolo` CLI, a local MCP server, and `keybolo://`
  deep links.

## Screenshots

<p align="center"><i>UI previews from the keybolo design.</i></p>

| | |
|---|---|
| ![Output & Tools](docs/images/keybolo/output-dark.png) | ![Models & Languages](docs/images/keybolo/models-dark.png) |
| ![Practice](docs/images/keybolo/practice-dark.png) | ![History](docs/images/keybolo/history-dark.png) |
| ![Meetings](docs/images/keybolo/meetings-dark.png) | ![Annotate](docs/images/keybolo/annotate-dark.png) |
| ![Labs](docs/images/keybolo/labs-dark.png) | ![What's new](docs/images/keybolo/whatsnew-dark.png) |

| Light theme | Floating HUD |
|---|---|
| ![General, light theme](docs/images/keybolo/general-light.png) | ![Dictation HUD](docs/images/keybolo/hud-dark.png) |

## Platforms

Windows 10/11 is the primary platform. macOS and Linux support lives in the
codebase but has not been shipped yet.

## Build from source

Requires Rust (edition 2024) with the MSVC toolchain on Windows.

```sh
cargo build --bin keybolo
```

The Windows installer is built with Inno Setup through
`scripts/build-windows-installer.ps1`.

## Built on Hex

keybolo is a fork of [Hex](https://github.com/anomalyco/hex), the local voice
dictation app by Anomaly. It keeps Hex's MIT license: Hex's copyright notice
lives in [LICENSE](LICENSE), and the models and components it bundles are
listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
