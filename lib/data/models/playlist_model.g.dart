// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'playlist_model.dart';

// **************************************************************************
// TypeAdapterGenerator
// **************************************************************************

class PlaylistRuleModelAdapter extends TypeAdapter<PlaylistRuleModel> {
  @override
  final int typeId = 1;

  @override
  PlaylistRuleModel read(BinaryReader reader) {
    final numOfFields = reader.readByte();
    final fields = <int, dynamic>{
      for (int i = 0; i < numOfFields; i++) reader.readByte(): reader.read(),
    };
    return PlaylistRuleModel()
      ..field = fields[0] as String
      ..operator = fields[1] as String
      ..value = fields[2] as dynamic;
  }

  @override
  void write(BinaryWriter writer, PlaylistRuleModel obj) {
    writer
      ..writeByte(3)
      ..writeByte(0)
      ..write(obj.field)
      ..writeByte(1)
      ..write(obj.operator)
      ..writeByte(2)
      ..write(obj.value);
  }

  @override
  int get hashCode => typeId.hashCode;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PlaylistRuleModelAdapter &&
          runtimeType == other.runtimeType &&
          typeId == other.typeId;
}

class PlaylistModelAdapter extends TypeAdapter<PlaylistModel> {
  @override
  final int typeId = 2;

  @override
  PlaylistModel read(BinaryReader reader) {
    final numOfFields = reader.readByte();
    final fields = <int, dynamic>{
      for (int i = 0; i < numOfFields; i++) reader.readByte(): reader.read(),
    };
    return PlaylistModel()
      ..id = fields[0] as String
      ..name = fields[1] as String
      ..description = fields[2] as String?
      ..createdAt = fields[3] as DateTime
      ..updatedAt = fields[4] as DateTime
      ..isSmartPlaylist = fields[5] as bool
      ..rules = (fields[6] as List).cast<PlaylistRuleModel>()
      ..sortOrder = fields[7] as int
      ..totalDurationMs = fields[8] as int
      ..totalTracks = fields[9] as int
      ..isPinned = fields[10] as bool
      ..lastPlayed = fields[11] as DateTime?
      ..trackIds = (fields[12] as List).cast<String>();
  }

  @override
  void write(BinaryWriter writer, PlaylistModel obj) {
    writer
      ..writeByte(13)
      ..writeByte(0)
      ..write(obj.id)
      ..writeByte(1)
      ..write(obj.name)
      ..writeByte(2)
      ..write(obj.description)
      ..writeByte(3)
      ..write(obj.createdAt)
      ..writeByte(4)
      ..write(obj.updatedAt)
      ..writeByte(5)
      ..write(obj.isSmartPlaylist)
      ..writeByte(6)
      ..write(obj.rules)
      ..writeByte(7)
      ..write(obj.sortOrder)
      ..writeByte(8)
      ..write(obj.totalDurationMs)
      ..writeByte(9)
      ..write(obj.totalTracks)
      ..writeByte(10)
      ..write(obj.isPinned)
      ..writeByte(11)
      ..write(obj.lastPlayed)
      ..writeByte(12)
      ..write(obj.trackIds);
  }

  @override
  int get hashCode => typeId.hashCode;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is PlaylistModelAdapter &&
          runtimeType == other.runtimeType &&
          typeId == other.typeId;
}
