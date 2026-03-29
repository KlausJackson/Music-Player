import 'package:equatable/equatable.dart';

enum PlaylistVisibility { private, public, localOnly }

class PlaylistRule extends Equatable {
  final String field;
  final String operator;
  final dynamic value;

  const PlaylistRule({
    required this.field,
    required this.operator,
    required this.value,
  });

  @override
  List<Object?> get props => [field, operator, value];

  Map<String, dynamic> toJson() => {
        'field': field,
        'operator': operator,
        'value': value,
      };

  factory PlaylistRule.fromJson(Map<String, dynamic> json) => PlaylistRule(
        field: json['field'] as String,
        operator: json['operator'] as String,
        value: json['value'],
      );
}

class Playlist extends Equatable {
  final String id;
  final String name;
  final String? description;
  final String? coverImage;
  final DateTime createdAt;
  final DateTime updatedAt;
  final String createdBy;
  final bool isSmartPlaylist;
  final List<PlaylistRule> rules;
  final int sortOrder;
  final Duration totalDuration;
  final int totalTracks;
  final bool isPinned;
  final String? colorTag;
  final PlaylistVisibility visibility;
  final DateTime? lastPlayed;
  final List<String> trackIds;

  const Playlist({
    required this.id,
    required this.name,
    this.description,
    this.coverImage,
    required this.createdAt,
    required this.updatedAt,
    required this.createdBy,
    this.isSmartPlaylist = false,
    this.rules = const [],
    this.sortOrder = 0,
    this.totalDuration = Duration.zero,
    this.totalTracks = 0,
    this.isPinned = false,
    this.colorTag,
    this.visibility = PlaylistVisibility.localOnly,
    this.lastPlayed,
    this.trackIds = const [],
  });

  Playlist copyWith({
    String? id,
    String? name,
    String? description,
    String? coverImage,
    DateTime? createdAt,
    DateTime? updatedAt,
    String? createdBy,
    bool? isSmartPlaylist,
    List<PlaylistRule>? rules,
    int? sortOrder,
    Duration? totalDuration,
    int? totalTracks,
    bool? isPinned,
    String? colorTag,
    PlaylistVisibility? visibility,
    DateTime? lastPlayed,
    List<String>? trackIds,
  }) {
    return Playlist(
      id: id ?? this.id,
      name: name ?? this.name,
      description: description ?? this.description,
      coverImage: coverImage ?? this.coverImage,
      createdAt: createdAt ?? this.createdAt,
      updatedAt: updatedAt ?? this.updatedAt,
      createdBy: createdBy ?? this.createdBy,
      isSmartPlaylist: isSmartPlaylist ?? this.isSmartPlaylist,
      rules: rules ?? this.rules,
      sortOrder: sortOrder ?? this.sortOrder,
      totalDuration: totalDuration ?? this.totalDuration,
      totalTracks: totalTracks ?? this.totalTracks,
      isPinned: isPinned ?? this.isPinned,
      colorTag: colorTag ?? this.colorTag,
      visibility: visibility ?? this.visibility,
      lastPlayed: lastPlayed ?? this.lastPlayed,
      trackIds: trackIds ?? this.trackIds,
    );
  }

  @override
  List<Object?> get props => [
        id,
        name,
        description,
        coverImage,
        createdAt,
        updatedAt,
        createdBy,
        isSmartPlaylist,
        rules,
        sortOrder,
        totalDuration,
        totalTracks,
        isPinned,
        colorTag,
        visibility,
        lastPlayed,
        trackIds,
      ];
}
