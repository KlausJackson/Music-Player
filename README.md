# Music Player

A player for the music files on your own device. No account and no internet needed.

It runs from one codebase on Windows, macOS, Linux, Android and iOS. See [TODO.md](TODO.md) for
what has been tested on which system.

- **Rust** plays the audio and keeps the library (`src-tauri/`)
- **Svelte + TypeScript** draws the interface (`src/`)
- **Tauri 2** joins the two into an app

## What it does

- Plays mp3, flac, wav, aac, m4a, m4b, ogg, oga, opus, aif and aiff
- 10-band equalizer with presets, speed control, ReplayGain
- Reads tags and covers from files. Your edits stay in the app; the music files are never changed
- Artists, genres and tags you can create, rename and delete without losing songs
- Playlists with drag to reorder, pinning, and M3U import and export
- Search that ignores accents: "da vu" finds "Đà Vũ"
- A Home page where you choose the sections and their order
- Desktop: tray icon, media keys, and a small player that stays on top of other windows
- Android: background playback with controls in the notification and on the lock screen

## Build it

You need [Node.js](https://nodejs.org), [pnpm](https://pnpm.io), [Rust](https://rustup.rs), CMake
and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system.

On Windows with Visual Studio 2026, CMake must be 4.2 or newer. The one that ships with Visual
Studio works.

```
pnpm install
pnpm tauri dev      # run while developing
pnpm tauri build    # make an installer in src-tauri/target/release/bundle
```

Linux also needs `libasound2-dev` and `libayatana-appindicator3-dev`.

### Android

Install the Android SDK, NDK and JDK 17, put CMake and Ninja on `PATH`, then set `ANDROID_HOME`,
`NDK_HOME`, `JAVA_HOME` and `CMAKE_GENERATOR=Ninja`.

```
pnpm tauri android build --debug --apk --target aarch64
```

A release APK has to be [signed](https://tauri.app/distribute/sign/android/) with your own key.

### iOS

Needs a Mac with Xcode: `pnpm tauri ios init`, then `pnpm tauri ios build`. Background playback
also needs the `audio` background mode in the generated `Info.plist`.

## Check it

```
pnpm check                      # interface types
cd src-tauri && cargo test      # audio engine and library
```

## Coming from the Flutter version

The first start on Windows imports songs, edits, play counts, favorites and playlists from the old
app. It only reads the old data. The old code is in `legacy-flutter/`.
