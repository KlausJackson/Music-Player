import 'dart:convert';
import 'package:collection/collection.dart';
import 'package:crypto/crypto.dart';
import '../../domain/entities/song.dart';
import '../../domain/entities/music_library.dart';
import '../../domain/repositories/library_repository.dart';
import '../datasources/local/hive_local_datasource.dart';
import '../models/song_model.dart';

class LibraryRepositoryImpl implements LibraryRepository {
  final HiveLocalDataSource _dataSource;

  LibraryRepositoryImpl(this._dataSource);

  @override
  Future<List<Song>> getAllSongs() async {
    final models = await _dataSource.getAllSongs();
    return models.map((m) => m.toEntity()).toList();
  }

  @override
  Future<Song?> getSongById(String id) async {
    final model = await _dataSource.getSong(id);
    return model?.toEntity();
  }

  @override
  Future<void> saveSong(Song song) async {
    await _dataSource.saveSong(SongModel.fromEntity(song));
  }

  @override
  Future<void> deleteSong(String id) async {
    await _dataSource.deleteSong(id);
  }

  @override
  Future<void> updateSong(Song song) async {
    await _dataSource.saveSong(SongModel.fromEntity(song));
  }

  @override
  Future<List<Song>> searchSongs(String query) async {
    final all = await getAllSongs();
    final lower = query.toLowerCase();
    return all.where((s) {
      return s.title.toLowerCase().contains(lower) ||
          s.artist.toLowerCase().contains(lower) ||
          s.album.toLowerCase().contains(lower);
    }).toList();
  }

  @override
  Future<List<Song>> getSongsByArtist(String artistId) async {
    final all = await getAllSongs();
    return all
        .where((s) => _artistId(s.artist) == artistId)
        .toList();
  }

  @override
  Future<List<Song>> getSongsByAlbum(String albumId) async {
    final all = await getAllSongs();
    return all
        .where((s) => _albumId(s.album, s.albumArtist) == albumId)
        .toList();
  }

  @override
  Future<List<Song>> getSongsByGenre(String genreId) async {
    final all = await getAllSongs();
    return all.where((s) => _genreId(s.genre) == genreId).toList();
  }

  @override
  Future<List<Song>> getRecentlyAdded({int limit = 50}) async {
    final all = await getAllSongs();
    all.sort((a, b) => b.dateAdded.compareTo(a.dateAdded));
    return all.take(limit).toList();
  }

  @override
  Future<List<Song>> getMostPlayed({int limit = 50}) async {
    final all = await getAllSongs();
    all.sort((a, b) => b.playCount.compareTo(a.playCount));
    return all.take(limit).toList();
  }

  @override
  Future<List<Song>> getFavoriteSongs() async {
    final all = await getAllSongs();
    return all.where((s) => s.isFavorite).toList();
  }

  @override
  Future<List<Song>> getSongsByFolder(String folderPath) async {
    final all = await getAllSongs();
    return all.where((s) => s.filePath.startsWith(folderPath)).toList();
  }

  @override
  Future<void> incrementPlayCount(String songId) async {
    final song = await getSongById(songId);
    if (song != null) {
      await updateSong(song.copyWith(playCount: song.playCount + 1));
    }
  }

  @override
  Future<void> updateLastPlayed(String songId, DateTime lastPlayed) async {
    final song = await getSongById(songId);
    if (song != null) {
      await updateSong(song.copyWith(lastPlayed: lastPlayed));
    }
  }

  @override
  Future<void> toggleFavorite(String songId) async {
    final song = await getSongById(songId);
    if (song != null) {
      await updateSong(song.copyWith(isFavorite: !song.isFavorite));
    }
  }

  @override
  Future<void> updateRating(String songId, double rating) async {
    final song = await getSongById(songId);
    if (song != null) {
      await updateSong(song.copyWith(rating: rating));
    }
  }

  @override
  Future<void> addTag(String songId, String tag) async {
    final song = await getSongById(songId);
    if (song != null && !song.tags.contains(tag)) {
      await updateSong(song.copyWith(tags: [...song.tags, tag]));
    }
  }

  @override
  Future<void> removeTag(String songId, String tag) async {
    final song = await getSongById(songId);
    if (song != null) {
      await updateSong(
          song.copyWith(tags: song.tags.where((t) => t != tag).toList()));
    }
  }

  @override
  Future<List<Album>> getAllAlbums() async {
    final songs = await getAllSongs();
    final grouped = groupBy(songs, (s) => _albumId(s.album, s.albumArtist));
    return grouped.entries.map((e) {
      final albumSongs = e.value;
      final first = albumSongs.first;
      final total = albumSongs.fold<Duration>(
          Duration.zero, (acc, s) => acc + s.duration);
      return Album(
        id: e.key,
        name: first.album,
        artist: first.albumArtist,
        artworkPath: first.artworkPath,
        year: first.year,
        trackCount: albumSongs.length,
        totalDuration: total,
        songIds: albumSongs.map((s) => s.id).toList(),
      );
    }).toList()
      ..sort((a, b) => a.name.compareTo(b.name));
  }

  @override
  Future<Album?> getAlbumById(String id) async {
    final albums = await getAllAlbums();
    return albums.firstWhereOrNull((a) => a.id == id);
  }

  @override
  Future<List<Album>> searchAlbums(String query) async {
    final all = await getAllAlbums();
    final lower = query.toLowerCase();
    return all
        .where((a) =>
            a.name.toLowerCase().contains(lower) ||
            a.artist.toLowerCase().contains(lower))
        .toList();
  }

  @override
  Future<List<Artist>> getAllArtists() async {
    final songs = await getAllSongs();
    final grouped = groupBy(songs, (s) => _artistId(s.artist));
    final albums = await getAllAlbums();
    return grouped.entries.map((e) {
      final artistSongs = e.value;
      final firstName = artistSongs.first.artist;
      final artistAlbums =
          albums.where((a) => _artistId(a.artist) == e.key).toList();
      return Artist(
        id: e.key,
        name: firstName,
        songCount: artistSongs.length,
        albumCount: artistAlbums.length,
        albumIds: artistAlbums.map((a) => a.id).toList(),
        songIds: artistSongs.map((s) => s.id).toList(),
      );
    }).toList()
      ..sort((a, b) => a.name.compareTo(b.name));
  }

  @override
  Future<Artist?> getArtistById(String id) async {
    final artists = await getAllArtists();
    return artists.firstWhereOrNull((a) => a.id == id);
  }

  @override
  Future<List<Artist>> searchArtists(String query) async {
    final all = await getAllArtists();
    final lower = query.toLowerCase();
    return all.where((a) => a.name.toLowerCase().contains(lower)).toList();
  }

  @override
  Future<List<Genre>> getAllGenres() async {
    final songs = await getAllSongs();
    final grouped = groupBy(
        songs.where((s) => s.genre.isNotEmpty), (s) => _genreId(s.genre));
    return grouped.entries.map((e) {
      final genreSongs = e.value;
      return Genre(
        id: e.key,
        name: genreSongs.first.genre,
        songCount: genreSongs.length,
        songIds: genreSongs.map((s) => s.id).toList(),
      );
    }).toList()
      ..sort((a, b) => a.name.compareTo(b.name));
  }

  @override
  Future<Genre?> getGenreById(String id) async {
    final genres = await getAllGenres();
    return genres.firstWhereOrNull((g) => g.id == id);
  }

  @override
  Future<int> getTotalSongCount() async {
    final songs = await getAllSongs();
    return songs.length;
  }

  @override
  Future<Duration> getTotalDuration() async {
    final songs = await getAllSongs();
    return songs.fold<Duration>(Duration.zero, (acc, s) => acc + s.duration);
  }

  @override
  Future<ListeningStats?> getListeningStats(String songId) async {
    final song = await getSongById(songId);
    if (song == null) return null;
    return ListeningStats(
      songId: songId,
      totalPlays: song.playCount,
      totalListenTime: song.duration * song.playCount,
      lastPlayed: song.lastPlayed,
    );
  }

  @override
  Future<List<List<Song>>> findDuplicates() async {
    final songs = await getAllSongs();
    final grouped = groupBy(songs, (s) => '${s.title}|${s.artist}');
    return grouped.values.where((g) => g.length > 1).toList();
  }

  @override
  Future<void> saveAllSongs(List<Song> songs) async {
    final models = songs.map((s) => SongModel.fromEntity(s)).toList();
    await _dataSource.saveAllSongs(models);
  }

  @override
  Future<void> deleteAllSongs() async {
    await _dataSource.clearSongs();
  }

  @override
  Future<void> clearLibrary() async {
    await _dataSource.clearSongs();
  }

  // Helpers to create stable IDs from names
  String _artistId(String name) =>
      md5.convert(utf8.encode(name.toLowerCase())).toString();

  String _albumId(String album, String artist) =>
      md5.convert(utf8.encode('$album|$artist'.toLowerCase())).toString();

  String _genreId(String genre) =>
      md5.convert(utf8.encode(genre.toLowerCase())).toString();
}
