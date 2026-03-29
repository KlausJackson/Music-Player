import '../entities/song.dart';
import '../entities/music_library.dart';

abstract class LibraryRepository {
  // Songs
  Future<List<Song>> getAllSongs();
  Future<Song?> getSongById(String id);
  Future<void> saveSong(Song song);
  Future<void> deleteSong(String id);
  Future<void> updateSong(Song song);
  Future<List<Song>> searchSongs(String query);
  Future<List<Song>> getSongsByArtist(String artistId);
  Future<List<Song>> getSongsByAlbum(String albumId);
  Future<List<Song>> getSongsByGenre(String genreId);
  Future<List<Song>> getRecentlyAdded({int limit = 50});
  Future<List<Song>> getMostPlayed({int limit = 50});
  Future<List<Song>> getFavoriteSongs();
  Future<List<Song>> getSongsByFolder(String folderPath);
  Future<void> incrementPlayCount(String songId);
  Future<void> updateLastPlayed(String songId, DateTime lastPlayed);
  Future<void> toggleFavorite(String songId);
  Future<void> updateRating(String songId, double rating);
  Future<void> addTag(String songId, String tag);
  Future<void> removeTag(String songId, String tag);

  // Albums
  Future<List<Album>> getAllAlbums();
  Future<Album?> getAlbumById(String id);
  Future<List<Album>> searchAlbums(String query);

  // Artists
  Future<List<Artist>> getAllArtists();
  Future<Artist?> getArtistById(String id);
  Future<List<Artist>> searchArtists(String query);

  // Genres
  Future<List<Genre>> getAllGenres();
  Future<Genre?> getGenreById(String id);

  // Library Stats
  Future<int> getTotalSongCount();
  Future<Duration> getTotalDuration();
  Future<ListeningStats?> getListeningStats(String songId);

  // Duplicate Detection
  Future<List<List<Song>>> findDuplicates();

  // Bulk operations
  Future<void> saveAllSongs(List<Song> songs);
  Future<void> deleteAllSongs();
  Future<void> clearLibrary();
}
