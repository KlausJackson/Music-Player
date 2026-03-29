part of 'lyrics_bloc.dart';

abstract class LyricsState extends Equatable {
  const LyricsState();
  @override
  List<Object?> get props => [];
}

class LyricsInitial extends LyricsState {}

class LyricsLoading extends LyricsState {}

class LyricsNotFound extends LyricsState {
  final String songId;
  const LyricsNotFound(this.songId);
  @override
  List<Object?> get props => [songId];
}

class LyricsError extends LyricsState {
  final String message;
  const LyricsError(this.message);
  @override
  List<Object?> get props => [message];
}

class LyricsLoaded extends LyricsState {
  final Lyrics lyrics;
  final int currentLineIndex;

  const LyricsLoaded({
    required this.lyrics,
    this.currentLineIndex = 0,
  });

  LyricsLoaded copyWith({
    Lyrics? lyrics,
    int? currentLineIndex,
  }) {
    return LyricsLoaded(
      lyrics: lyrics ?? this.lyrics,
      currentLineIndex: currentLineIndex ?? this.currentLineIndex,
    );
  }

  @override
  List<Object?> get props => [lyrics, currentLineIndex];
}
