# keybolo

<p align="center"><img src="assets/onboarding/keybolo-logo.png" width="88" alt="keybolo"></p>

<p align="center"><b>Free, local dictation for Windows.</b><br>
Hold a shortcut, speak, and the text lands at the cursor in whatever app you're in.</p>

<p align="center">No account · No cloud · No subscription · MIT licensed</p>

![keybolo General settings, dark theme](docs/images/keybolo/general-dark.png)

## How it works

1. Hold the shortcut (or double-tap it to toggle) and speak.
2. A speech model running on your own PC transcribes you - live text appears
   in the floating HUD while you talk.
3. Let go, and the text is pasted at the cursor in the app you were in.

Everything stays on your machine: the first run downloads a speech model once,
and from then on keybolo works fully offline. History, meetings, captures and
settings live in `%APPDATA%\keybolo` and `%LOCALAPPDATA%\keybolo`, and nothing
is sent anywhere. There is no account, no telemetry and no paid tier.

keybolo lives quietly in the system tray; the main window is only for settings,
history and tools.

## Install

### Windows installer (recommended)

1. Download `keybolo-setup-<version>-windows-x64.exe` from
   [Releases](https://github.com/shovon3139/keybolo-dictation/releases).
2. Run it. It is a per-user install: no admin rights needed. It installs to
   `%APPDATA%\keybolo`, adds a Start Menu entry and puts the `keybolo` command
   on your PATH.
3. Open keybolo, walk through the short onboarding, and download a speech
   model when asked. Then hold the shortcut and talk.

The installer is not code-signed yet, so Windows SmartScreen may warn on first
run (More info → Run anyway).

Your settings, history and models survive uninstalling and reinstalling.

### From source

Requires Rust (edition 2024) with the MSVC toolchain on Windows.

```sh
cargo build --release --bin keybolo
```

The Windows installer is built with Inno Setup through
`scripts/build-windows-installer.ps1`.

## Features

### Dictation
- Hold-to-talk and toggle dictation with a global shortcut, in any app
- Live text while speaking, pasted at the cursor
- Floating dictation HUD with listening states
- Configurable shortcut, shortcut side, and alternative shortcut rules
- Paste picker, paste-last-dictation, drop-and-transcribe for audio files
- Configurable microphone and sound feedback

### Languages
- Multilingual transcription
- "Only my languages" mode: pick the languages you speak and it
  auto-detects between them (English, Bengali, Japanese, ...)
- Translation of dictated text

### History
- Every dictation saved locally: browse, search, copy, re-paste, reuse
- Retention settings (7 days, 30 days, or forever)
- Audio is not kept by default

### Meetings
- Record and transcribe meetings locally
- Meeting capsules (summary cards), notes, export to Markdown
- Speaker diarization and tags through Labs

### Captures & Annotate (Scrawl)
- Screen capture with thumbnails
- Draw and talk over the capture, then paste or send it
- Annotations kept locally, with auto-send rules

### Models
- Local speech models: download once, run offline
- Model manager: browse, download, switch, import your own GGUF files
- Hardware checks and per-model details
- Many models across languages and sizes

### Output & text tools
- Modes: clean prose, notes writer, code & tech
- Vocabulary: teach it names and custom words
- Cleanup, number/email/link formatting, translation
- A per-dictation processing pipeline, with a live try box

### Practice
- Practice mode: try dictation safely before using it everywhere

### Appearance
- Eight themes, each in dark and light: Signature, Frost Glass, Apple
  Precision, 1980s Synth CRT, Windows XP Luna, Cartoon Cel, Nothing
  Dot-Matrix, Alena Warm Mist
- Dark, light or system, with accent colors

### System integration
- Tray icon with a quick menu, global shortcuts, `keybolo://` deep links
- Start at login, run in tray, single instance, accessibility support
- Native Windows integration (macOS and Linux support lives in the codebase)

### Developer / power user
- `keybolo` CLI: transcribe files, drive the running app, read history
- Local MCP server for AI agents (`keybolo mcp`)
- Agent card integration and headless rendering tools for development

### Privacy
- 100% local processing - nothing leaves your PC
- No account, no cloud telemetry, no subscription
- All data stored on your machine

## The floating HUD

![Dictation HUD](docs/images/keybolo/hud-dark.png)

## Platforms

Windows 10/11 is the primary platform. macOS and Linux support lives in the
codebase but has not been shipped yet.

## Built on Hex

keybolo is a fork of [Hex](https://github.com/anomalyco/hex), the local voice
dictation app by Anomaly. It keeps Hex's MIT license: Hex's copyright notice
lives in [LICENSE](LICENSE), and the models and components it bundles are
listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
