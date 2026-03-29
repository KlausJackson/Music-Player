import 'package:audio_service/audio_service.dart';
import 'package:just_audio/just_audio.dart';
import '../../../domain/entities/song.dart';

class MusicPlayerHandler extends BaseAudioHandler
    with QueueHandler, SeekHandler {
  final AudioPlayer _player = AudioPlayer();
  ConcatenatingAudioSource? _playlist;

  MusicPlayerHandler() {
    _player.playbackEventStream.listen(_broadcastState);
    _player.durationStream.listen((duration) {
      final item = mediaItem.value;
      if (item != null && duration != null) {
        mediaItem.add(item.copyWith(duration: duration));
      }
    });
    _player.currentIndexStream.listen((index) {
      if (index != null) {
        final q = queue.value;
        if (index < q.length) {
          mediaItem.add(q[index]);
        }
      }
    });
  }

  AudioPlayer get player => _player;

  Future<void> setAudioSource(List<Song> songs, int initialIndex) async {
    final mediaItems = songs.map((s) => s.toMediaItem()).toList();
    queue.add(mediaItems);

    final sources =
        songs.map((s) => AudioSource.uri(Uri.file(s.filePath))).toList();
    _playlist = ConcatenatingAudioSource(children: sources);
    await _player.setAudioSource(_playlist!, initialIndex: initialIndex);

    if (songs.isNotEmpty && initialIndex < mediaItems.length) {
      mediaItem.add(mediaItems[initialIndex]);
    }
  }

  Future<void> addSongToQueue(Song song) async {
    final item = song.toMediaItem();
    final newQueue = [...queue.value, item];
    queue.add(newQueue);
    await _playlist?.add(AudioSource.uri(Uri.file(song.filePath)));
  }

  Future<void> clearQueue() async {
    await _player.stop();
    queue.add([]);
    await _playlist?.clear();
  }

  @override
  Future<void> play() => _player.play();

  @override
  Future<void> pause() => _player.pause();

  @override
  Future<void> stop() async {
    await _player.stop();
    return super.stop();
  }

  @override
  Future<void> seek(Duration position) => _player.seek(position);

  @override
  Future<void> skipToNext() => _player.seekToNext();

  @override
  Future<void> skipToPrevious() => _player.seekToPrevious();

  @override
  Future<void> skipToQueueItem(int index) async {
    await _player.seek(Duration.zero, index: index);
  }

  @override
  Future<void> setRepeatMode(AudioServiceRepeatMode repeatMode) async {
    switch (repeatMode) {
      case AudioServiceRepeatMode.none:
        await _player.setLoopMode(LoopMode.off);
        break;
      case AudioServiceRepeatMode.one:
        await _player.setLoopMode(LoopMode.one);
        break;
      case AudioServiceRepeatMode.all:
      case AudioServiceRepeatMode.group:
        await _player.setLoopMode(LoopMode.all);
        break;
    }
    playbackState.add(playbackState.value.copyWith(repeatMode: repeatMode));
  }

  @override
  Future<void> setShuffleMode(AudioServiceShuffleMode shuffleMode) async {
    final enabled = shuffleMode != AudioServiceShuffleMode.none;
    await _player.setShuffleModeEnabled(enabled);
    playbackState.add(playbackState.value.copyWith(shuffleMode: shuffleMode));
  }

  Future<void> setVolume(double volume) => _player.setVolume(volume);

  Future<void> setSpeed(double speed) => _player.setSpeed(speed);

  void _broadcastState(PlaybackEvent event) {
    final playing = _player.playing;
    playbackState.add(playbackState.value.copyWith(
      controls: [
        MediaControl.skipToPrevious,
        if (playing) MediaControl.pause else MediaControl.play,
        MediaControl.stop,
        MediaControl.skipToNext,
      ],
      systemActions: const {
        MediaAction.seek,
        MediaAction.seekForward,
        MediaAction.seekBackward,
      },
      androidCompactActionIndices: const [0, 1, 3],
      processingState: const {
        ProcessingState.idle: AudioProcessingState.idle,
        ProcessingState.loading: AudioProcessingState.loading,
        ProcessingState.buffering: AudioProcessingState.buffering,
        ProcessingState.ready: AudioProcessingState.ready,
        ProcessingState.completed: AudioProcessingState.completed,
      }[_player.processingState]!,
      playing: playing,
      updatePosition: _player.position,
      bufferedPosition: _player.bufferedPosition,
      speed: _player.speed,
      queueIndex: event.currentIndex,
    ));
  }

  @override
  Future<void> onTaskRemoved() async {
    await stop();
  }

  void dispose() {
    _player.dispose();
  }
}

extension SongToMediaItem on Song {
  MediaItem toMediaItem() => MediaItem(
        id: filePath,
        title: title,
        artist: artist,
        album: album,
        duration: duration,
        artUri: artworkPath != null ? Uri.file(artworkPath!) : null,
        extras: {'songId': id},
      );
}
