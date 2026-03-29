import 'dart:convert';
import '../../domain/entities/music_library.dart';
import '../../domain/repositories/lyrics_repository.dart';
import '../datasources/local/hive_local_datasource.dart';
import '../datasources/remote/lyrics_remote_datasource.dart';

class LyricsRepositoryImpl implements LyricsRepository {
  final HiveLocalDataSource _dataSource;
  final LyricsRemoteDataSource _remoteDataSource;

  LyricsRepositoryImpl(this._dataSource, this._remoteDataSource);

  @override
  Future<Lyrics?> getLyrics(String songId) async {
    final json = _dataSource.getLyrics(songId);
    if (json == null) return null;
    return _deserialize(songId, json);
  }

  @override
  Future<Lyrics?> fetchLyrics(String title, String artist) async {
    final plain = await _remoteDataSource.fetchLyrics(artist, title);
    if (plain == null) return null;
    return Lyrics(
      songId: '',
      plainText: plain,
      fetchedAt: DateTime.now(),
      source: 'lyrics.ovh',
    );
  }

  @override
  Future<void> saveLyrics(Lyrics lyrics) async {
    await _dataSource.saveLyrics(lyrics.songId, _serialize(lyrics));
  }

  @override
  Future<void> deleteLyrics(String songId) async {
    await _dataSource.deleteLyrics(songId);
  }

  @override
  Future<void> updateLyricsText(String songId, String text) async {
    final existing = await getLyrics(songId);
    final updated = existing != null
        ? Lyrics(
            songId: existing.songId,
            plainText: text,
            syncedLines: existing.syncedLines,
            source: existing.source,
            language: existing.language,
            fetchedAt: DateTime.now(),
          )
        : Lyrics(
            songId: songId,
            plainText: text,
            fetchedAt: DateTime.now(),
          );
    await saveLyrics(updated);
  }

  @override
  Future<bool> hasLyrics(String songId) async {
    return _dataSource.getLyrics(songId) != null;
  }

  @override
  Future<List<Lyrics>> getCachedLyrics() async {
    final box = _dataSource.lyricsBox;
    return box.keys
        .map((key) {
          final value = _dataSource.getLyrics(key.toString());
          if (value == null) return null;
          return _deserialize(key.toString(), value);
        })
        .whereType<Lyrics>()
        .toList();
  }

  @override
  Future<void> clearLyricsCache() async {
    await _dataSource.clearLyrics();
  }

  String _serialize(Lyrics lyrics) {
    return jsonEncode({
      'plainText': lyrics.plainText,
      'syncedLines': lyrics.syncedLines
          .map((l) => {
                'timestampMs': l.timestamp.inMilliseconds,
                'text': l.text,
              })
          .toList(),
      'source': lyrics.source,
      'language': lyrics.language,
      'fetchedAt': lyrics.fetchedAt.toIso8601String(),
    });
  }

  Lyrics? _deserialize(String songId, String json) {
    try {
      final data = jsonDecode(json) as Map<String, dynamic>;
      final syncedRaw = data['syncedLines'] as List<dynamic>? ?? [];
      final syncedLines = syncedRaw.map((l) {
        final map = l as Map<String, dynamic>;
        return LyricsLine(
          timestamp: Duration(milliseconds: map['timestampMs'] as int),
          text: map['text'] as String,
        );
      }).toList();

      return Lyrics(
        songId: songId,
        plainText: data['plainText'] as String?,
        syncedLines: syncedLines,
        source: data['source'] as String?,
        language: data['language'] as String?,
        fetchedAt: DateTime.parse(data['fetchedAt'] as String),
      );
    } catch (_) {
      return null;
    }
  }
}
