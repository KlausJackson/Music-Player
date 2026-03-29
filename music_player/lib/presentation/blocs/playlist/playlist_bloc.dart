import 'package:bloc/bloc.dart';
import 'package:equatable/equatable.dart';
import 'package:uuid/uuid.dart';
import '../../../domain/entities/playlist.dart';
import '../../../domain/entities/song.dart';
import '../../../domain/repositories/playlist_repository.dart';

part 'playlist_event.dart';
part 'playlist_state.dart';

class PlaylistBloc extends Bloc<PlaylistEvent, PlaylistState> {
  final PlaylistRepository _repository;
  static const _uuid = Uuid();

  PlaylistBloc(this._repository) : super(PlaylistInitial()) {
    on<LoadPlaylistsEvent>(_onLoadPlaylists);
    on<CreatePlaylistEvent>(_onCreatePlaylist);
    on<UpdatePlaylistEvent>(_onUpdatePlaylist);
    on<DeletePlaylistEvent>(_onDeletePlaylist);
    on<AddSongToPlaylistEvent>(_onAddSong);
    on<RemoveSongFromPlaylistEvent>(_onRemoveSong);
    on<ReorderSongsEvent>(_onReorderSongs);
    on<LoadPlaylistSongsEvent>(_onLoadPlaylistSongs);
    on<PinPlaylistEvent>(_onPinPlaylist);
    on<UnpinPlaylistEvent>(_onUnpinPlaylist);
  }

  Future<void> _onLoadPlaylists(
      LoadPlaylistsEvent event, Emitter<PlaylistState> emit) async {
    emit(PlaylistLoading());
    try {
      final playlists = await _repository.getAllPlaylists();
      emit(PlaylistLoaded(playlists: playlists));
    } catch (e) {
      emit(PlaylistError(e.toString()));
    }
  }

  Future<void> _onCreatePlaylist(
      CreatePlaylistEvent event, Emitter<PlaylistState> emit) async {
    final now = DateTime.now();
    final playlist = Playlist(
      id: _uuid.v4(),
      name: event.name,
      description: event.description,
      createdAt: now,
      updatedAt: now,
      createdBy: 'user',
    );
    await _repository.createPlaylist(playlist);
    await _reload(emit);
  }

  Future<void> _onUpdatePlaylist(
      UpdatePlaylistEvent event, Emitter<PlaylistState> emit) async {
    await _repository.updatePlaylist(event.playlist);
    await _reload(emit);
  }

  Future<void> _onDeletePlaylist(
      DeletePlaylistEvent event, Emitter<PlaylistState> emit) async {
    await _repository.deletePlaylist(event.playlistId);
    await _reload(emit);
  }

  Future<void> _onAddSong(
      AddSongToPlaylistEvent event, Emitter<PlaylistState> emit) async {
    await _repository.addSongToPlaylist(event.playlistId, event.songId);
    await _reload(emit);
  }

  Future<void> _onRemoveSong(
      RemoveSongFromPlaylistEvent event, Emitter<PlaylistState> emit) async {
    await _repository.removeSongFromPlaylist(event.playlistId, event.songId);
    await _reload(emit);
  }

  Future<void> _onReorderSongs(
      ReorderSongsEvent event, Emitter<PlaylistState> emit) async {
    await _repository.reorderSongs(
        event.playlistId, event.oldIndex, event.newIndex);
    await _reload(emit);
  }

  Future<void> _onLoadPlaylistSongs(
      LoadPlaylistSongsEvent event, Emitter<PlaylistState> emit) async {
    final current = state;
    if (current is PlaylistLoaded) {
      try {
        final songs = await _repository.getPlaylistSongs(event.playlistId);
        emit(current.copyWith(currentPlaylistSongs: songs));
      } catch (_) {}
    }
  }

  Future<void> _onPinPlaylist(
      PinPlaylistEvent event, Emitter<PlaylistState> emit) async {
    await _repository.pinPlaylist(event.playlistId);
    await _reload(emit);
  }

  Future<void> _onUnpinPlaylist(
      UnpinPlaylistEvent event, Emitter<PlaylistState> emit) async {
    await _repository.unpinPlaylist(event.playlistId);
    await _reload(emit);
  }

  Future<void> _reload(Emitter<PlaylistState> emit) async {
    try {
      final playlists = await _repository.getAllPlaylists();
      final current = state;
      if (current is PlaylistLoaded) {
        emit(current.copyWith(playlists: playlists));
      } else {
        emit(PlaylistLoaded(playlists: playlists));
      }
    } catch (e) {
      emit(PlaylistError(e.toString()));
    }
  }
}
