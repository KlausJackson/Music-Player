import 'package:flutter_test/flutter_test.dart';
import 'package:music_player/domain/entities/playlist.dart';

void main() {
  final now = DateTime(2024, 1, 1);

  Playlist buildPlaylist({
    String id = 'playlist-1',
    String name = 'My Playlist',
    bool isSmartPlaylist = false,
    List<PlaylistRule> rules = const [],
    List<String> trackIds = const [],
    bool isPinned = false,
    PlaylistVisibility visibility = PlaylistVisibility.private,
  }) {
    return Playlist(
      id: id,
      name: name,
      createdAt: now,
      updatedAt: now,
      createdBy: 'user',
      isSmartPlaylist: isSmartPlaylist,
      rules: rules,
      trackIds: trackIds,
      isPinned: isPinned,
      visibility: visibility,
    );
  }

  group('Playlist entity', () {
    test('copyWith preserves unchanged values', () {
      final playlist = buildPlaylist(trackIds: ['s1', 's2']);
      final updated = playlist.copyWith(name: 'New Name');
      expect(updated.name, 'New Name');
      expect(updated.id, playlist.id);
      expect(updated.trackIds, playlist.trackIds);
    });

    test('copyWith updates trackIds', () {
      final playlist = buildPlaylist(trackIds: ['s1', 's2']);
      final updated = playlist.copyWith(trackIds: ['s1', 's2', 's3']);
      expect(updated.trackIds, ['s1', 's2', 's3']);
      expect(playlist.trackIds, ['s1', 's2']);
    });

    test('smart playlist flag and rules work', () {
      final smartPlaylist = buildPlaylist(
        isSmartPlaylist: true,
        rules: [
          const PlaylistRule(
              field: 'playCount', operator: '>', value: 10),
        ],
      );
      expect(smartPlaylist.isSmartPlaylist, isTrue);
      expect(smartPlaylist.rules, hasLength(1));
      expect(smartPlaylist.rules.first.field, 'playCount');
      expect(smartPlaylist.rules.first.operator, '>');
      expect(smartPlaylist.rules.first.value, 10);
    });

    test('PlaylistRule toJson and fromJson round-trips', () {
      const rule = PlaylistRule(
          field: 'rating', operator: '>=', value: 4.0);
      final json = rule.toJson();
      final deserialized = PlaylistRule.fromJson(json);
      expect(deserialized, equals(rule));
    });

    test('visibility enum works', () {
      final publicPlaylist = buildPlaylist(
        visibility: PlaylistVisibility.public,
      );
      expect(publicPlaylist.visibility, PlaylistVisibility.public);

      final privatePlaylist = buildPlaylist(
        visibility: PlaylistVisibility.private,
      );
      expect(privatePlaylist.visibility, PlaylistVisibility.private);
    });

    test('isPinned toggles via copyWith', () {
      final playlist = buildPlaylist(isPinned: false);
      final pinned = playlist.copyWith(isPinned: true);
      expect(pinned.isPinned, isTrue);
      expect(playlist.isPinned, isFalse);
    });

    test('Equatable equality holds for same data', () {
      final p1 = buildPlaylist(id: 'same-id', name: 'Same');
      final p2 = buildPlaylist(id: 'same-id', name: 'Same');
      expect(p1, equals(p2));
    });

    test('Different playlists are not equal', () {
      final p1 = buildPlaylist(id: 'id-1');
      final p2 = buildPlaylist(id: 'id-2');
      expect(p1, isNot(equals(p2)));
    });
  });
}
