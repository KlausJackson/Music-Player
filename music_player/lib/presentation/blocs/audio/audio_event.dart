part of 'audio_bloc.dart';

abstract class AudioEvent extends Equatable {
  const AudioEvent();
  @override
  List<Object?> get props => [];
}

class PlaySongEvent extends AudioEvent {
  final Song song;
  final List<Song>? queue;
  const PlaySongEvent(this.song, {this.queue});
  @override
  List<Object?> get props => [song, queue];
}

class PlayPlaylistEvent extends AudioEvent {
  final List<Song> songs;
  final int startIndex;
  const PlayPlaylistEvent(this.songs, {this.startIndex = 0});
  @override
  List<Object?> get props => [songs, startIndex];
}

class PauseSongEvent extends AudioEvent {
  const PauseSongEvent();
}

class ResumeSongEvent extends AudioEvent {
  const ResumeSongEvent();
}

class StopSongEvent extends AudioEvent {
  const StopSongEvent();
}

class SeekToEvent extends AudioEvent {
  final Duration position;
  const SeekToEvent(this.position);
  @override
  List<Object?> get props => [position];
}

class SkipNextEvent extends AudioEvent {
  const SkipNextEvent();
}

class SkipPreviousEvent extends AudioEvent {
  const SkipPreviousEvent();
}

class SetRepeatModeEvent extends AudioEvent {
  final AudioServiceRepeatMode repeatMode;
  const SetRepeatModeEvent(this.repeatMode);
  @override
  List<Object?> get props => [repeatMode];
}

class SetShuffleModeEvent extends AudioEvent {
  final AudioServiceShuffleMode shuffleMode;
  const SetShuffleModeEvent(this.shuffleMode);
  @override
  List<Object?> get props => [shuffleMode];
}

class SetVolumeEvent extends AudioEvent {
  final double volume;
  const SetVolumeEvent(this.volume);
  @override
  List<Object?> get props => [volume];
}

class SetSpeedEvent extends AudioEvent {
  final double speed;
  const SetSpeedEvent(this.speed);
  @override
  List<Object?> get props => [speed];
}

class AddToQueueEvent extends AudioEvent {
  final Song song;
  const AddToQueueEvent(this.song);
  @override
  List<Object?> get props => [song];
}

class ClearQueueEvent extends AudioEvent {
  const ClearQueueEvent();
}

class PlaybackStateChangedEvent extends AudioEvent {
  final PlaybackState playbackState;
  const PlaybackStateChangedEvent(this.playbackState);
  @override
  List<Object?> get props => [playbackState];
}

class PositionChangedEvent extends AudioEvent {
  final Duration position;
  const PositionChangedEvent(this.position);
  @override
  List<Object?> get props => [position];
}
