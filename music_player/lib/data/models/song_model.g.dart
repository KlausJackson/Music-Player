// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'song_model.dart';

// **************************************************************************
// TypeAdapterGenerator
// **************************************************************************

class SongModelAdapter extends TypeAdapter<SongModel> {
  @override
  final int typeId = 0;

  @override
  SongModel read(BinaryReader reader) {
    final numOfFields = reader.readByte();
    final fields = <int, dynamic>{
      for (int i = 0; i < numOfFields; i++) reader.readByte(): reader.read(),
    };
    return SongModel()
      ..id = fields[0] as String
      ..title = fields[1] as String
      ..artist = fields[2] as String
      ..album = fields[3] as String
      ..albumArtist = fields[4] as String
      ..genre = fields[5] as String
      ..year = fields[6] as int?
      ..trackNumber = fields[7] as int?
      ..discNumber = fields[8] as int?
      ..durationMs = fields[9] as int
      ..filePath = fields[10] as String
      ..fileSize = fields[11] as int
      ..bitrate = fields[12] as int?
      ..sampleRate = fields[13] as int?
      ..artworkPath = fields[14] as String?
      ..lyrics = fields[15] as String?
      ..dateAdded = fields[16] as DateTime
      ..lastPlayed = fields[17] as DateTime?
      ..playCount = fields[18] as int
      ..rating = fields[19] as double
      ..isFavorite = fields[20] as bool
      ..tags = (fields[21] as List).cast<String>();
  }

  @override
  void write(BinaryWriter writer, SongModel obj) {
    writer
      ..writeByte(22)
      ..writeByte(0)
      ..write(obj.id)
      ..writeByte(1)
      ..write(obj.title)
      ..writeByte(2)
      ..write(obj.artist)
      ..writeByte(3)
      ..write(obj.album)
      ..writeByte(4)
      ..write(obj.albumArtist)
      ..writeByte(5)
      ..write(obj.genre)
      ..writeByte(6)
      ..write(obj.year)
      ..writeByte(7)
      ..write(obj.trackNumber)
      ..writeByte(8)
      ..write(obj.discNumber)
      ..writeByte(9)
      ..write(obj.durationMs)
      ..writeByte(10)
      ..write(obj.filePath)
      ..writeByte(11)
      ..write(obj.fileSize)
      ..writeByte(12)
      ..write(obj.bitrate)
      ..writeByte(13)
      ..write(obj.sampleRate)
      ..writeByte(14)
      ..write(obj.artworkPath)
      ..writeByte(15)
      ..write(obj.lyrics)
      ..writeByte(16)
      ..write(obj.dateAdded)
      ..writeByte(17)
      ..write(obj.lastPlayed)
      ..writeByte(18)
      ..write(obj.playCount)
      ..writeByte(19)
      ..write(obj.rating)
      ..writeByte(20)
      ..write(obj.isFavorite)
      ..writeByte(21)
      ..write(obj.tags);
  }

  @override
  int get hashCode => typeId.hashCode;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is SongModelAdapter &&
          runtimeType == other.runtimeType &&
          typeId == other.typeId;
}
