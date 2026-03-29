import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'package:uuid/uuid.dart';
import '../../domain/entities/playlist.dart';
import '../../domain/entities/song.dart';
import '../../domain/repositories/playlist_repository.dart';
import '../datasources/local/hive_local_datasource.dart';
import '../models/playlist_model.dart';
import 'library_repository_impl.dart';

class PlaylistRepositoryImpl implements PlaylistRepository {
  final HiveLocalDataSource _dataSource;
  final LibraryRepositoryImpl _libraryRepo;
  static const _uuid = Uuid();
  final _playlistsController =
      StreamController<List<Playlist>>.broadcast();

  PlaylistRepositoryImpl(this._dataSource, this._libraryRepo);

  @override
  Future<List<Playlist>> getAllPlaylists() async {
    final models = await _dataSource.getAllPlaylists();
    return models.map((m) => m.toEntity()).toList()
      ..sort((a, b) {
        if (a.isPinned && !b.isPinned) return -1;
        if (!a.isPinned && b.isPinned) return 1;
        return a.sortOrder.compareTo(b.sortOrder);
      });
  }

  @override
  Future<Playlist?> getPlaylistById(String id) async {
    final model = await _dataSource.getPlaylist(id);
    return model?.toEntity();
  }

  @override
  Future<void> createPlaylist(Playlist playlist) async {
    await _dataSource.savePlaylist(PlaylistModel.fromEntity(playlist));
    _notifyListeners();
  }

  @override
  Future<void> updatePlaylist(Playlist playlist) async {
    await _dataSource.savePlaylist(PlaylistModel.fromEntity(
      playlist.copyWith(updatedAt: DateTime.now()),
    ));
    _notifyListeners();
  }

  @override
  Future<void> deletePlaylist(String id) async {
    await _dataSource.deletePlaylist(id);
    _notifyListeners();
  }

  @override
  Future<void> addSongToPlaylist(String playlistId, String songId) async {
    final playlist = await getPlaylistById(playlistId);
    if (playlist == null) return;
    if (playlist.trackIds.contains(songId)) return;
    final updated = playlist.copyWith(
      trackIds: [...playlist.trackIds, songId],
      totalTracks: playlist.totalTracks + 1,
      updatedAt: DateTime.now(),
    );
    await updatePlaylist(updated);
  }

  @override
  Future<void> removeSongFromPlaylist(String playlistId, String songId) async {
    final playlist = await getPlaylistById(playlistId);
    if (playlist == null) return;
    final updated = playlist.copyWith(
      trackIds: playlist.trackIds.where((id) => id != songId).toList(),
      totalTracks: (playlist.totalTracks - 1).clamp(0, playlist.totalTracks),
      updatedAt: DateTime.now(),
    );
    await updatePlaylist(updated);
  }

  @override
  Future<void> reorderSongs(
      String playlistId, int oldIndex, int newIndex) async {
    final playlist = await getPlaylistById(playlistId);
    if (playlist == null) return;
    final ids = List<String>.from(playlist.trackIds);
    final item = ids.removeAt(oldIndex);
    ids.insert(newIndex, item);
    await updatePlaylist(playlist.copyWith(trackIds: ids));
  }

  @override
  Future<List<Song>> getPlaylistSongs(String playlistId) async {
    final playlist = await getPlaylistById(playlistId);
    if (playlist == null) return [];
    final songs = <Song>[];
    for (final id in playlist.trackIds) {
      final song = await _libraryRepo.getSongById(id);
      if (song != null) songs.add(song);
    }
    return songs;
  }

  @override
  Future<Playlist> duplicatePlaylist(String playlistId) async {
    final original = await getPlaylistById(playlistId);
    if (original == null) throw Exception('Playlist not found');
    final copy = original.copyWith(
      id: _uuid.v4(),
      name: '${original.name} (copy)',
      createdAt: DateTime.now(),
      updatedAt: DateTime.now(),
      isPinned: false,
    );
    await createPlaylist(copy);
    return copy;
  }

  @override
  Future<String> exportPlaylistToM3U(String playlistId) async {
    final songs = await getPlaylistSongs(playlistId);
    final playlist = await getPlaylistById(playlistId);
    final buffer = StringBuffer();
    buffer.writeln('#EXTM3U');
    buffer.writeln('#PLAYLIST:${playlist?.name ?? playlistId}');
    for (final song in songs) {
      buffer.writeln(
          '#EXTINF:${song.duration.inSeconds},${song.artist} - ${song.title}');
      buffer.writeln(song.filePath);
    }
    return buffer.toString();
  }

  @override
  Future<String> exportPlaylistToJson(String playlistId) async {
    final playlist = await getPlaylistById(playlistId);
    final songs = await getPlaylistSongs(playlistId);
    final data = {
      'playlist': {
        'id': playlist?.id,
        'name': playlist?.name,
        'description': playlist?.description,
      },
      'tracks': songs
          .map((s) => {
                'id': s.id,
                'title': s.title,
                'artist': s.artist,
                'album': s.album,
                'filePath': s.filePath,
              })
          .toList(),
    };
    return jsonEncode(data);
  }

  @override
  Future<Playlist> importPlaylistFromM3U(String filePath) async {
    final file = File(filePath);
    final lines = await file.readAsLines();
    String name = 'Imported Playlist';
    final trackPaths = <String>[];

    for (final line in lines) {
      if (line.startsWith('#PLAYLIST:')) {
        name = line.substring('#PLAYLIST:'.length).trim();
      } else if (!line.startsWith('#') && line.isNotEmpty) {
        trackPaths.add(line.trim());
      }
    }

    final songs = await _libraryRepo.getAllSongs();
    final trackIds = <String>[];
    for (final path in trackPaths) {
      final song = songs.firstWhere(
        (s) => s.filePath == path,
        orElse: () => songs.first,
      );
      if (songs.any((s) => s.filePath == path)) {
        trackIds.add(song.id);
      }
    }

    final playlist = Playlist(
      id: _uuid.v4(),
      name: name,
      createdAt: DateTime.now(),
      updatedAt: DateTime.now(),
      createdBy: 'import',
      trackIds: trackIds,
      totalTracks: trackIds.length,
    );
    await createPlaylist(playlist);
    return playlist;
  }

  @override
  Future<Playlist> importPlaylistFromJson(String filePath) async {
    final file = File(filePath);
    final json = jsonDecode(await file.readAsString()) as Map<String, dynamic>;
    final info = json['playlist'] as Map<String, dynamic>;
    final tracks = json['tracks'] as List<dynamic>;

    final trackIds = tracks
        .map((t) => (t as Map<String, dynamic>)['id'] as String)
        .toList();

    final playlist = Playlist(
      id: _uuid.v4(),
      name: info['name'] as String? ?? 'Imported',
      description: info['description'] as String?,
      createdAt: DateTime.now(),
      updatedAt: DateTime.now(),
      createdBy: 'import',
      trackIds: trackIds,
      totalTracks: trackIds.length,
    );
    await createPlaylist(playlist);
    return playlist;
  }

  @override
  Future<List<Song>> evaluateSmartPlaylist(Playlist playlist) async {
    if (!playlist.isSmartPlaylist) return [];
    final allSongs = await _libraryRepo.getAllSongs();
    return allSongs.where((song) {
      return playlist.rules.every((rule) => _evaluateRule(song, rule));
    }).toList();
  }

  bool _evaluateRule(Song song, PlaylistRule rule) {
    dynamic songValue;
    switch (rule.field) {
      case 'playCount':
        songValue = song.playCount;
        break;
      case 'rating':
        songValue = song.rating;
        break;
      case 'isFavorite':
        songValue = song.isFavorite;
        break;
      case 'genre':
        songValue = song.genre;
        break;
      case 'artist':
        songValue = song.artist;
        break;
      case 'album':
        songValue = song.album;
        break;
      default:
        return false;
    }

    switch (rule.operator) {
      case '>':
        return (songValue as num) > (rule.value as num);
      case '<':
        return (songValue as num) < (rule.value as num);
      case '>=':
        return (songValue as num) >= (rule.value as num);
      case '<=':
        return (songValue as num) <= (rule.value as num);
      case '==':
        return songValue == rule.value;
      case '!=':
        return songValue != rule.value;
      case 'contains':
        return songValue.toString().contains(rule.value.toString());
      default:
        return false;
    }
  }

  @override
  Future<void> pinPlaylist(String playlistId) async {
    final playlist = await getPlaylistById(playlistId);
    if (playlist != null) {
      await updatePlaylist(playlist.copyWith(isPinned: true));
    }
  }

  @override
  Future<void> unpinPlaylist(String playlistId) async {
    final playlist = await getPlaylistById(playlistId);
    if (playlist != null) {
      await updatePlaylist(playlist.copyWith(isPinned: false));
    }
  }

  @override
  Future<List<Playlist>> getPinnedPlaylists() async {
    final all = await getAllPlaylists();
    return all.where((p) => p.isPinned).toList();
  }

  @override
  Stream<List<Playlist>> watchAllPlaylists() => _playlistsController.stream;

  void _notifyListeners() async {
    final playlists = await getAllPlaylists();
    _playlistsController.add(playlists);
  }

  void dispose() {
    _playlistsController.close();
  }
}
