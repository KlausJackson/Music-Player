import 'package:flutter_test/flutter_test.dart';
import 'package:music_player/data/models/song_model.dart';
import 'package:music_player/domain/entities/song.dart';

void main() {
  final dateAdded = DateTime(2024, 3, 15, 10, 30);

  Song buildSong({
    String id = 'song-model-test-1',
    String title = 'Model Test Song',
    String artist = 'Test Artist',
    String album = 'Test Album',
    int playCount = 7,
    double rating = 3.5,
    bool isFavorite = true,
    List<String> tags = const ['pop', 'test'],
  }) {
    return Song(
      id: id,
      title: title,
      artist: artist,
      album: album,
      albumArtist: artist,
      genre: 'Pop',
      year: 2023,
      trackNumber: 2,
      discNumber: 1,
      duration: const Duration(minutes: 4, seconds: 12),
      filePath: '/music/test.mp3',
      fileSize: 10485760,
      bitrate: 320,
      sampleRate: 44100,
      artworkPath: '/cache/artwork.jpg',
      dateAdded: dateAdded,
      playCount: playCount,
      rating: rating,
      isFavorite: isFavorite,
      tags: tags,
    );
  }

  group('SongModel', () {
    test('fromEntity converts all fields correctly', () {
      final song = buildSong();
      final model = SongModel.fromEntity(song);

      expect(model.id, song.id);
      expect(model.title, song.title);
      expect(model.artist, song.artist);
      expect(model.album, song.album);
      expect(model.albumArtist, song.albumArtist);
      expect(model.genre, song.genre);
      expect(model.year, song.year);
      expect(model.trackNumber, song.trackNumber);
      expect(model.discNumber, song.discNumber);
      expect(model.durationMs, song.duration.inMilliseconds);
      expect(model.filePath, song.filePath);
      expect(model.fileSize, song.fileSize);
      expect(model.bitrate, song.bitrate);
      expect(model.sampleRate, song.sampleRate);
      expect(model.artworkPath, song.artworkPath);
      expect(model.dateAdded, song.dateAdded);
      expect(model.playCount, song.playCount);
      expect(model.rating, song.rating);
      expect(model.isFavorite, song.isFavorite);
      expect(model.tags, song.tags);
    });

    test('toEntity converts all fields correctly', () {
      final song = buildSong();
      final model = SongModel.fromEntity(song);
      final entity = model.toEntity();

      expect(entity.id, song.id);
      expect(entity.title, song.title);
      expect(entity.artist, song.artist);
      expect(entity.album, song.album);
      expect(entity.duration.inMilliseconds, song.duration.inMilliseconds);
      expect(entity.filePath, song.filePath);
      expect(entity.playCount, song.playCount);
      expect(entity.rating, song.rating);
      expect(entity.isFavorite, song.isFavorite);
      expect(entity.tags, song.tags);
    });

    test('round-trip conversion preserves all data', () {
      final original = buildSong(
        id: 'roundtrip-1',
        title: 'Round Trip Song',
        playCount: 42,
        rating: 4.5,
        isFavorite: false,
        tags: ['metal', 'heavy'],
      );
      final model = SongModel.fromEntity(original);
      final restored = model.toEntity();

      expect(restored, equals(original));
    });

    test('duration is preserved via milliseconds conversion', () {
      const duration = Duration(minutes: 5, seconds: 33, milliseconds: 500);
      final song = Song(
        id: 'dur-test',
        title: 'Duration Test',
        artist: 'Artist',
        album: 'Album',
        albumArtist: 'Artist',
        genre: '',
        duration: duration,
        filePath: '/music/dur.mp3',
        fileSize: 0,
        dateAdded: dateAdded,
      );
      final model = SongModel.fromEntity(song);
      final entity = model.toEntity();
      expect(entity.duration.inMilliseconds, duration.inMilliseconds);
    });

    test('nullable fields remain null when not set', () {
      final song = Song(
        id: 'null-test',
        title: 'Null Test',
        artist: 'Artist',
        album: 'Album',
        albumArtist: 'Artist',
        genre: '',
        duration: Duration.zero,
        filePath: '/music/null.mp3',
        fileSize: 0,
        dateAdded: dateAdded,
      );
      final model = SongModel.fromEntity(song);
      expect(model.year, isNull);
      expect(model.artworkPath, isNull);
      expect(model.bitrate, isNull);
      expect(model.sampleRate, isNull);
      expect(model.lastPlayed, isNull);
    });

    test('tags list is independent copy', () {
      final originalTags = ['tag1', 'tag2'];
      final song = buildSong(tags: originalTags);
      final model = SongModel.fromEntity(song);
      model.tags.add('tag3');
      // Original song tags should not be modified
      expect(song.tags, ['tag1', 'tag2']);
    });
  });
}
