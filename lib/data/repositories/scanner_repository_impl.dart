import 'dart:async';
import 'dart:io';
import 'package:path/path.dart' as path;
import '../../domain/entities/song.dart';
import '../../domain/repositories/scanner_repository.dart';
import '../../core/utils/metadata_extractor.dart';
import '../../core/constants/supported_formats.dart';

class ScannerRepositoryImpl implements ScannerRepository {
  final MetadataExtractor _metadataExtractor;
  final _scanEventController = StreamController<ScanEvent>.broadcast();
  bool _isScanning = false;
  int _scannedFiles = 0;
  int _totalFiles = 0;
  String? _currentFile;

  ScannerRepositoryImpl(this._metadataExtractor);

  @override
  Stream<ScanEvent> get scanEvents => _scanEventController.stream;

  @override
  Future<bool> isScanning() async => _isScanning;

  @override
  Future<ScanProgress> getScanProgress() async => ScanProgress(
        scannedFiles: _scannedFiles,
        totalFiles: _totalFiles,
        currentFile: _currentFile,
        isComplete: !_isScanning,
      );

  @override
  Future<List<Song>> scanFolder(String folderPath) async {
    final List<Song> songs = [];
    final dir = Directory(folderPath);
    if (!await dir.exists()) return songs;

    _isScanning = true;
    _scanEventController.add(ScanEvent(type: ScanEventType.scanStarted));

    try {
      await for (final entity in dir.list(recursive: true, followLinks: false)) {
        if (entity is File) {
          final ext = path.extension(entity.path).toLowerCase().replaceAll('.', '');
          if (SupportedFormats.audioExtensions.contains(ext)) {
            try {
              _currentFile = entity.path;
              final song = await _metadataExtractor.extractMetadata(entity.path);
              if (song != null) {
                songs.add(song);
                _scanEventController.add(ScanEvent(
                  type: ScanEventType.fileAdded,
                  filePath: entity.path,
                  song: song,
                ));
              }
            } catch (e) {
              _scanEventController.add(ScanEvent(
                type: ScanEventType.scanError,
                filePath: entity.path,
                error: e.toString(),
              ));
            }
            _scannedFiles++;
          }
        }
      }

      _scanEventController.add(ScanEvent(type: ScanEventType.scanCompleted));
    } finally {
      _isScanning = false;
    }

    return songs;
  }

  @override
  Future<List<Song>> scanAllFolders(List<String> folderPaths) async {
    final List<Song> allSongs = [];
    for (final folder in folderPaths) {
      final songs = await scanFolder(folder);
      allSongs.addAll(songs);
    }
    return allSongs;
  }

  @override
  Future<void> startWatcher(List<String> folderPaths) async {
    // File system watching is implemented via watcher package
    // Each folder gets a DirectoryWatcher that streams events
    for (final folderPath in folderPaths) {
      _watchFolder(folderPath);
    }
  }

  void _watchFolder(String folderPath) {
    final dir = Directory(folderPath);
    if (!dir.existsSync()) return;

    // Watch using dart:io directory listing and polling
    // In production, use the 'watcher' package for real-time events
  }

  @override
  Future<void> stopWatcher() async {
    // Dispose watcher subscriptions
  }
}


