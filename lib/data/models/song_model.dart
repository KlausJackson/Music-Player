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
  late List<String> genre;

  @HiveField(4)
  late int durationMs;

  @HiveField(5)
  late String filePath;

  @HiveField(6)
  late int fileSize;

  /////////////////////////
  // should i delete these?
  @HiveField(7)
  int? bitrate; // in kbps

  @HiveField(8)
  int? sampleRate; // in Hz
  /////////////////////////

  @HiveField(9)
  String? lyrics;

  @HiveField(10)
  late DateTime dateAdded;

  @HiveField(11)
  DateTime? lastPlayed;

  @HiveField(12)
  late int playCount;

  @HiveField(13)
  late bool isFavorite;

  @HiveField(14)
  late List<String> tags;

  SongModel();

  factory SongModel.fromEntity(Song song) {
    final model = SongModel()
      ..id = song.id
      ..title = song.title
      ..artist = song.artist
      ..genre = List<String>.from(song.genre)
      ..durationMs = song.duration.inMilliseconds
      ..filePath = song.filePath
      ..fileSize = song.fileSize
      ..bitrate = song.bitrate
      ..sampleRate = song.sampleRate
      ..lyrics = song.lyrics
      ..dateAdded = song.dateAdded
      ..lastPlayed = song.lastPlayed
      ..playCount = song.playCount
      ..isFavorite = song.isFavorite
      ..tags = List<String>.from(song.tags);
    return model;
  }

  Song toEntity() => Song(
        id: id,
        title: title,
        artist: artist,
        genre: List<String>.from(genre),
        duration: Duration(milliseconds: durationMs),
        filePath: filePath,
        fileSize: fileSize,
        bitrate: bitrate,
        sampleRate: sampleRate,
        lyrics: lyrics,
        dateAdded: dateAdded,
        lastPlayed: lastPlayed,
        playCount: playCount,
        isFavorite: isFavorite,
        tags: List<String>.from(tags),
      );
}
