import 'dart:io';
import 'package:flutter_media_metadata/flutter_media_metadata.dart';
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
      final retriever = MetadataRetriever();
      await retriever.setFile(file);
      final metadata = await retriever.metadata;

      final title = metadata.trackName ?? _getTitleFromPath(filePath);
      final artist =
          metadata.trackArtistNames?.join(', ') ?? _getArtistFromPath(filePath);

      return Song(
        id: _uuid.v4(),
        title: title ?? p.basenameWithoutExtension(filePath),
        artist: artist ?? 'Unknown Artist',
        album: metadata.albumName ?? 'Unknown Album',
        albumArtist: metadata.albumArtistName ?? artist ?? 'Unknown Artist',
        genre: metadata.genre ?? '',
        year: metadata.year != null ? int.tryParse(metadata.year!) : null,
        trackNumber: metadata.trackNumber,
        discNumber: metadata.discNumber,
        duration: metadata.trackDuration != null
            ? Duration(milliseconds: metadata.trackDuration!)
            : Duration.zero,
        filePath: filePath,
        fileSize: stat.size,
        bitrate: metadata.bitrate,
        sampleRate: metadata.sampleRate,
        artworkPath: null,
        dateAdded: DateTime.now(),
      );
    } catch (_) {
      return _createSongFromFilename(filePath);
    }
  }

  Song? _createSongFromFilename(String filePath) {
    try {
      final file = File(filePath);
      final stat = file.statSync();
      final basename = p.basenameWithoutExtension(filePath);

      String title = basename;
      String artist = 'Unknown Artist';

      if (basename.contains(' - ')) {
        final parts = basename.split(' - ');
        if (parts.length >= 2) {
          artist = parts[0].trim();
          title = parts.sublist(1).join(' - ').trim();
        }
      }

      return Song(
        id: const Uuid().v4(),
        title: title,
        artist: artist,
        album: 'Unknown Album',
        albumArtist: artist,
        genre: '',
        duration: Duration.zero,
        filePath: filePath,
        fileSize: stat.size,
        dateAdded: DateTime.now(),
      );
    } catch (_) {
      return null;
    }
  }

  String? _getTitleFromPath(String filePath) =>
      p.basenameWithoutExtension(filePath);

  String? _getArtistFromPath(String filePath) {
    final basename = p.basenameWithoutExtension(filePath);
    if (basename.contains(' - ')) {
      return basename.split(' - ').first.trim();
    }
    return null;
  }
}
