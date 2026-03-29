import '../entities/app_settings.dart';

abstract class SettingsRepository {
  Future<AppSettings> getSettings();
  Future<void> saveSettings(AppSettings settings);
  Future<void> addMusicFolder(String path);
  Future<void> removeMusicFolder(String path);
  Future<List<String>> getMusicFolders();
  Future<void> updatePlaybackSpeed(double speed);
  Future<void> updateVolume(double volume);
  Future<void> updateCrossfadeDuration(double seconds);
  Future<void> updateEqualizerBands(List<double> bands);
  Future<void> toggleDarkTheme(bool enabled);
  Future<void> toggleDynamicColor(bool enabled);
  Future<void> toggleLyricsAutoFetch(bool enabled);
  Future<void> toggleReplayGain(bool enabled);
  Future<void> toggleEqualizer(bool enabled);
  Future<void> setEqualizerPreset(String preset);
  Future<void> setSmartShuffleThreshold(int threshold);
  Stream<AppSettings> watchSettings();
}
