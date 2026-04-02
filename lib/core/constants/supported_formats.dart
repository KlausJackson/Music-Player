abstract class SupportedFormats {
  static const Set<String> audioExtensions = {
    'mp3', 'flac', 'wav', 'aac', 'ogg', 'm4a', 'opus', 'wma', 'aiff', 'ape'
  };

  static const List<String> equalizerPresets = [
    'flat', 'bass_boost', 'treble_boost', 'rock', 'pop', 'classical',
    'jazz', 'hip_hop', 'electronic', 'vocal', 'max_all', 'max_vocal1', 'max_vocal2', 'max_background', 'karaoke1', 'karaoke2', 'karaoke3'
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
    'max_all': [6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
    'max_vocal1': [-4, -3, -2, 2, 4, 5, 4, 2, 0, -1],
    'max_vocal2': [-5, -4, -2, 3, 5, 6, 5, 3, 1, 0],
    'max_background': [4, 3, 2, -2, -4, -5, -4, 2, 3, 4],
    'karaoke1': [6, 5, 4, 2, 0, 0, 0, 2, 4, 5],
    'karaoke2': [5, 4, 3, 1, -1, -2, -1, 1, 3, 4],
    'karaoke3': [4, 3, 2, -2, -4, -5, -4, 2, 3, 4]
  };

  static const List<String> supportedExportFormats = ['m3u', 'json'];
  static const List<String> sortFields = [
    'title', 'dateAdded', 'playCount', 'duration', // 'rating'
  ]; 
  // duration: length of the song in seconds
  // rating: user-assigned rating (1-5 stars)
}
