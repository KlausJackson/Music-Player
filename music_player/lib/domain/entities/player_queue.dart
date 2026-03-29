import 'package:equatable/equatable.dart';
import 'song.dart';

enum RepeatMode { none, one, all }

enum ShuffleMode { none, random, smart }

class PlayerQueue extends Equatable {
  final List<Song> songs;
  final int currentIndex;
  final RepeatMode repeatMode;
  final ShuffleMode shuffleMode;
  final List<int> shuffleOrder;

  const PlayerQueue({
    this.songs = const [],
    this.currentIndex = 0,
    this.repeatMode = RepeatMode.none,
    this.shuffleMode = ShuffleMode.none,
    this.shuffleOrder = const [],
  });

  Song? get currentSong =>
      songs.isNotEmpty && currentIndex >= 0 && currentIndex < songs.length
          ? songs[currentIndex]
          : null;

  bool get hasPrevious => currentIndex > 0;

  bool get hasNext {
    if (repeatMode == RepeatMode.all) return songs.isNotEmpty;
    if (repeatMode == RepeatMode.one) return true;
    return currentIndex < songs.length - 1;
  }

  PlayerQueue copyWith({
    List<Song>? songs,
    int? currentIndex,
    RepeatMode? repeatMode,
    ShuffleMode? shuffleMode,
    List<int>? shuffleOrder,
  }) {
    return PlayerQueue(
      songs: songs ?? this.songs,
      currentIndex: currentIndex ?? this.currentIndex,
      repeatMode: repeatMode ?? this.repeatMode,
      shuffleMode: shuffleMode ?? this.shuffleMode,
      shuffleOrder: shuffleOrder ?? this.shuffleOrder,
    );
  }

  @override
  List<Object?> get props => [
        songs,
        currentIndex,
        repeatMode,
        shuffleMode,
        shuffleOrder,
      ];
}
