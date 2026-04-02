import 'package:equatable/equatable.dart';

class Song extends Equatable {
  final String id;
  final String title;
  final String artist;
  final List<String> genre;
  final Duration duration;
  final String filePath;
  final int fileSize;
  final int? bitrate;
  final int? sampleRate;
  final String? lyrics;
  final DateTime dateAdded;
  final DateTime? lastPlayed;
  final int playCount;
  final bool isFavorite;
  final List<String> tags;

  const Song({
    required this.id,
    required this.title,
    required this.artist,
    required this.genre,
    required this.duration,
    required this.filePath,
    required this.fileSize,
    this.bitrate,
    this.sampleRate,
    this.lyrics,
    required this.dateAdded,
    this.lastPlayed,
    this.playCount = 0,
    this.isFavorite = false,
    this.tags = const [],
  });

  Song copyWith({
    String? id,
    String? title,
    String? artist,
    List<String>? genre,
    Duration? duration,
    String? filePath,
    int? fileSize,
    int? bitrate,
    int? sampleRate,
    String? lyrics,
    DateTime? dateAdded,
    DateTime? lastPlayed,
    int? playCount,
    bool? isFavorite,
    List<String>? tags,
  }) {
    return Song(
      id: id ?? this.id,
      title: title ?? this.title,
      artist: artist ?? this.artist,
      genre: genre ?? List<String>.from(this.genre),
      duration: duration ?? this.duration,
      filePath: filePath ?? this.filePath,
      fileSize: fileSize ?? this.fileSize,
      bitrate: bitrate ?? this.bitrate,
      sampleRate: sampleRate ?? this.sampleRate,
      lyrics: lyrics ?? this.lyrics,
      dateAdded: dateAdded ?? this.dateAdded,
      lastPlayed: lastPlayed ?? this.lastPlayed,
      playCount: playCount ?? this.playCount,
      isFavorite: isFavorite ?? this.isFavorite,
      tags: tags ?? this.tags,
    );
  }

  @override
  List<Object?> get props => [
        id,
        title,
        artist,
        genre,
        duration,
        filePath,
        fileSize,
        bitrate,
        sampleRate,
        lyrics,
        dateAdded,
        lastPlayed,
        playCount,
        isFavorite,
        tags,
      ];
}
