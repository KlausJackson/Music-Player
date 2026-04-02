part of 'audio_bloc.dart';

abstract class AudioState extends Equatable {
  const AudioState();
  @override
  List<Object?> get props => [];
}

class AudioInitial extends AudioState {}

class AudioLoading extends AudioState {}

class AudioError extends AudioState {
  final String message;
  const AudioError(this.message);
  @override
  List<Object?> get props => [message];
}

class AudioPlaying extends AudioState {
  final Song? currentSong;
  final bool isPlaying;
  final Duration position;
  final Duration duration;
  final AudioServiceRepeatMode repeatMode;
  final AudioServiceShuffleMode shuffleMode;
  final double volume;
  final double speed;
  final List<Song> queue;
  final int currentIndex;
  final AudioProcessingState processingState;

  const AudioPlaying({
    this.currentSong,
    required this.isPlaying,
    required this.position,
    required this.duration,
    this.repeatMode = AudioServiceRepeatMode.none,
    this.shuffleMode = AudioServiceShuffleMode.none,
    this.volume = 1.0,
    this.speed = 1.0,
    this.queue = const [],
    this.currentIndex = 0,
    this.processingState = AudioProcessingState.ready,
  });

  AudioPlaying copyWith({
    Song? currentSong,
    bool? isPlaying,
    Duration? position,
    Duration? duration,
    AudioServiceRepeatMode? repeatMode,
    AudioServiceShuffleMode? shuffleMode,
    double? volume,
    double? speed,
    List<Song>? queue,
    int? currentIndex,
    AudioProcessingState? processingState,
  }) {
    return AudioPlaying(
      currentSong: currentSong ?? this.currentSong,
      isPlaying: isPlaying ?? this.isPlaying,
      position: position ?? this.position,
      duration: duration ?? this.duration,
      repeatMode: repeatMode ?? this.repeatMode,
      shuffleMode: shuffleMode ?? this.shuffleMode,
      volume: volume ?? this.volume,
      speed: speed ?? this.speed,
      queue: queue ?? this.queue,
      currentIndex: currentIndex ?? this.currentIndex,
      processingState: processingState ?? this.processingState,
    );
  }

  @override
  List<Object?> get props => [
        currentSong,
        isPlaying,
        position,
        duration,
        repeatMode,
        shuffleMode,
        volume,
        speed,
        queue,
        currentIndex,
        processingState,
      ];
}
