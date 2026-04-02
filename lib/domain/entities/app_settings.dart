import 'package:equatable/equatable.dart';

class AppSettings extends Equatable {
  final List<String> musicFolders;
  final bool lyricsAutoFetch;
  final String audioQuality;
  final int cacheSizeLimitMb;
  final double playbackSpeed;
  final double volume;
  final bool replayGainEnabled;
  final bool equalizerEnabled;
  final List<double> equalizerBands;
  final String equalizerPreset;
  final int smartShufflePlayCountThreshold;
  final String lyricsApiKey;

  const AppSettings({
    this.musicFolders = const [],
    this.lyricsAutoFetch = true,
    this.audioQuality = 'high',
    this.cacheSizeLimitMb = 500,
    this.playbackSpeed = 1.0,
    this.volume = 1.0,
    this.replayGainEnabled = false,
    this.equalizerEnabled = false,
    this.equalizerBands = const [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    this.equalizerPreset = 'flat',
    this.smartShufflePlayCountThreshold = 50,
    this.lyricsApiKey = '',
  });

  AppSettings copyWith({
    List<String>? musicFolders,
    bool? lyricsAutoFetch,
    String? audioQuality,
    int? cacheSizeLimitMb,
    double? playbackSpeed,
    double? volume,
    bool? replayGainEnabled,
    bool? equalizerEnabled,
    List<double>? equalizerBands,
    String? equalizerPreset,
    int? smartShufflePlayCountThreshold,
    String? lyricsApiKey,
  }) {
    return AppSettings(
      musicFolders: musicFolders ?? this.musicFolders,
      lyricsAutoFetch: lyricsAutoFetch ?? this.lyricsAutoFetch,
      audioQuality: audioQuality ?? this.audioQuality,
      cacheSizeLimitMb: cacheSizeLimitMb ?? this.cacheSizeLimitMb,
      playbackSpeed: playbackSpeed ?? this.playbackSpeed,
      volume: volume ?? this.volume,
      replayGainEnabled: replayGainEnabled ?? this.replayGainEnabled,
      equalizerEnabled: equalizerEnabled ?? this.equalizerEnabled,
      equalizerBands: equalizerBands ?? this.equalizerBands,
      equalizerPreset: equalizerPreset ?? this.equalizerPreset,
      smartShufflePlayCountThreshold:
          smartShufflePlayCountThreshold ?? this.smartShufflePlayCountThreshold,
      lyricsApiKey: lyricsApiKey ?? this.lyricsApiKey,
    );
  }

  @override
  List<Object?> get props => [
        musicFolders,
        lyricsAutoFetch,
        audioQuality,
        cacheSizeLimitMb,
        playbackSpeed,
        volume,
        replayGainEnabled,
        equalizerEnabled,
        equalizerBands,
        equalizerPreset,
        smartShufflePlayCountThreshold,
        lyricsApiKey,
      ];
}
