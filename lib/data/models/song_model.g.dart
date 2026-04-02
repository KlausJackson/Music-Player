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
      ..genre = (fields[3] as List).cast<String>()
      ..durationMs = fields[4] as int
      ..filePath = fields[5] as String
      ..fileSize = fields[6] as int
      ..bitrate = fields[7] as int?
      ..sampleRate = fields[8] as int?
      ..lyrics = fields[9] as String?
      ..dateAdded = fields[10] as DateTime
      ..lastPlayed = fields[11] as DateTime?
      ..playCount = fields[12] as int
      ..isFavorite = fields[13] as bool
      ..tags = (fields[14] as List).cast<String>();
  }

  @override
  void write(BinaryWriter writer, SongModel obj) {
    writer
      ..writeByte(15)
      ..writeByte(0)
      ..write(obj.id)
      ..writeByte(1)
      ..write(obj.title)
      ..writeByte(2)
      ..write(obj.artist)
      ..writeByte(3)
      ..write(obj.genre)
      ..writeByte(4)
      ..write(obj.durationMs)
      ..writeByte(5)
      ..write(obj.filePath)
      ..writeByte(6)
      ..write(obj.fileSize)
      ..writeByte(7)
      ..write(obj.bitrate)
      ..writeByte(8)
      ..write(obj.sampleRate)
      ..writeByte(9)
      ..write(obj.lyrics)
      ..writeByte(10)
      ..write(obj.dateAdded)
      ..writeByte(11)
      ..write(obj.lastPlayed)
      ..writeByte(12)
      ..write(obj.playCount)
      ..writeByte(13)
      ..write(obj.isFavorite)
      ..writeByte(14)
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
