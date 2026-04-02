import 'dart:async';
import '../../domain/entities/app_settings.dart';
import '../../domain/repositories/settings_repository.dart';
import '../datasources/local/hive_local_datasource.dart';
import '../../core/constants/app_constants.dart';

class SettingsRepositoryImpl implements SettingsRepository {
  final HiveLocalDataSource _dataSource;
  final _settingsController = StreamController<AppSettings>.broadcast();

  SettingsRepositoryImpl(this._dataSource);

  @override
  Future<AppSettings> getSettings() async {
    final box = _dataSource.settingsBox;
    return AppSettings(
      musicFolders: List<String>.from(
          box.get(AppConstants.keyMusicFolders, defaultValue: <String>[]) ?? []),
      lyricsAutoFetch:
          box.get(AppConstants.keyLyricsAutoFetch, defaultValue: true) as bool,
      audioQuality:
          box.get(AppConstants.keyAudioQuality, defaultValue: 'high') as String,
      cacheSizeLimitMb: box.get(AppConstants.keyCacheSizeLimit,
              defaultValue: AppConstants.defaultCacheSizeMb) as int,
      playbackSpeed: (box.get(AppConstants.keyPlaybackSpeed,
              defaultValue: AppConstants.defaultPlaybackSpeed) as num)
          .toDouble(),
      volume: (box.get(AppConstants.keyVolume, defaultValue: 1.0) as num)
          .toDouble(),
      replayGainEnabled:
          box.get(AppConstants.keyReplayGain, defaultValue: false) as bool,
      equalizerEnabled:
          box.get(AppConstants.keyEqualizerEnabled, defaultValue: false) as bool,
      equalizerBands: List<double>.from(
          (box.get(AppConstants.keyEqualizerBands,
                      defaultValue: <double>[0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
                  as List<dynamic>)
              .map((e) => (e as num).toDouble())),
      equalizerPreset: box.get(AppConstants.keyEqualizerPreset,
              defaultValue: 'flat') as String,
      smartShufflePlayCountThreshold: box.get(
              AppConstants.keySmartShuffleThreshold,
              defaultValue: AppConstants.defaultSmartShuffleThreshold) as int,
      lyricsApiKey:
          box.get(AppConstants.keyLyricsApiKey, defaultValue: '') as String,
    );
  }

  @override
  Future<void> saveSettings(AppSettings settings) async {
    final box = _dataSource.settingsBox;
    await box.put(AppConstants.keyMusicFolders, settings.musicFolders);
    await box.put(AppConstants.keyLyricsAutoFetch, settings.lyricsAutoFetch);
    await box.put(AppConstants.keyAudioQuality, settings.audioQuality);
    await box.put(AppConstants.keyCacheSizeLimit, settings.cacheSizeLimitMb);
    await box.put(AppConstants.keyPlaybackSpeed, settings.playbackSpeed);
    await box.put(AppConstants.keyVolume, settings.volume);
    await box.put(AppConstants.keyReplayGain, settings.replayGainEnabled);
    await box.put(
        AppConstants.keyEqualizerEnabled, settings.equalizerEnabled);
    await box.put(AppConstants.keyEqualizerBands, settings.equalizerBands);
    await box.put(
        AppConstants.keyEqualizerPreset, settings.equalizerPreset);
    await box.put(AppConstants.keySmartShuffleThreshold,
        settings.smartShufflePlayCountThreshold);
    await box.put(AppConstants.keyLyricsApiKey, settings.lyricsApiKey);
    _settingsController.add(settings);
  }

  @override
  Future<void> addMusicFolder(String path) async {
    final settings = await getSettings();
    if (!settings.musicFolders.contains(path)) {
      await saveSettings(settings.copyWith(
          musicFolders: [...settings.musicFolders, path]));
    }
  }

  @override
  Future<void> removeMusicFolder(String path) async {
    final settings = await getSettings();
    await saveSettings(settings.copyWith(
        musicFolders:
            settings.musicFolders.where((f) => f != path).toList()));
  }

  @override
  Future<List<String>> getMusicFolders() async {
    final settings = await getSettings();
    return settings.musicFolders;
  }

  @override
  Future<void> updatePlaybackSpeed(double speed) async {
    final settings = await getSettings();
    await saveSettings(settings.copyWith(playbackSpeed: speed));
  }

  @override
  Future<void> updateVolume(double volume) async {
    final settings = await getSettings();
    await saveSettings(settings.copyWith(volume: volume));
  }

  @override
  Future<void> updateEqualizerBands(List<double> bands) async {
    final settings = await getSettings();
    await saveSettings(settings.copyWith(equalizerBands: bands));
  }

  @override
  Future<void> toggleLyricsAutoFetch(bool enabled) async {
    final settings = await getSettings();
    await saveSettings(settings.copyWith(lyricsAutoFetch: enabled));
  }

  @override
  Future<void> toggleReplayGain(bool enabled) async {
    final settings = await getSettings();
    await saveSettings(settings.copyWith(replayGainEnabled: enabled));
  }

  @override
  Future<void> toggleEqualizer(bool enabled) async {
    final settings = await getSettings();
    await saveSettings(settings.copyWith(equalizerEnabled: enabled));
  }

  @override
  Future<void> setEqualizerPreset(String preset) async {
    final settings = await getSettings();
    await saveSettings(settings.copyWith(equalizerPreset: preset));
  }

  @override
  Future<void> setSmartShuffleThreshold(int threshold) async {
    final settings = await getSettings();
    await saveSettings(
        settings.copyWith(smartShufflePlayCountThreshold: threshold));
  }

  @override
  Stream<AppSettings> watchSettings() => _settingsController.stream;

  void dispose() {
    _settingsController.close();
  }
}
