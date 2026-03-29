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
      ..value = fields[2];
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
      ..coverImage = fields[3] as String?
      ..createdAt = fields[4] as DateTime
      ..updatedAt = fields[5] as DateTime
      ..createdBy = fields[6] as String
      ..isSmartPlaylist = fields[7] as bool
      ..rules = (fields[8] as List).cast<PlaylistRuleModel>()
      ..sortOrder = fields[9] as int
      ..totalDurationMs = fields[10] as int
      ..totalTracks = fields[11] as int
      ..isPinned = fields[12] as bool
      ..colorTag = fields[13] as String?
      ..visibilityIndex = fields[14] as int
      ..lastPlayed = fields[15] as DateTime?
      ..trackIds = (fields[16] as List).cast<String>();
  }

  @override
  void write(BinaryWriter writer, PlaylistModel obj) {
    writer
      ..writeByte(17)
      ..writeByte(0)
      ..write(obj.id)
      ..writeByte(1)
      ..write(obj.name)
      ..writeByte(2)
      ..write(obj.description)
      ..writeByte(3)
      ..write(obj.coverImage)
      ..writeByte(4)
      ..write(obj.createdAt)
      ..writeByte(5)
      ..write(obj.updatedAt)
      ..writeByte(6)
      ..write(obj.createdBy)
      ..writeByte(7)
      ..write(obj.isSmartPlaylist)
      ..writeByte(8)
      ..write(obj.rules)
      ..writeByte(9)
      ..write(obj.sortOrder)
      ..writeByte(10)
      ..write(obj.totalDurationMs)
      ..writeByte(11)
      ..write(obj.totalTracks)
      ..writeByte(12)
      ..write(obj.isPinned)
      ..writeByte(13)
      ..write(obj.colorTag)
      ..writeByte(14)
      ..write(obj.visibilityIndex)
      ..writeByte(15)
      ..write(obj.lastPlayed)
      ..writeByte(16)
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
