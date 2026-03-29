import 'package:hive/hive.dart';
import '../../domain/entities/playlist.dart';

part 'playlist_model.g.dart';

@HiveType(typeId: 1)
class PlaylistRuleModel extends HiveObject {
  @HiveField(0)
  late String field;

  @HiveField(1)
  late String operator;

  @HiveField(2)
  dynamic value;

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
  String? coverImage;

  @HiveField(4)
  late DateTime createdAt;

  @HiveField(5)
  late DateTime updatedAt;

  @HiveField(6)
  late String createdBy;

  @HiveField(7)
  late bool isSmartPlaylist;

  @HiveField(8)
  late List<PlaylistRuleModel> rules;

  @HiveField(9)
  late int sortOrder;

  @HiveField(10)
  late int totalDurationMs;

  @HiveField(11)
  late int totalTracks;

  @HiveField(12)
  late bool isPinned;

  @HiveField(13)
  String? colorTag;

  @HiveField(14)
  late int visibilityIndex;

  @HiveField(15)
  DateTime? lastPlayed;

  @HiveField(16)
  late List<String> trackIds;

  PlaylistModel();

  factory PlaylistModel.fromEntity(Playlist playlist) {
    return PlaylistModel()
      ..id = playlist.id
      ..name = playlist.name
      ..description = playlist.description
      ..coverImage = playlist.coverImage
      ..createdAt = playlist.createdAt
      ..updatedAt = playlist.updatedAt
      ..createdBy = playlist.createdBy
      ..isSmartPlaylist = playlist.isSmartPlaylist
      ..rules = playlist.rules.map((r) => PlaylistRuleModel.fromEntity(r)).toList()
      ..sortOrder = playlist.sortOrder
      ..totalDurationMs = playlist.totalDuration.inMilliseconds
      ..totalTracks = playlist.totalTracks
      ..isPinned = playlist.isPinned
      ..colorTag = playlist.colorTag
      ..visibilityIndex = playlist.visibility.index
      ..lastPlayed = playlist.lastPlayed
      ..trackIds = List<String>.from(playlist.trackIds);
  }

  Playlist toEntity() => Playlist(
        id: id,
        name: name,
        description: description,
        coverImage: coverImage,
        createdAt: createdAt,
        updatedAt: updatedAt,
        createdBy: createdBy,
        isSmartPlaylist: isSmartPlaylist,
        rules: rules.map((r) => r.toEntity()).toList(),
        sortOrder: sortOrder,
        totalDuration: Duration(milliseconds: totalDurationMs),
        totalTracks: totalTracks,
        isPinned: isPinned,
        colorTag: colorTag,
        visibility: PlaylistVisibility.values[visibilityIndex],
        lastPlayed: lastPlayed,
        trackIds: List<String>.from(trackIds),
      );
}
