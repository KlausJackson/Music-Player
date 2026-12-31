# Music Player

A player for the music files on your own device. No account and no internet needed.

It is written entirely in Rust, interface included: one program of about 20 MB, with no browser
or web view inside. With 636 songs open and playing on Windows 11 it uses about 65 MB of memory at
first, less once it has settled, under 1 % of one processor core and no GPU. About 25 MB of that
is its own; the rest is shared with Windows. Closed to the tray it uses about 7 MB.

Runs on Windows and Android. The code also targets macOS and Linux, but nobody has built it there
yet.

**Contents:** [What it does](#what-it-does) · [Using it](#using-it) ·
[Themes](#themes) · [Playlist files](#playlist-files) · [Where your data is](#where-your-data-is) ·
[Build it](#build-it) · [How it is made](#how-it-is-made)

## What it does

- Plays mp3, flac, wav, aac, m4a, m4b, ogg, oga, opus, aif and aiff
- 10-band equalizer with presets, speed control, ReplayGain
- Reads tags and covers from files. Your edits stay in the app; the music files are never changed
- Artists, genres and tags you can create, rename and delete without losing songs
- Playlists with drag to reorder, pinning, and M3U import and export, also on Android
- Search that ignores accents: "da vu" finds "Đà Vũ"
- A Home page where you choose the sections and their order
- Themes from a JSON file: colours, see-through windows, and effects that follow the music
- Desktop: tray icon, media keys, and a small player that stays on top of other windows
- Android: background playback with controls in the notification and on the lock screen

## Using it

**First start.** Open **Settings** and add the folders your music is in. Android first asks for
access to music files, and starts with the `Music` and `Download` folders. New and deleted files are noticed at every start, or when you press **Scan now**.

**Menus.** Right-click a playlist, artist, genre, tag or song to act on it without opening it. On
a phone, hold your finger on it. The ⋮ button opens the same menu.

| On a… | You can |
| --- | --- |
| Playlist | Play, shuffle, add to queue, rename, pin to top, export, delete |
| Artist, genre, tag | Play, shuffle, add to queue, rename, delete |
| Song | Play next, add to queue, add to playlist, go to artist, edit details, remove from this list |

Deleting any of these never deletes a song or a file.

**Keyboard.**

| Key | |
| --- | --- |
| Space | Play or pause |
| ← → | Back or forward 5 seconds |
| Ctrl + F | Search |
| Esc | Close what is on top |
| Tab, Enter, Menu key | Move around, open, show the menu |

**Closing the window** while music plays, or while the mini player is open, keeps the app running;
click the tray icon to open the window again. Otherwise closing ends the app. Settings has a switch
for each of the two; with both off, closing always ends it.

**Starting with Windows** is a switch in Settings too. The app then waits in the system tray.

The window opens in the middle of the screen the first time, and later where you left it.

## Themes

Open **Settings**, press **Import theme** and choose a JSON file. The folder [`themes`](themes) has
nine to start with. Each picture shows the Home page and the full-window player; click it to see it
larger.

| | |
| --- | --- |
| [![Aurora](previews/aurora.webp)](previews/aurora.webp)<br>**Aurora**<br>Northern lights over dark hills, taller where the music is louder, and now and then a shooting star. For light and dark | [![City Rain](previews/city-rain.webp)](previews/city-rain.webp)<br>**City Rain**<br>A skyline at night. The sound lights the windows from the ground up, rain runs down the cover, and sometimes there is lightning |
| [![Cyber Grid](previews/cyber-grid.webp)](previews/cyber-grid.webp)<br>**Cyber Grid**<br>A dark terminal. The sound fills a grid with blocks, and covers are decoded block by block when a song starts | [![Deep Sea](previews/deep-sea.webp)](previews/deep-sea.webp)<br>**Deep Sea**<br>Seaweed that grows with the sound, jellyfish that swim to the beat, bubbles and sunbeams |
| [![Galaxy](previews/galaxy.webp)](previews/galaxy.webp)<br>**Galaxy**<br>A turning galaxy: low notes light up its heart, high ones its arms. Planets circle the cover | [![Neon Glass](previews/neon-glass.webp)](previews/neon-glass.webp)<br>**Neon Glass**<br>Cold neon with the desktop showing through: waves, sparks and lightning around the cover, glitches on beats |
| [![Neon Mica](previews/neon-mica.webp)](previews/neon-mica.webp)<br>**Neon Mica**<br>Warm neon on Mica: a sun with rays that follow the sound, and a neon tube around covers that flickers on | [![Pop Art](previews/pop-art.webp)](previews/pop-art.webp)<br>**Pop Art**<br>A printed comic, light: the sound in halftone dots, thick frames, and lines of action around the cover |
| [![Sakura](previews/sakura.webp)](previews/sakura.webp)<br>**Sakura**<br>Light and quiet: Mount Fuji, a cherry branch, falling petals, and a pattern of waves that the sound lifts | |

The small player gets the effects too. They run only while music plays, and cost some processor
time; without a theme nothing changes. A see-through window needs Windows.

**Make your own:** copy one, change it, and import it again. A theme with the same `name` replaces
the old one. [THEMES.md](../slimui/THEMES.md) in the `slimui` folder explains every part. This player has:

| Place | |
| --- | --- |
| `window` | Behind everything |
| `cover` | Cover in the bar at the bottom |
| `big-cover` | Cover in the full-window player |
| `row-cover` | Cover of the current song in lists |
| `widget-window`, `widget-cover` | The small player |

| Name in formulas | |
| --- | --- |
| `beat` | Jumps to 1 on a beat, then fades |
| `bass`, `mid`, `treble`, `level` | How strong each part of the sound is, and all of it, 0 to 1 |
| `band(p)` | The same for one pitch, from low (0) to high (1) |
| `play` | 1 while playing. Fades to 0 on pause |
| `since` | Seconds since this song, or playing, started |
| `progress` | How far into the song, 0 to 1 |

Use `play` in what moves, or it stays on screen when the music stops.

## Playlist files

Import and export use M3U, the plain text format that nearly every player understands (VLC,
foobar2000, Winamp, MusicBee, Poweramp and others). Files end in `.m3u8` or `.m3u`.

**To import:** open **Playlists**, press **Import** and choose the file. This is the same on
Windows and Android. On a phone, first put the playlist file somewhere on it, for example in
`Download`, and make sure the songs themselves are on the phone and show up in **Library**. A
playlist file only lists songs; it does not contain them.

**To export:** right-click the playlist (or hold it, on a phone) and choose **Export…**

### The simplest file

One song per line. This is enough:

```
D:\Music\Vũ\Lạ Lùng.mp3
D:\Music\Adele\Hello.flac
```

### A complete file

This is also what the app writes when you export:

```
#EXTM3U
#PLAYLIST:Evening
#EXTINF:264,Vũ - Lạ Lùng
D:\Music\Vũ\Lạ Lùng.mp3
#EXTINF:295,Adele - Hello
D:\Music\Adele\Hello.flac
```

| Line | Meaning | Needed? |
| --- | --- | --- |
| `#EXTM3U` | Says this is an M3U file | No |
| `#PLAYLIST:Evening` | Name of the playlist. Without it, the file's name is used | No |
| `#EXTINF:264,Vũ - Lạ Lùng` | Length in seconds, a comma, then `Artist - Title`. Belongs to the next song line | No, but it helps to find songs that were renamed. The length is ignored |
| `D:\Music\Vũ\Lạ Lùng.mp3` | Where the song is | **Yes**, one per song |
| Other lines that start with `#`, and empty lines | Ignored | |

### How songs can be written

| Form | Example |
| --- | --- |
| Full path, Windows | `D:\Music\Vũ\Lạ Lùng.mp3` |
| Full path, Android | `/storage/emulated/0/Music/Lạ Lùng.mp3` |
| Path starting at the playlist file's folder | `Vũ\Lạ Lùng.mp3` or `./Vũ/Lạ Lùng.mp3` |
| Only the file name | `Lạ Lùng.mp3` |
| Address | `file:///D:/Music/V%C5%A9/L%E1%BA%A1%20L%C3%B9ng.mp3` |

`\` and `/` mean the same, and so do capital and small letters. Internet addresses such as
`https://…` are not supported.

### How a song is found

Only songs already in your library can be added. For each line the app tries, in this order:

1. The exact path
2. The path starting at the playlist file's folder (computers only, because Android doesn't tell
   an app which folder a file came from)
3. The same file name anywhere in your library. If there are several, the one whose folders match
   best: `Rock\Intro.mp3` prefers a file in a folder called `Rock`
4. The `Artist - Title` of the `#EXTINF` line, ignoring accents

Because of steps 3 and 4, a playlist exported on your computer works on your phone, even though
the folders are different.

### Good to know

- Songs that can't be found are skipped, and a message names them. If none are found, no playlist
  is made.
- A song can be in a playlist only once. Repeats are left out.
- Importing always makes a new playlist. It never changes one you have.
- Save the file as **UTF-8** if names have accents. In Notepad: *Save as*, then *Encoding: UTF-8*.
  UTF-16 also works. Anything else is read as Western European, which breaks Vietnamese names.
- PLS, WPL, XSPF and iTunes XML files are not supported. Most players can save as M3U instead.

### Make one yourself

On Windows, this writes a playlist of everything in a folder:

```powershell
Get-ChildItem "D:\Music\Vũ" -Recurse -Include *.mp3, *.flac, *.m4a | ForEach-Object FullName | Set-Content "Vũ.m3u8" -Encoding utf8
```

## Where your data is

Songs, edits, playlists and settings are in one file, `library.db`:

| System | Folder |
| --- | --- |
| Windows | `%APPDATA%\com.musicplayer` |
| macOS | `~/Library/Application Support/com.musicplayer` |
| Linux | `~/.local/share/com.musicplayer` |
| Android | The app's private storage |

Imported themes are next to it, in the folder `themes`.

To make a backup, quit the app and copy that folder. To try something without touching your
library, set `MUSIC_PLAYER_DATA` to an empty folder before starting the app.

Coming from the Flutter version: the first start on a computer imports songs, edits, play counts,
favorites and playlists from the old app. It only reads the old data.

## Build it

| For | Build on | Command | Result |
| --- | --- | --- | --- |
| [Windows](#windows-macos-and-linux) | Windows | `cargo build --release` | `target/release/music-player.exe` |
| [macOS](#windows-macos-and-linux) (never tried) | Mac | `cargo build --release` | `target/release/music-player` |
| [Linux](#windows-macos-and-linux) (never tried) | Linux | `cargo build --release` | `target/release/music-player` |
| [Android](#android-apk) | Any of them | `./gradlew assembleRelease` in `app/android` | `app/android/app/build/outputs/apk/release/app-release.apk` |
| [iPhone, iPad](#iphone-and-ipad-ipa) | Mac | Not possible yet | – |

All of them need [Rust](https://rustup.rs) 1.94 or newer, a C compiler, CMake, and the `slimui`
folder next to this one.

### Windows, macOS and Linux

- **Windows:** Visual Studio with *Desktop development with C++*. With Visual Studio 2026, CMake
  must be 4.2 or newer; the one that comes with Visual Studio works.
- **macOS:** `xcode-select --install` and `brew install cmake`.
- **Linux:** `cmake`, `libasound2-dev` and `libdbus-1-dev` (their names on Debian and Ubuntu).

Run these in this folder:

```
cargo run                 # run while developing
cargo test                # audio engine, library, playlists
cargo build --release     # the program to use or share
```

The result is a single file that needs nothing else. Put it in any folder, for example
`%LOCALAPPDATA%\Music Player`, and pin it to the Start menu or taskbar.

**The `target` folder.** Cargo makes it on the first build and keeps everything there:

| Folder | |
| --- | --- |
| `target/release/` | The finished program, from `cargo build --release` |
| `target/debug/` | The slower one for developing, from `cargo run` and `cargo build` |
| `target/<processor>/release/` | The finished program for another processor, see below |

It grows to several GB. Copy the program out, then delete the folder with `cargo clean`. The next
build makes it again, but takes longer.

**For another processor** of the same system, add its Rust target once and name it when building:

```
rustup target add aarch64-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
```

The result is then in `target/aarch64-pc-windows-msvc/release/`.

| Device | Target |
| --- | --- |
| Windows, Intel or AMD | `x86_64-pc-windows-msvc` |
| Windows on ARM | `aarch64-pc-windows-msvc`, also needs the ARM64 build tools of Visual Studio |
| Mac with Apple chip | `aarch64-apple-darwin` |
| Mac with Intel chip | `x86_64-apple-darwin` |
| Linux, Intel or AMD | `x86_64-unknown-linux-gnu` |
| Linux on ARM | `aarch64-unknown-linux-gnu`, easiest when built on such a computer |

A program for Windows, macOS or Linux is best built on that system.

### Android (.apk)

You need the Android SDK (platform 36, NDK 28.2.13676358, CMake), JDK 17, Ninja on `PATH`, and the
Rust target of the phone. Set `ANDROID_HOME` and `JAVA_HOME`, then:

```
rustup target add aarch64-linux-android    # once
cd app/android
./gradlew assembleRelease
```

On Windows, type `.\gradlew` instead of `./gradlew`. Gradle also builds the Rust part.

| Device | Add to the command | Rust target |
| --- | --- | --- |
| Nearly every phone since 2017 | nothing | `aarch64-linux-android` |
| Old phones with 32 bits | `-Pabi=armeabi-v7a` | `armv7-linux-androideabi` |
| Emulator on a PC | `-Pabi=x86_64` | `x86_64-linux-android` |
| Several in one file | `-Pabi=arm64-v8a,armeabi-v7a` | all of them |

The result is always `app/android/app/build/outputs/apk/release/app-release.apk`, so copy it away
before you build for another device. It needs Android 8 or newer.

**To install it,** copy the file to the phone and tap it there, or connect the phone with USB
debugging on and run `adb install -r app-release.apk`.

It is signed with this computer's debug key, which is enough to install it on any phone. An update
only installs over a version signed with the same key. To use your own key, which app stores
require, create `app/android/keystore.properties` (git ignores it):

```
storeFile=my-key.jks
storePassword=…
keyAlias=…
keyPassword=…
```

Google Play takes an `.aab` instead: `./gradlew bundleRelease` makes
`app/android/app/build/outputs/bundle/release/app-release.aab`.

### iPhone and iPad (.ipa)

**This app can't be built for iOS yet,** so there is no command that makes an `.ipa`. Missing are
an iOS start-up and media controls (what `app/src/android.rs` and `app/android/` do for Android),
iOS support in `slimui`, and an Xcode project.

Once those exist, it takes a Mac with Xcode, because Apple's tools run nowhere else:

1. `rustup target add aarch64-apple-ios`
2. Open the Xcode project and choose your team under *Signing & Capabilities*. A free Apple
   account only installs on your own devices, for 7 days at a time; sharing takes the paid
   developer program.
3. *Product → Archive*, then *Distribute App*. Xcode asks where to save the folder with the
   `.ipa` in it.

## How it is made

| Folder | |
| --- | --- |
| slimui (Rust + Slint) | The interface layer that replaced the web view. |
| `app/ui/` | The screens, in Slint's language |
| `app/src/ui.rs` | Connects the screens to the player |
| `app/src/core.rs` | The player without an interface: library, settings, session |
| `app/src/engine.rs`, `decode.rs`, `dsp.rs`, `queue.rs` | Playing: decoding, equalizer, speed, queue |
| `app/src/show.rs`, `sound.rs` | Themes, and the numbers from the music that they move with |
| `themes/`, `previews/` | Example themes, and their pictures for this page |
| `app/src/library.rs`, `m3u.rs` | Database, scanning, playlist files |
| `app/src/desktop.rs` | Windows, tray, media keys, small player |
| `app/src/android.rs`, `app/android/` | Android start-up and the media service |

<a href="https://slint.dev"><img alt="Made with Slint" src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png" width="160"></a>

The interface uses Slint under its royalty-free license, which asks for this badge on a public
page. Please keep it here if you share the app.
