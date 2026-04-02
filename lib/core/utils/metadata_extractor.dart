// lib/core/utils/metadata_extractor.dart
import 'dart:io';
import 'package:uuid/uuid.dart';
import 'package:path/path.dart' as p;
import '../../domain/entities/song.dart';

class MetadataExtractor {
  final _uuid = const Uuid();

  Future<Song?> extractMetadata(String filePath) async {
    final file = File(filePath);
    if (!await file.exists()) return null;

    try {
      final stat = await file.stat();
      final title = p.basenameWithoutExtension(filePath);

      return Song(
        id: _uuid.v4(),
        title: title,
        artist: 'Unknown Artist',
        genre: [], // Now a List<String>
        duration: Duration
            .zero, // Note: Duration usually requires a separate light scan if needed
        filePath: filePath,
        fileSize: stat.size,
        dateAdded: DateTime.now(),
        playCount: 0,
        isFavorite: false,
        tags: [],
      );
    } catch (e) {
      print('Error creating song from path: $e');
      return null;
    }
  }
}
