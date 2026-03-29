import '../entities/song.dart';

abstract class ScannerRepository {
  Future<List<Song>> scanFolder(String folderPath);
  Future<List<Song>> scanAllFolders(List<String> folderPaths);
  Future<void> startWatcher(List<String> folderPaths);
  Future<void> stopWatcher();
  Stream<ScanEvent> get scanEvents;
  Future<bool> isScanning();
  Future<ScanProgress> getScanProgress();
}

enum ScanEventType { fileAdded, fileRemoved, fileModified, scanStarted, scanCompleted, scanError }

class ScanEvent {
  final ScanEventType type;
  final String? filePath;
  final Song? song;
  final String? error;
  final DateTime timestamp;

  ScanEvent({
    required this.type,
    this.filePath,
    this.song,
    this.error,
    DateTime? timestamp,
  }) : timestamp = timestamp ?? DateTime.now();
}

class ScanProgress {
  final int scannedFiles;
  final int totalFiles;
  final String? currentFile;
  final bool isComplete;

  const ScanProgress({
    this.scannedFiles = 0,
    this.totalFiles = 0,
    this.currentFile,
    this.isComplete = false,
  });

  double get progress => totalFiles > 0 ? scannedFiles / totalFiles : 0;
}
