import 'package:equatable/equatable.dart';

class AppSettings extends Equatable {
  final List<String> musicFolders;
  final int scanFrequencyMinutes;
  final bool lyricsAutoFetch;
  final String audioQuality;
  final double crossfadeDuration;
  final int cacheSizeLimitMb;
  final bool darkTheme;
  final bool dynamicColor;
  final double playbackSpeed;
  final bool gaplessPlayback;
  final double volume;
  final bool replayGainEnabled;
  final bool equalizerEnabled;
  final List<double> equalizerBands;
  final String equalizerPreset;
  final int smartShufflePlayCountThreshold;
  final String lyricsApiKey;
  final bool cloudSyncEnabled;
  final String? cloudSyncToken;

  const AppSettings({
    this.musicFolders = const [],
    this.scanFrequencyMinutes = 30,
    this.lyricsAutoFetch = true,
    this.audioQuality = 'high',
    this.crossfadeDuration = 3.0,
    this.cacheSizeLimitMb = 500,
    this.darkTheme = true,
    this.dynamicColor = true,
    this.playbackSpeed = 1.0,
    this.gaplessPlayback = true,
    this.volume = 1.0,
    this.replayGainEnabled = false,
    this.equalizerEnabled = false,
    this.equalizerBands = const [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    this.equalizerPreset = 'flat',
    this.smartShufflePlayCountThreshold = 50,
    this.lyricsApiKey = '',
    this.cloudSyncEnabled = false,
    this.cloudSyncToken,
  });

  AppSettings copyWith({
    List<String>? musicFolders,
    int? scanFrequencyMinutes,
    bool? lyricsAutoFetch,
    String? audioQuality,
    double? crossfadeDuration,
    int? cacheSizeLimitMb,
    bool? darkTheme,
    bool? dynamicColor,
    double? playbackSpeed,
    bool? gaplessPlayback,
    double? volume,
    bool? replayGainEnabled,
    bool? equalizerEnabled,
    List<double>? equalizerBands,
    String? equalizerPreset,
    int? smartShufflePlayCountThreshold,
    String? lyricsApiKey,
    bool? cloudSyncEnabled,
    String? cloudSyncToken,
  }) {
    return AppSettings(
      musicFolders: musicFolders ?? this.musicFolders,
      scanFrequencyMinutes: scanFrequencyMinutes ?? this.scanFrequencyMinutes,
      lyricsAutoFetch: lyricsAutoFetch ?? this.lyricsAutoFetch,
      audioQuality: audioQuality ?? this.audioQuality,
      crossfadeDuration: crossfadeDuration ?? this.crossfadeDuration,
      cacheSizeLimitMb: cacheSizeLimitMb ?? this.cacheSizeLimitMb,
      darkTheme: darkTheme ?? this.darkTheme,
      dynamicColor: dynamicColor ?? this.dynamicColor,
      playbackSpeed: playbackSpeed ?? this.playbackSpeed,
      gaplessPlayback: gaplessPlayback ?? this.gaplessPlayback,
      volume: volume ?? this.volume,
      replayGainEnabled: replayGainEnabled ?? this.replayGainEnabled,
      equalizerEnabled: equalizerEnabled ?? this.equalizerEnabled,
      equalizerBands: equalizerBands ?? this.equalizerBands,
      equalizerPreset: equalizerPreset ?? this.equalizerPreset,
      smartShufflePlayCountThreshold:
          smartShufflePlayCountThreshold ?? this.smartShufflePlayCountThreshold,
      lyricsApiKey: lyricsApiKey ?? this.lyricsApiKey,
      cloudSyncEnabled: cloudSyncEnabled ?? this.cloudSyncEnabled,
      cloudSyncToken: cloudSyncToken ?? this.cloudSyncToken,
    );
  }

  @override
  List<Object?> get props => [
        musicFolders,
        scanFrequencyMinutes,
        lyricsAutoFetch,
        audioQuality,
        crossfadeDuration,
        cacheSizeLimitMb,
        darkTheme,
        dynamicColor,
        playbackSpeed,
        gaplessPlayback,
        volume,
        replayGainEnabled,
        equalizerEnabled,
        equalizerBands,
        equalizerPreset,
        smartShufflePlayCountThreshold,
        lyricsApiKey,
        cloudSyncEnabled,
        cloudSyncToken,
      ];
}
