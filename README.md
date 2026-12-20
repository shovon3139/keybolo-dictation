# keybolo

<p align="center"><img src="assets/onboarding/keybolo-logo.png" width="88" alt="keybolo"></p>

<p align="center"><b>Free, local dictation for Windows.</b><br>
Hold a shortcut, speak, and the text lands at the cursor in whatever app you're in.</p>

<p align="center">No account · No cloud · No subscription · MIT licensed</p>

![keybolo General settings, dark theme](docs/images/keybolo/general-dark.png)

**Contents:** [How it works](#how-it-works) · [Install](#install) · [Features](#features) · [Screenshots](#screenshots) · [Themes](#themes) · [Models](#models) · [CLI & MCP](#cli--mcp) · [Privacy](#privacy) · [Platforms](#platforms) · [Built on Hex](#built-on-hex)

## How it works

1. Hold the shortcut (default: **Left Alt**), or double-tap it to toggle, and speak.
2. A speech model running on your own PC transcribes you - live text appears in
   the floating HUD while you talk.
3. Let go, and the text is pasted at the cursor in the app you were in.

The first run downloads a speech model once; after that keybolo works fully
offline. It lives in the system tray, and the main window is only for settings,
history and tools. There is no account, no telemetry and no paid tier.

## Install

### Windows installer (recommended)

1. Download `keybolo-setup-<version>-windows-x64.exe` from
   [Releases](https://github.com/shovon3139/keybolo-dictation/releases).
2. Run it. It is a per-user install - **no admin rights needed**. It installs to
   `%APPDATA%\keybolo`, adds a Start Menu entry, and puts the `keybolo` command
   on your PATH.
3. The installer is not code-signed yet, so Windows SmartScreen may warn on
   first run: click **More info → Run anyway**.
4. Open keybolo from the Start Menu (or the tray). Walk through onboarding,
   download a speech model when asked, then hold the shortcut and talk.

Updating: install a newer setup from Releases over the old one, or let the app
update itself when a release is published.

Uninstalling: Windows Settings → Apps → **keybolo** → Uninstall (or run the
uninstaller in `%APPDATA%\keybolo\uninstall`). Your settings, history and
models are kept, so reinstalling picks up where you left off.

### From source

Requirements on Windows:

- Rust (edition 2024) with the MSVC toolchain
- CMake (for the speech engine)
- The Vulkan SDK (GPU backend; a CPU-only build works without it)
- Inno Setup 6 (only to build the installer)

```sh
cargo build --release --bin keybolo
```

Then run `target\release\keybolo.exe`. The Windows installer is built with:

```powershell
scripts\build-windows-installer.ps1 -Executable target\release\keybolo.exe -Version 1.0.0 -Arch x86_64 -OutDir dist
```

## Features

### Dictation
- Hold-to-talk and toggle dictation with a global shortcut, in any app
- Live text while speaking, pasted at the cursor when you finish
- Floating dictation HUD with listening states and a live level
- Configurable shortcut, shortcut side (left/right/both), and alternative shortcut rules
- Shortcut modes: hold or double-tap, hold only, or tap to toggle
- Paste picker: choose how and where the result is pasted
- Paste last dictation again (Ctrl+Alt+V on Windows)
- Drop-and-transcribe: drop an audio file to transcribe it
- Configurable microphone and input device
- Sound feedback with selectable sound sets
- "Turn off the mic when not dictating" option
- "Use another microphone instead of Bluetooth" option

### Languages
- Multilingual transcription
- "Only my languages" mode: pick the languages you speak (English, Bengali,
  Japanese, ...) and it auto-detects between them
- Translation of dictated text

### History
- Every dictation saved locally
- Browse, search, copy, re-paste and reuse past transcriptions
- Per-entry detail: raw transcript, app, processing and model
- "+ Vocabulary" straight from an entry
- Retention settings: 7 days (default), 30 days, or forever
- Optional audio retention (audio is not kept by default)

### Meetings
- Record and transcribe meetings locally
- Meeting capsules (summary cards), notes, and chapters
- Export a meeting as Markdown
- Speaker diarization and meeting tags through Labs
- 7-day retention by default, then the files move to the Trash

### Captures & Annotate (Scrawl)
- Screen capture with thumbnails
- Annotate and draw on captures while talking over them (F9)
- Auto-send rules, and configurable keep durations for video and annotations
- Annotation folder configurable (`%LOCALAPPDATA%\keybolo\annotations`)

### Models
- Local speech models: download once, run offline
- Model manager: browse, download, switch, and import your own GGUF models
- Model details and hardware/platform checks (GPU via DirectML/Vulkan, or CPU)
- Many models across languages and sizes

### Output & text tools
- Modes: Clean Prose, Notes Writer, Code & Tech
- Vocabulary: one list of names and custom words the model should know
- Cleanup of filler words, formatting of numbers, emails and links
- Translation
- A per-dictation processing pipeline with a live try box
- "Dictate without processing" for a raw paste

### Practice
- Practice mode: a sandbox to try dictation safely before using it everywhere

### Appearance
- Eight themes, each in dark and light (see [Themes](#themes))
- Dark, light or system mode
- Accent colors

### Settings & system integration
- New card-based settings: general, capture, microphone, shortcut, platform, output
- Start at login, run in the tray, release the mic while idle
- Tray icon with a quick menu
- Global hotkeys and `keybolo://` deep links
- Single instance and window lifecycle management
- Accessibility support
- What's new screen, and a Labs section for experimental features
- Interface language selection

### Developer / power user
- `keybolo` CLI (see [CLI & MCP](#cli--mcp))
- Local MCP server to connect keybolo to AI agents and tools
- Agent card integration: install the keybolo skill into Claude Code, Codex,
  OpenCode or Pi
- Headless rendering and debugging tooling in developer builds

## Screenshots

<p align="center"><i>UI previews from the keybolo design.</i></p>

| General (dark) | General (light) |
|---|---|
| ![General](docs/images/keybolo/general-dark.png) | ![General light](docs/images/keybolo/general-light.png) |

| Output & Tools | Models & Languages |
|---|---|
| ![Output & Tools](docs/images/keybolo/output-dark.png) | ![Models & Languages](docs/images/keybolo/models-dark.png) |

| Practice | History |
|---|---|
| ![Practice](docs/images/keybolo/practice-dark.png) | ![History](docs/images/keybolo/history-dark.png) |

| Meetings | Annotate |
|---|---|
| ![Meetings](docs/images/keybolo/meetings-dark.png) | ![Annotate](docs/images/keybolo/annotate-dark.png) |

| Labs | What's new |
|---|---|
| ![Labs](docs/images/keybolo/labs-dark.png) | ![What's new](docs/images/keybolo/whatsnew-dark.png) |

| Floating dictation HUD |
|---|
| ![Dictation HUD](docs/images/keybolo/hud-dark.png) |

## Themes

Eight themes, each with a dark and a light variant:

| Theme | Character |
|---|---|
| **Signature** | Neon electric blue on obsidian (dark), solar orange on warm white (light) |
| **Frost Glass** | Smoked sapphire translucent glass, high blur |
| **Apple Precision** | Cupertino-clean neutral greys |
| **1980s Synth CRT** | Monospace phosphor terminal |
| **Windows XP Luna** | Luna blue (light), Royale Noir / Zune (dark) |
| **Cartoon Cel** | Bold ink outlines and hard shadows |
| **Nothing Dot-Matrix** | Industrial monochrome with signal red |
| **Alena Warm Mist** | Soft peach and lavender mist |

## Models

keybolo downloads one model on first run and can switch between many in
Settings → Models & Languages, for example:

- **Parakeet Unified English** - streaming English, writes while you talk
- **Whisper large-v3-turbo** - almost any language, reads your vocabulary
- **Cohere Transcribe 2** - multilingual with auto-detect and word timing
- **Moonshine Tiny** - fast CPU model for laptops
- And more: multilingual and single-language models, with hardware/VRAM checks
- **Import your own GGUF model** with "Import local model".

Models are stored under `%LOCALAPPDATA%\keybolo`, shared with the Hugging Face
cache, and are never uploaded anywhere.

## CLI & MCP

The `keybolo` command controls the running app and works on files:

```sh
keybolo status                      # what the running app is doing
keybolo dictation start|stop|toggle  # drive dictation from a script
keybolo transcribe meeting.m4a      # print a recording's transcript
keybolo history                     # your past dictations
keybolo meetings list               # recorded meetings
keybolo settings <key> <value>       # read or change any setting
keybolo quit                        # quit the app (--force if busy)
keybolo restart                     # quit and reopen
keybolo completions <shell>          # shell completions
```

`keybolo transcribe` reads WAV, AIFF, CAF, FLAC, MP3, AAC, Ogg, WebM, MKV and
MP4/M4A/MOV (including a video's soundtrack).

`keybolo mcp` is a local Model Context Protocol server over stdio. Point an MCP
client at it:

```json
{
  "mcpServers": {
    "keybolo": { "command": "keybolo", "args": ["mcp"] }
  }
}
```

It serves your meetings read-only - `list_meetings`, `search_transcripts`,
`get_transcript`, `get_meeting_notes`, `get_chapters` - needs no API key, and
never sends audio or text anywhere.

## Privacy

- **100% local processing** - nothing leaves your PC
- **No account** and no cloud telemetry
- **All data stays on your machine**: history, meetings, captures, annotations,
  settings and models in `%APPDATA%\keybolo` and `%LOCALAPPDATA%\keybolo`
- Dictation audio is not kept by default

## Platforms

Windows 10/11 is the primary platform (x64). macOS and Linux support lives in
the codebase but has not been shipped yet.

## Built on Hex

keybolo is a fork of [Hex](https://github.com/anomalyco/hex), the local voice
dictation app by Anomaly. It keeps Hex's MIT license: Hex's copyright notice
lives in [LICENSE](LICENSE), and the models and components it bundles are
listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
