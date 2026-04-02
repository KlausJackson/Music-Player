import 'package:hive/hive.dart';
import '../../domain/entities/playlist.dart';

part 'playlist_model.g.dart';

// playlist rule model: defines a single rule for smart playlists, 
// such as "artist contains 'Beatles'" or "genre is 'Rock'". 
// Each rule consists of a field (e.g., artist, genre), an operator 
// (e.g., contains, is), and a value (e.g., 'Beatles', 'Rock').
@HiveType(typeId: 1)
class PlaylistRuleModel extends HiveObject {
  @HiveField(0)
  late String field; // e.g., "artist", "genre"

  @HiveField(1)
  late String operator; // e.g., "contains", "is"

  @HiveField(2)
  dynamic value; // e.g., "Beatles", "Rock"

  PlaylistRuleModel();

  factory PlaylistRuleModel.fromEntity(PlaylistRule rule) {
    return PlaylistRuleModel()
      ..field = rule.field
      ..operator = rule.operator
      ..value = rule.value;
  }

  PlaylistRule toEntity() => PlaylistRule(
        field: field,
        operator: operator,
        value: value,
      );
}

@HiveType(typeId: 2)
class PlaylistModel extends HiveObject {
  @HiveField(0)
  late String id;

  @HiveField(1)
  late String name;

  @HiveField(2)
  String? description;

  @HiveField(3)
  late DateTime createdAt;

  @HiveField(4)
  late DateTime updatedAt;

  @HiveField(5)
  late bool isSmartPlaylist;

  @HiveField(6)
  late List<PlaylistRuleModel> rules;

  @HiveField(7)
  late int sortOrder;

  @HiveField(8)
  late int totalDurationMs;

  @HiveField(9)
  late int totalTracks; // number of songs in the playlist

  @HiveField(10)
  late bool isPinned;

  @HiveField(11)
  DateTime? lastPlayed; // timestamp of when the playlist was last played, used for sorting by recent activity

  @HiveField(12)
  late List<String> trackIds; // list of song IDs in the playlist, used for regular playlists. For smart playlists, this can be generated dynamically based on the rules.

  PlaylistModel();

  factory PlaylistModel.fromEntity(Playlist playlist) {
    return PlaylistModel()
      ..id = playlist.id
      ..name = playlist.name
      ..description = playlist.description
      ..createdAt = playlist.createdAt
      ..updatedAt = playlist.updatedAt
      ..isSmartPlaylist = playlist.isSmartPlaylist
      ..rules = playlist.rules.map((r) => PlaylistRuleModel.fromEntity(r)).toList()
      ..sortOrder = playlist.sortOrder
      ..totalDurationMs = playlist.totalDuration.inMilliseconds
      ..totalTracks = playlist.totalTracks
      ..isPinned = playlist.isPinned
      ..lastPlayed = playlist.lastPlayed
      ..trackIds = List<String>.from(playlist.trackIds);
  }

  Playlist toEntity() => Playlist(
        id: id,
        name: name,
        description: description,
        createdAt: createdAt,
        updatedAt: updatedAt,
        isSmartPlaylist: isSmartPlaylist,
        rules: rules.map((r) => r.toEntity()).toList(),
        sortOrder: sortOrder,
        totalDuration: Duration(milliseconds: totalDurationMs),
        totalTracks: totalTracks,
        isPinned: isPinned,
        lastPlayed: lastPlayed,
        trackIds: List<String>.from(trackIds),
      );
}
