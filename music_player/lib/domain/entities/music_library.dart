import 'package:equatable/equatable.dart';

class Album extends Equatable {
  final String id;
  final String name;
  final String artist;
  final String? artworkPath;
  final int? year;
  final int trackCount;
  final Duration totalDuration;
  final List<String> songIds;

  const Album({
    required this.id,
    required this.name,
    required this.artist,
    this.artworkPath,
    this.year,
    this.trackCount = 0,
    this.totalDuration = Duration.zero,
    this.songIds = const [],
  });

  @override
  List<Object?> get props => [id, name, artist, artworkPath, year, trackCount, totalDuration, songIds];
}

class Artist extends Equatable {
  final String id;
  final String name;
  final String? artworkPath;
  final int albumCount;
  final int songCount;
  final List<String> albumIds;
  final List<String> songIds;

  const Artist({
    required this.id,
    required this.name,
    this.artworkPath,
    this.albumCount = 0,
    this.songCount = 0,
    this.albumIds = const [],
    this.songIds = const [],
  });

  @override
  List<Object?> get props => [id, name, artworkPath, albumCount, songCount, albumIds, songIds];
}

class Genre extends Equatable {
  final String id;
  final String name;
  final int songCount;
  final List<String> songIds;

  const Genre({
    required this.id,
    required this.name,
    this.songCount = 0,
    this.songIds = const [],
  });

  @override
  List<Object?> get props => [id, name, songCount, songIds];
}

class LyricsLine extends Equatable {
  final Duration timestamp;
  final String text;

  const LyricsLine({required this.timestamp, required this.text});

  @override
  List<Object?> get props => [timestamp, text];
}

class Lyrics extends Equatable {
  final String songId;
  final String? plainText;
  final List<LyricsLine> syncedLines;
  final String? source;
  final String? language;
  final DateTime fetchedAt;

  const Lyrics({
    required this.songId,
    this.plainText,
    this.syncedLines = const [],
    this.source,
    this.language,
    required this.fetchedAt,
  });

  bool get isSynced => syncedLines.isNotEmpty;

  @override
  List<Object?> get props => [songId, plainText, syncedLines, source, language, fetchedAt];
}

class ListeningStats extends Equatable {
  final String songId;
  final int totalPlays;
  final Duration totalListenTime;
  final DateTime? firstPlayed;
  final DateTime? lastPlayed;
  final Map<String, int> playsByDate;

  const ListeningStats({
    required this.songId,
    this.totalPlays = 0,
    this.totalListenTime = Duration.zero,
    this.firstPlayed,
    this.lastPlayed,
    this.playsByDate = const {},
  });

  @override
  List<Object?> get props => [songId, totalPlays, totalListenTime, firstPlayed, lastPlayed, playsByDate];
}
