import 'package:flutter_test/flutter_test.dart';
import 'package:music_player/domain/entities/song.dart';

void main() {
  final dateAdded = DateTime(2024, 1, 1);

  Song buildSong({
    String id = 'test-id-1',
    String title = 'Test Song',
    String artist = 'Test Artist',
    String album = 'Test Album',
    int playCount = 5,
    double rating = 4.0,
    bool isFavorite = true,
    List<String> tags = const ['tag1', 'tag2'],
  }) {
    return Song(
      id: id,
      title: title,
      artist: artist,
      album: album,
      albumArtist: artist,
      genre: 'Rock',
      year: 2024,
      trackNumber: 1,
      duration: const Duration(minutes: 3, seconds: 45),
      filePath: '/music/test.mp3',
      fileSize: 5242880,
      dateAdded: DateTime(2024, 1, 1),
      playCount: playCount,
      rating: rating,
      isFavorite: isFavorite,
      tags: tags,
    );
  }

  group('Song entity', () {
    test('copyWith preserves unchanged values', () {
      final song = buildSong();
      final copy = song.copyWith(title: 'New Title');
      expect(copy.title, 'New Title');
      expect(copy.artist, song.artist);
      expect(copy.album, song.album);
      expect(copy.playCount, song.playCount);
      expect(copy.isFavorite, song.isFavorite);
    });

    test('copyWith can update all fields', () {
      final song = buildSong();
      final updated = song.copyWith(
        title: 'Updated Title',
        artist: 'Updated Artist',
        playCount: 10,
        rating: 5.0,
        isFavorite: false,
      );
      expect(updated.title, 'Updated Title');
      expect(updated.artist, 'Updated Artist');
      expect(updated.playCount, 10);
      expect(updated.rating, 5.0);
      expect(updated.isFavorite, false);
    });

    test('Equatable props equality works for same data', () {
      final song1 = buildSong();
      final song2 = buildSong();
      expect(song1, equals(song2));
    });

    test('Different id produces unequal songs', () {
      final song1 = buildSong(id: 'id-1');
      final song2 = buildSong(id: 'id-2');
      expect(song1, isNot(equals(song2)));
    });

    test('Default values are correct', () {
      final minimal = Song(
        id: 'id',
        title: 'Title',
        artist: 'Artist',
        album: 'Album',
        albumArtist: 'Artist',
        genre: '',
        duration: Duration.zero,
        filePath: '/music/song.mp3',
        fileSize: 0,
        dateAdded: dateAdded,
      );
      expect(minimal.playCount, 0);
      expect(minimal.rating, 0.0);
      expect(minimal.isFavorite, false);
      expect(minimal.tags, isEmpty);
    });

    test('copyWith updates tags independently', () {
      final song = buildSong(tags: ['tag1', 'tag2']);
      final updated = song.copyWith(tags: ['newtag']);
      expect(updated.tags, ['newtag']);
      expect(song.tags, ['tag1', 'tag2']);
    });

    test('incrementing playCount via copyWith works', () {
      final song = buildSong(playCount: 3);
      final updated = song.copyWith(playCount: song.playCount + 1);
      expect(updated.playCount, 4);
    });
  });
}
