abstract class AppConstants {
  static const String appName = 'Music Player';
  static const String version = '1.0.0';

  // Default values
  static const double defaultPlaybackSpeed = 1.0;
  static const double minPlaybackSpeed = 0.1;
  static const double maxPlaybackSpeed = 2.0;
  static const double playbackSpeedStep = 0.05;
  static const double defaultCrossfadeDuration = 3.0;
  static const int defaultCacheSizeMb = 500;
  static const int defaultScanFrequencyMinutes = 30;
  static const int defaultSmartShuffleThreshold = 50;

  // Hive box names
  static const String songsBox = 'songs';
  static const String playlistsBox = 'playlists';
  static const String settingsBox = 'settings';
  static const String lyricsBox = 'lyrics';

  // Settings keys
  static const String keyMusicFolders = 'music_folders';
  static const String keyScanFrequency = 'scan_frequency';
  static const String keyLyricsAutoFetch = 'lyrics_auto_fetch';
  static const String keyAudioQuality = 'audio_quality';
  static const String keyCrossfadeDuration = 'crossfade_duration';
  static const String keyCacheSizeLimit = 'cache_size_limit';
  static const String keyDarkTheme = 'dark_theme';
  static const String keyDynamicColor = 'dynamic_color';
  static const String keyPlaybackSpeed = 'playback_speed';
  static const String keyGaplessPlayback = 'gapless_playback';
  static const String keyVolume = 'volume';
  static const String keyReplayGain = 'replay_gain';
  static const String keyEqualizerEnabled = 'equalizer_enabled';
  static const String keyEqualizerBands = 'equalizer_bands';
  static const String keyEqualizerPreset = 'equalizer_preset';
  static const String keySmartShuffleThreshold = 'smart_shuffle_threshold';
  static const String keyLyricsApiKey = 'lyrics_api_key';
  static const String keyCloudSyncEnabled = 'cloud_sync_enabled';

  // Lyrics API
  static const String lyricsApiBaseUrl = 'https://api.lyrics.ovh/v1';
  static const String lyricsOvhBaseUrl = 'https://api.lyrics.ovh/v1';

  // Cache folders
  static const String artworkCacheFolder = 'artwork_cache';
  static const String lyricsCacheFolder = 'lyrics_cache';
}
