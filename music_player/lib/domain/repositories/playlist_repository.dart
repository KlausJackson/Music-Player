import '../entities/playlist.dart';
import '../entities/song.dart';

abstract class PlaylistRepository {
  Future<List<Playlist>> getAllPlaylists();
  Future<Playlist?> getPlaylistById(String id);
  Future<void> createPlaylist(Playlist playlist);
  Future<void> updatePlaylist(Playlist playlist);
  Future<void> deletePlaylist(String id);
  Future<void> addSongToPlaylist(String playlistId, String songId);
  Future<void> removeSongFromPlaylist(String playlistId, String songId);
  Future<void> reorderSongs(String playlistId, int oldIndex, int newIndex);
  Future<List<Song>> getPlaylistSongs(String playlistId);
  Future<Playlist> duplicatePlaylist(String playlistId);
  Future<String> exportPlaylistToM3U(String playlistId);
  Future<String> exportPlaylistToJson(String playlistId);
  Future<Playlist> importPlaylistFromM3U(String filePath);
  Future<Playlist> importPlaylistFromJson(String filePath);
  Future<List<Song>> evaluateSmartPlaylist(Playlist playlist);
  Future<void> pinPlaylist(String playlistId);
  Future<void> unpinPlaylist(String playlistId);
  Future<List<Playlist>> getPinnedPlaylists();
  Stream<List<Playlist>> watchAllPlaylists();
}
