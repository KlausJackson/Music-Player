import 'package:hive/hive.dart';
import '../../domain/entities/song.dart';

part 'song_model.g.dart';

@HiveType(typeId: 0)
class SongModel extends HiveObject {
  @HiveField(0)
  late String id;

  @HiveField(1)
  late String title;

  @HiveField(2)
  late String artist;

  @HiveField(3)
  late String album;

  @HiveField(4)
  late String albumArtist;

  @HiveField(5)
  late String genre;

  @HiveField(6)
  int? year;

  @HiveField(7)
  int? trackNumber;

  @HiveField(8)
  int? discNumber;

  @HiveField(9)
  late int durationMs;

  @HiveField(10)
  late String filePath;

  @HiveField(11)
  late int fileSize;

  @HiveField(12)
  int? bitrate;

  @HiveField(13)
  int? sampleRate;

  @HiveField(14)
  String? artworkPath;

  @HiveField(15)
  String? lyrics;

  @HiveField(16)
  late DateTime dateAdded;

  @HiveField(17)
  DateTime? lastPlayed;

  @HiveField(18)
  late int playCount;

  @HiveField(19)
  late double rating;

  @HiveField(20)
  late bool isFavorite;

  @HiveField(21)
  late List<String> tags;

  SongModel();

  factory SongModel.fromEntity(Song song) {
    final model = SongModel()
      ..id = song.id
      ..title = song.title
      ..artist = song.artist
      ..album = song.album
      ..albumArtist = song.albumArtist
      ..genre = song.genre
      ..year = song.year
      ..trackNumber = song.trackNumber
      ..discNumber = song.discNumber
      ..durationMs = song.duration.inMilliseconds
      ..filePath = song.filePath
      ..fileSize = song.fileSize
      ..bitrate = song.bitrate
      ..sampleRate = song.sampleRate
      ..artworkPath = song.artworkPath
      ..lyrics = song.lyrics
      ..dateAdded = song.dateAdded
      ..lastPlayed = song.lastPlayed
      ..playCount = song.playCount
      ..rating = song.rating
      ..isFavorite = song.isFavorite
      ..tags = List<String>.from(song.tags);
    return model;
  }

  Song toEntity() => Song(
        id: id,
        title: title,
        artist: artist,
        album: album,
        albumArtist: albumArtist,
        genre: genre,
        year: year,
        trackNumber: trackNumber,
        discNumber: discNumber,
        duration: Duration(milliseconds: durationMs),
        filePath: filePath,
        fileSize: fileSize,
        bitrate: bitrate,
        sampleRate: sampleRate,
        artworkPath: artworkPath,
        lyrics: lyrics,
        dateAdded: dateAdded,
        lastPlayed: lastPlayed,
        playCount: playCount,
        rating: rating,
        isFavorite: isFavorite,
        tags: List<String>.from(tags),
      );
}
