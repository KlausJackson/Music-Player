import 'dart:async';
import 'package:bloc/bloc.dart';
import 'package:equatable/equatable.dart';
import 'package:audio_service/audio_service.dart';
import '../../../domain/entities/song.dart';
import '../../../data/datasources/local/audio_handler.dart';
import '../../../domain/repositories/library_repository.dart';

part 'audio_event.dart';
part 'audio_state.dart';

class AudioBloc extends Bloc<AudioEvent, AudioState> {
  final MusicPlayerHandler _handler;
  final LibraryRepository _libraryRepo;
  StreamSubscription? _playbackSubscription;
  StreamSubscription? _positionSubscription;
  StreamSubscription? _durationSubscription;
  StreamSubscription? _mediaItemSubscription;

  AudioBloc(this._handler, this._libraryRepo) : super(AudioInitial()) {
    on<PlaySongEvent>(_onPlaySong);
    on<PlayPlaylistEvent>(_onPlayPlaylist);
    on<PauseSongEvent>(_onPause);
    on<ResumeSongEvent>(_onResume);
    on<StopSongEvent>(_onStop);
    on<SeekToEvent>(_onSeekTo);
    on<SkipNextEvent>(_onSkipNext);
    on<SkipPreviousEvent>(_onSkipPrevious);
    on<SetRepeatModeEvent>(_onSetRepeatMode);
    on<SetShuffleModeEvent>(_onSetShuffleMode);
    on<SetVolumeEvent>(_onSetVolume);
    on<SetSpeedEvent>(_onSetSpeed);
    on<AddToQueueEvent>(_onAddToQueue);
    on<ClearQueueEvent>(_onClearQueue);
    on<PlaybackStateChangedEvent>(_onPlaybackStateChanged);
    on<PositionChangedEvent>(_onPositionChanged);

    _playbackSubscription = _handler.playbackState.listen((state) {
      add(PlaybackStateChangedEvent(state));
    });
    _positionSubscription = _handler.player.positionStream.listen((pos) {
      add(PositionChangedEvent(pos));
    });
    _durationSubscription = _handler.player.durationStream.listen((duration) {
      if (duration != null) {
        // Force a playback state update when duration changes
        final currentState = _handler.playbackState.value;
        add(PlaybackStateChangedEvent(currentState));
      }
    });
  }

  Future<void> _onPlaySong(
      PlaySongEvent event, Emitter<AudioState> emit) async {
    print('AudioBloc: PlaySongEvent - Song: ${event.song.title}, Queue size: ${event.queue?.length ?? 1}');
    emit(AudioLoading());
    try {
      final queue = event.queue ?? [event.song];
      final index = event.queue?.indexOf(event.song) ?? 0;
      
      print('AudioBloc: Setting audio source with ${queue.length} songs, starting at index $index');
      
      print('AudioBloc: Setting audio source with ${queue.length} songs, starting at index $index');
      await _handler.setAudioSource(queue, index);
      
      print('AudioBloc: Starting playback');
      await _handler.play();
      
      print('AudioBloc: Updating play statistics');
      await _libraryRepo.incrementPlayCount(event.song.id);
      await _libraryRepo.updateLastPlayed(event.song.id, DateTime.now());
      
      print('AudioBloc: Song playback started successfully');
    } catch (e) {
      print('AudioBloc: Error playing song: $e');
      emit(AudioError(e.toString()));
    }
  }

  Future<void> _onPlayPlaylist(
      PlayPlaylistEvent event, Emitter<AudioState> emit) async {
    emit(AudioLoading());
    try {
      await _handler.setAudioSource(event.songs, event.startIndex);
      await _handler.play();
    } catch (e) {
      emit(AudioError(e.toString()));
    }
  }

  Future<void> _onPause(PauseSongEvent event, Emitter<AudioState> emit) async {
    await _handler.pause();
  }

  Future<void> _onResume(
      ResumeSongEvent event, Emitter<AudioState> emit) async {
    await _handler.play();
  }

  Future<void> _onStop(StopSongEvent event, Emitter<AudioState> emit) async {
    await _handler.stop();
    emit(AudioInitial());
  }

  Future<void> _onSeekTo(SeekToEvent event, Emitter<AudioState> emit) async {
    await _handler.seek(event.position);
  }

  Future<void> _onSkipNext(
      SkipNextEvent event, Emitter<AudioState> emit) async {
    await _handler.skipToNext();
  }

  Future<void> _onSkipPrevious(
      SkipPreviousEvent event, Emitter<AudioState> emit) async {
    final pos = _handler.player.position;
    if (pos.inSeconds > 3) {
      await _handler.seek(Duration.zero);
    } else {
      await _handler.skipToPrevious();
    }
  }

  Future<void> _onSetRepeatMode(
      SetRepeatModeEvent event, Emitter<AudioState> emit) async {
    await _handler.setRepeatMode(event.repeatMode);
  }

  Future<void> _onSetShuffleMode(
      SetShuffleModeEvent event, Emitter<AudioState> emit) async {
    await _handler.setShuffleMode(event.shuffleMode);
  }

  Future<void> _onSetVolume(
      SetVolumeEvent event, Emitter<AudioState> emit) async {
    await _handler.setVolume(event.volume);
  }

  Future<void> _onSetSpeed(
      SetSpeedEvent event, Emitter<AudioState> emit) async {
    await _handler.setSpeed(event.speed);
  }

  Future<void> _onAddToQueue(
      AddToQueueEvent event, Emitter<AudioState> emit) async {
    await _handler.addSongToQueue(event.song);
  }

  Future<void> _onClearQueue(
      ClearQueueEvent event, Emitter<AudioState> emit) async {
    await _handler.clearQueue();
    emit(AudioInitial());
  }

  void _onPlaybackStateChanged(
      PlaybackStateChangedEvent event, Emitter<AudioState> emit) {
    final pbState = event.playbackState;
    final mediaItem = _handler.mediaItem.value;
    final current = state;

    final position =
        current is AudioPlaying ? current.position : Duration.zero;

    if (pbState.processingState == AudioProcessingState.error) {
      emit(const AudioError('Playback error'));
      return;
    }

    if (pbState.processingState == AudioProcessingState.idle) return;

    emit(AudioPlaying(
      currentSong: mediaItem != null ? _mediaItemToSong(mediaItem) : null,
      isPlaying: pbState.playing,
      position: pbState.updatePosition,
      duration: mediaItem?.duration ?? Duration.zero,
      repeatMode: pbState.repeatMode,
      shuffleMode: pbState.shuffleMode,
      volume: _handler.player.volume,
      speed: _handler.player.speed,
      queue: _handler.queue.value
          .map((m) => _mediaItemToSong(m))
          .toList(),
      currentIndex: pbState.queueIndex ?? 0,
      processingState: pbState.processingState,
    ));
  }

  void _onPositionChanged(
      PositionChangedEvent event, Emitter<AudioState> emit) {
    final current = state;
    if (current is AudioPlaying) {
      emit(current.copyWith(position: event.position));
    }
  }

  Song _mediaItemToSong(MediaItem item) {
    return Song(
      id: item.extras?['songId'] as String? ?? item.id,
      title: item.title,
      artist: item.artist ?? '',
      genre: [],
      duration: item.duration ?? Duration.zero,
      filePath: item.id,
      fileSize: 0,
      dateAdded: DateTime.now(),
      playCount: 0,
      isFavorite: false,
      tags: [],
    );
  }

  @override
  Future<void> close() {
    _playbackSubscription?.cancel();
    _positionSubscription?.cancel();
    _durationSubscription?.cancel();
    return super.close();
  }
}
