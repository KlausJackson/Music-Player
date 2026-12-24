# To do

## Requests from the old README and TODO

All are in the new app. Try each one, then delete the line.

- [x] Song details: edit title, artist, album, genres and tags; new tags can be typed in place
- [x] Artists, genres, tags: create, rename, delete (songs stay), add and remove songs
- [x] Playlists: create, rename, pin, delete, reorder, add and remove songs; lists refresh at once
- [x] Artist page: song count and total time on one line, in larger text
- [x] Library tabs scroll sideways on narrow screens; the "recent" tab is gone (it is on Home)
- [x] Home: playlists, recently played, recently added, most played, favorites; choose and reorder.
      The song being played is in the player bar at the bottom of every page
- [x] Player bar: progress, then song and artist, then controls; one line for the last two on wide screens
- [x] Song rows: smaller title, play count
- [x] Queue opens over the player without closing it; the player can be dragged down
- [x] Equalizer presets, and the equalizer now changes the sound
- [x] Desktop: small player on top of other windows, tray icon, media keys, plays with the window closed
- [x] Android: background playback with notification and lock screen controls

## Tested so far

| System | What was checked |
| --- | --- |
| Windows 11 | Import of the old library, playback, seek, speed, shuffle, editing, search, playlists, equalizer, small player, closing to the tray, restart |
| Android 15 emulator | Permission prompt, scan, playback in the background and with the screen off, notification, media keys, Back button, restart |
| Real Android phone | Not yet |
| macOS, Linux, iOS | Not yet. The code is written to support them, but it has never been built there |

## Not done

- [ ] Listen to the equalizer and speed control by ear. Tests measure the sound, but nobody has heard it
- [ ] Sign a release APK with your own key
- [ ] Generate the iOS project on a Mac and turn on background audio
- [ ] M3U import and export on phones
