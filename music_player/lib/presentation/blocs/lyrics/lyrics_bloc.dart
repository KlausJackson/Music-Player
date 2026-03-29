import 'dart:async';
import 'package:bloc/bloc.dart';
import 'package:equatable/equatable.dart';
import '../../../domain/entities/music_library.dart';
import '../../../domain/repositories/lyrics_repository.dart';

part 'lyrics_event.dart';
part 'lyrics_state.dart';

class LyricsBloc extends Bloc<LyricsEvent, LyricsState> {
  final LyricsRepository _repository;
  Timer? _syncTimer;

  LyricsBloc(this._repository) : super(LyricsInitial()) {
    on<LoadLyricsEvent>(_onLoadLyrics);
    on<FetchLyricsEvent>(_onFetchLyrics);
    on<UpdateLyricsEvent>(_onUpdateLyrics);
    on<UpdateLyricsPositionEvent>(_onUpdatePosition);
    on<ClearLyricsEvent>(_onClearLyrics);
  }

  Future<void> _onLoadLyrics(
      LoadLyricsEvent event, Emitter<LyricsState> emit) async {
    emit(LyricsLoading());
    try {
      final lyrics = await _repository.getLyrics(event.songId);
      if (lyrics == null) {
        emit(LyricsNotFound(event.songId));
      } else {
        emit(LyricsLoaded(lyrics: lyrics, currentLineIndex: 0));
      }
    } catch (e) {
      emit(LyricsError(e.toString()));
    }
  }

  Future<void> _onFetchLyrics(
      FetchLyricsEvent event, Emitter<LyricsState> emit) async {
    emit(LyricsLoading());
    try {
      final lyrics =
          await _repository.fetchLyrics(event.title, event.artist);
      if (lyrics == null) {
        emit(LyricsNotFound(event.songId));
        return;
      }
      final withId = Lyrics(
        songId: event.songId,
        plainText: lyrics.plainText,
        syncedLines: lyrics.syncedLines,
        source: lyrics.source,
        language: lyrics.language,
        fetchedAt: lyrics.fetchedAt,
      );
      await _repository.saveLyrics(withId);
      emit(LyricsLoaded(lyrics: withId, currentLineIndex: 0));
    } catch (e) {
      emit(LyricsError(e.toString()));
    }
  }

  Future<void> _onUpdateLyrics(
      UpdateLyricsEvent event, Emitter<LyricsState> emit) async {
    await _repository.updateLyricsText(event.songId, event.text);
    final lyrics = await _repository.getLyrics(event.songId);
    if (lyrics != null) {
      emit(LyricsLoaded(lyrics: lyrics, currentLineIndex: 0));
    }
  }

  void _onUpdatePosition(
      UpdateLyricsPositionEvent event, Emitter<LyricsState> emit) {
    final current = state;
    if (current is! LyricsLoaded) return;
    if (!current.lyrics.isSynced) return;

    final lines = current.lyrics.syncedLines;
    int currentIndex = 0;
    for (int i = 0; i < lines.length; i++) {
      if (lines[i].timestamp <= event.position) {
        currentIndex = i;
      } else {
        break;
      }
    }
    if (currentIndex != current.currentLineIndex) {
      emit(current.copyWith(currentLineIndex: currentIndex));
    }
  }

  void _onClearLyrics(ClearLyricsEvent event, Emitter<LyricsState> emit) {
    _syncTimer?.cancel();
    emit(LyricsInitial());
  }

  @override
  Future<void> close() {
    _syncTimer?.cancel();
    return super.close();
  }
}
