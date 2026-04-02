# music_player

add a tick in front of these requirement if you finished them so i can check your work when i run the app.

[just_audio_windows]: Broadcast playback event error: Error accessing BufferingProgress. Using default value of 1.
AudioBloc: Starting playback
AudioBloc: Updating play statistics
AudioBloc: Song playback started successfully
-- song doesn't play, it shows Pause button instead, at the end of the song duration, it shows 00:00, and the dot that shows where it's at on the song duration doesn't move. when using seek, it doesn't work. press play button -> from pause to play icon -> it works, it's playing the music, but still shows 00:00 at the end and song progress bar doesn't work or run at all, song replays when user try to use it.
using next song button: change to next song but still shows 00:00, and progress bar doesn't run, when user try to use it, it works and progress bar runs again, the end shows time duration now.
song replays from the beginning, and seek to specific time still doesn't work

- [ ] 'Unknown Artist * 00:00' showing for all songs instead of the song duration
- [ ] volumn bar doesn't move, but it does work, and it only move when user slide the speed bar, and when user move the song progress bar.
- [ ] clicking on an artist doesn't open the song list made by that artist, but it plays the first song instead
- [ ] with no need to show image for song, save storage and screen space -> select song, song can show at the bottom with name, full functionalities buttons (play, pause, next, previous, shuffle, repeat), user click or pull up -> shows full song details (every field in the song model) and list of playlists that contain this song
- [ ] song details aren't working when click on song details in the three dots menu of the song card
- [ ] when adding or deleting new folder path to the folder list to scan, the component didn't rebuild and show new added / removed folder path (the function works fine, as expected)
- [ ] add function to add songs to genre list in genre tab (genre list is gonna be hardcoded), so song model is gonna have genre list field just like tags
- [ ] add function to crud tags for songs, add tags tab
- [ ] most played tab should show top 100 most played songs, and should show play count for each song
- [ ] user should be allow to edit song details, album, artist details, playlist details. each tab (album, artist, playlist, genre, tags) should be able to add/remove songs from it.
- [ ] recently added songs should show 20 recently added songs based on the time they were added in app or from file system storage (depends on which solution is easier to implement)
- [ ] create equalizer model to store equalizer custom settings

- [ ] add widgets in home screen to show (each of these are separate widgets that can be added/removed/rearranged by user):
    - [ ] 1. recently played songs
    - [ ] 2. recently added songs
    - [ ] 3. top played songs
    - [ ] 4. song being played now
    - [ ] 5. playlists (showing playlist name and number of songs in it)
    - [ ] 6. favorite songs (songs that user marked as favorite)
