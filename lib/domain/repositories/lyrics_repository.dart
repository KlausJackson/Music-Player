import '../entities/music_library.dart';

abstract class LyricsRepository {
  Future<Lyrics?> getLyrics(String songId);
  Future<Lyrics?> fetchLyrics(String title, String artist);
  Future<void> saveLyrics(Lyrics lyrics);
  Future<void> deleteLyrics(String songId);
  Future<void> updateLyricsText(String songId, String text);
  Future<bool> hasLyrics(String songId);
  Future<List<Lyrics>> getCachedLyrics();
  Future<void> clearLyricsCache();
}
