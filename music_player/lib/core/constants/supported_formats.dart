abstract class SupportedFormats {
  static const Set<String> audioExtensions = {
    'mp3', 'flac', 'wav', 'aac', 'ogg', 'm4a', 'opus', 'wma', 'aiff', 'ape'
  };

  static const List<String> equalizerPresets = [
    'flat', 'bass_boost', 'treble_boost', 'rock', 'pop', 'classical',
    'jazz', 'hip_hop', 'electronic', 'vocal'
  ];

  static const Map<String, List<double>> equalizerPresetValues = {
    'flat': [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    'bass_boost': [6, 5, 4, 2, 0, 0, 0, 0, 0, 0],
    'treble_boost': [0, 0, 0, 0, 0, 2, 4, 5, 6, 6],
    'rock': [4, 3, 2, 0, -1, 0, 2, 3, 4, 4],
    'pop': [-1, 0, 2, 3, 3, 2, 0, -1, -1, -1],
    'classical': [3, 2, 1, 0, -1, 0, 1, 2, 3, 3],
    'jazz': [2, 1, 0, 1, 2, 1, 0, 1, 2, 2],
    'hip_hop': [5, 4, 2, 1, 0, -1, -1, 0, 2, 3],
    'electronic': [4, 3, 2, 0, -2, 0, 2, 3, 4, 4],
    'vocal': [-2, -1, 0, 2, 3, 3, 2, 1, 0, -1],
  };

  static const List<String> supportedExportFormats = ['m3u', 'json'];
  static const List<String> sortFields = [
    'title', 'artist', 'album', 'dateAdded', 'playCount', 'duration', 'rating'
  ];
}
