part of 'lyrics_bloc.dart';

abstract class LyricsEvent extends Equatable {
  const LyricsEvent();
  @override
  List<Object?> get props => [];
}

class LoadLyricsEvent extends LyricsEvent {
  final String songId;
  const LoadLyricsEvent(this.songId);
  @override
  List<Object?> get props => [songId];
}

class FetchLyricsEvent extends LyricsEvent {
  final String songId;
  final String title;
  final String artist;
  const FetchLyricsEvent(this.songId, this.title, this.artist);
  @override
  List<Object?> get props => [songId, title, artist];
}

class UpdateLyricsEvent extends LyricsEvent {
  final String songId;
  final String text;
  const UpdateLyricsEvent(this.songId, this.text);
  @override
  List<Object?> get props => [songId, text];
}

class UpdateLyricsPositionEvent extends LyricsEvent {
  final Duration position;
  const UpdateLyricsPositionEvent(this.position);
  @override
  List<Object?> get props => [position];
}

class ClearLyricsEvent extends LyricsEvent {
  const ClearLyricsEvent();
}
