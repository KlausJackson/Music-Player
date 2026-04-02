abstract class AppConstants {
  static const String appName = 'Music Player';
  static const String version = '1.0.0';

  // Default values
  static const double defaultPlaybackSpeed = 1.0;
  static const double minPlaybackSpeed = 0.1;
  static const double maxPlaybackSpeed = 2.0;
  static const double playbackSpeedStep = 0.05;
  static const int defaultCacheSizeMb = 500;
  static const int defaultSmartShuffleThreshold = 10; // Minimum number of songs to enable smart shuffle

  // Hive box names
  static const String songsBox = 'songs';
  static const String equalizersBox = 'equalizers';
  static const String playlistsBox = 'playlists';
  static const String settingsBox = 'settings';
  static const String lyricsBox = 'lyrics';

  // Settings keys
  static const String keyMusicFolders = 'music_folders';
  static const String keyLyricsAutoFetch = 'lyrics_auto_fetch';
  static const String keyAudioQuality = 'audio_quality'; // ?
  static const String keyCacheSizeLimit = 'cache_size_limit';
  static const String keyPlaybackSpeed = 'playback_speed';
  static const String keyVolume = 'volume';
  static const String keyReplayGain = 'replay_gain'; // ?
  static const String keyEqualizerEnabled = 'equalizer_enabled';
  static const String keyEqualizerBands = 'equalizer_bands';
  static const String keyEqualizerPreset = 'equalizer_preset';
  static const String keySmartShuffleThreshold = 'smart_shuffle_threshold';
  static const String keyLyricsApiKey = 'lyrics_api_key';

  // Lyrics API
  static const String lyricsApiBaseUrl = 'https://api.lyrics.ovh/v1';
  static const String lyricsOvhBaseUrl = 'https://api.lyrics.ovh/v1';

  // Cache folders
  static const String lyricsCacheFolder = 'lyrics_cache';
}
