import 'package:hive_flutter/hive_flutter.dart';
import '../../models/song_model.dart';
import '../../models/playlist_model.dart';

abstract class HiveBoxNames {
  static const String songs = 'songs';
  static const String playlists = 'playlists';
  static const String settings = 'settings';
  static const String lyrics = 'lyrics';
  static const String cache = 'cache';
}

class HiveLocalDataSource {
  late Box<SongModel> _songsBox;
  late Box<PlaylistModel> _playlistsBox;
  late Box<dynamic> _settingsBox;
  late Box<String> _lyricsBox;

  Future<void> initialize() async {
    await Hive.initFlutter();
    Hive.registerAdapter(SongModelAdapter());
    Hive.registerAdapter(PlaylistRuleModelAdapter());
    Hive.registerAdapter(PlaylistModelAdapter());

    _songsBox = await Hive.openBox<SongModel>(HiveBoxNames.songs);
    _playlistsBox = await Hive.openBox<PlaylistModel>(HiveBoxNames.playlists);
    _settingsBox = await Hive.openBox<dynamic>(HiveBoxNames.settings);
    _lyricsBox = await Hive.openBox<String>(HiveBoxNames.lyrics);
  }

  Box<SongModel> get songsBox => _songsBox;
  Box<PlaylistModel> get playlistsBox => _playlistsBox;
  Box<dynamic> get settingsBox => _settingsBox;
  Box<String> get lyricsBox => _lyricsBox;

  // Song operations
  Future<void> saveSong(SongModel song) async {
    await _songsBox.put(song.id, song);
  }

  Future<void> saveAllSongs(List<SongModel> songs) async {
    final Map<String, SongModel> songMap = {for (var s in songs) s.id: s};
    await _songsBox.putAll(songMap);
  }

  Future<SongModel?> getSong(String id) async => _songsBox.get(id);

  Future<List<SongModel>> getAllSongs() async => _songsBox.values.toList();

  Future<void> deleteSong(String id) async => await _songsBox.delete(id);

  Future<void> clearSongs() async => await _songsBox.clear();

  // Playlist operations
  Future<void> savePlaylist(PlaylistModel playlist) async {
    await _playlistsBox.put(playlist.id, playlist);
  }

  Future<PlaylistModel?> getPlaylist(String id) async => _playlistsBox.get(id);

  Future<List<PlaylistModel>> getAllPlaylists() async =>
      _playlistsBox.values.toList();

  Future<void> deletePlaylist(String id) async =>
      await _playlistsBox.delete(id);

  // Settings operations
  Future<void> saveSetting(String key, dynamic value) async {
    await _settingsBox.put(key, value);
  }

  dynamic getSetting(String key, {dynamic defaultValue}) =>
      _settingsBox.get(key, defaultValue: defaultValue);

  // Lyrics operations
  Future<void> saveLyrics(String songId, String lyricsJson) async {
    await _lyricsBox.put(songId, lyricsJson);
  }

  String? getLyrics(String songId) => _lyricsBox.get(songId);

  Future<void> deleteLyrics(String songId) async =>
      await _lyricsBox.delete(songId);

  Future<void> clearLyrics() async => await _lyricsBox.clear();

  Future<void> close() async {
    await _songsBox.close();
    await _playlistsBox.close();
    await _settingsBox.close();
    await _lyricsBox.close();
  }
}
