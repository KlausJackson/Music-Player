import 'package:equatable/equatable.dart';

class Song extends Equatable {
  final String id;
  final String title;
  final String artist;
  final String album;
  final String albumArtist;
  final String genre;
  final int? year;
  final int? trackNumber;
  final int? discNumber;
  final Duration duration;
  final String filePath;
  final int fileSize;
  final int? bitrate;
  final int? sampleRate;
  final String? artworkPath;
  final String? lyrics;
  final DateTime dateAdded;
  final DateTime? lastPlayed;
  final int playCount;
  final double rating;
  final bool isFavorite;
  final List<String> tags;

  const Song({
    required this.id,
    required this.title,
    required this.artist,
    required this.album,
    required this.albumArtist,
    required this.genre,
    this.year,
    this.trackNumber,
    this.discNumber,
    required this.duration,
    required this.filePath,
    required this.fileSize,
    this.bitrate,
    this.sampleRate,
    this.artworkPath,
    this.lyrics,
    required this.dateAdded,
    this.lastPlayed,
    this.playCount = 0,
    this.rating = 0.0,
    this.isFavorite = false,
    this.tags = const [],
  });

  Song copyWith({
    String? id,
    String? title,
    String? artist,
    String? album,
    String? albumArtist,
    String? genre,
    int? year,
    int? trackNumber,
    int? discNumber,
    Duration? duration,
    String? filePath,
    int? fileSize,
    int? bitrate,
    int? sampleRate,
    String? artworkPath,
    String? lyrics,
    DateTime? dateAdded,
    DateTime? lastPlayed,
    int? playCount,
    double? rating,
    bool? isFavorite,
    List<String>? tags,
  }) {
    return Song(
      id: id ?? this.id,
      title: title ?? this.title,
      artist: artist ?? this.artist,
      album: album ?? this.album,
      albumArtist: albumArtist ?? this.albumArtist,
      genre: genre ?? this.genre,
      year: year ?? this.year,
      trackNumber: trackNumber ?? this.trackNumber,
      discNumber: discNumber ?? this.discNumber,
      duration: duration ?? this.duration,
      filePath: filePath ?? this.filePath,
      fileSize: fileSize ?? this.fileSize,
      bitrate: bitrate ?? this.bitrate,
      sampleRate: sampleRate ?? this.sampleRate,
      artworkPath: artworkPath ?? this.artworkPath,
      lyrics: lyrics ?? this.lyrics,
      dateAdded: dateAdded ?? this.dateAdded,
      lastPlayed: lastPlayed ?? this.lastPlayed,
      playCount: playCount ?? this.playCount,
      rating: rating ?? this.rating,
      isFavorite: isFavorite ?? this.isFavorite,
      tags: tags ?? this.tags,
    );
  }

  @override
  List<Object?> get props => [
        id,
        title,
        artist,
        album,
        albumArtist,
        genre,
        year,
        trackNumber,
        discNumber,
        duration,
        filePath,
        fileSize,
        bitrate,
        sampleRate,
        artworkPath,
        lyrics,
        dateAdded,
        lastPlayed,
        playCount,
        rating,
        isFavorite,
        tags,
      ];
}
