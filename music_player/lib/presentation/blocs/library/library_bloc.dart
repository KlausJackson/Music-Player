import 'package:bloc/bloc.dart';
import 'package:equatable/equatable.dart';
import '../../../domain/entities/song.dart';
import '../../../domain/entities/music_library.dart';
import '../../../domain/repositories/library_repository.dart';

part 'library_event.dart';
part 'library_state.dart';

class LibraryBloc extends Bloc<LibraryEvent, LibraryState> {
  final LibraryRepository _repository;

  LibraryBloc(this._repository) : super(LibraryInitial()) {
    on<LoadLibraryEvent>(_onLoadLibrary);
    on<RefreshLibraryEvent>(_onRefreshLibrary);
    on<SearchLibraryEvent>(_onSearchLibrary);
    on<SortLibraryEvent>(_onSortLibrary);
    on<ToggleFavoriteEvent>(_onToggleFavorite);
    on<UpdateRatingEvent>(_onUpdateRating);
  }

  Future<void> _onLoadLibrary(
      LoadLibraryEvent event, Emitter<LibraryState> emit) async {
    emit(LibraryLoading());
    await _loadAll(emit);
  }

  Future<void> _onRefreshLibrary(
      RefreshLibraryEvent event, Emitter<LibraryState> emit) async {
    final current = state;
    if (current is LibraryLoaded) {
      emit(current.copyWith(isRefreshing: true));
    }
    await _loadAll(emit);
  }

  Future<void> _onSearchLibrary(
      SearchLibraryEvent event, Emitter<LibraryState> emit) async {
    final current = state;
    if (current is! LibraryLoaded) return;
    emit(current.copyWith(isSearching: true, searchQuery: event.query));
    try {
      final songs = await _repository.searchSongs(event.query);
      final albums = await _repository.searchAlbums(event.query);
      final artists = await _repository.searchArtists(event.query);
      emit(current.copyWith(
        searchResults: songs,
        searchAlbums: albums,
        searchArtists: artists,
        isSearching: false,
        searchQuery: event.query,
      ));
    } catch (e) {
      emit(current.copyWith(isSearching: false));
    }
  }

  Future<void> _onSortLibrary(
      SortLibraryEvent event, Emitter<LibraryState> emit) async {
    final current = state;
    if (current is! LibraryLoaded) return;
    final sorted = List<Song>.from(current.songs);
    _sortSongs(sorted, event.sortField, event.ascending);
    emit(current.copyWith(
      songs: sorted,
      sortField: event.sortField,
      sortAscending: event.ascending,
    ));
  }

  Future<void> _onToggleFavorite(
      ToggleFavoriteEvent event, Emitter<LibraryState> emit) async {
    await _repository.toggleFavorite(event.songId);
    await _loadAll(emit);
  }

  Future<void> _onUpdateRating(
      UpdateRatingEvent event, Emitter<LibraryState> emit) async {
    await _repository.updateRating(event.songId, event.rating);
    await _loadAll(emit);
  }

  Future<void> _loadAll(Emitter<LibraryState> emit) async {
    try {
      final songs = await _repository.getAllSongs();
      final albums = await _repository.getAllAlbums();
      final artists = await _repository.getAllArtists();
      final genres = await _repository.getAllGenres();
      final recentlyAdded = await _repository.getRecentlyAdded();
      final mostPlayed = await _repository.getMostPlayed();
      final favorites = await _repository.getFavoriteSongs();
      emit(LibraryLoaded(
        songs: songs,
        albums: albums,
        artists: artists,
        genres: genres,
        recentlyAdded: recentlyAdded,
        mostPlayed: mostPlayed,
        favorites: favorites,
      ));
    } catch (e) {
      emit(LibraryError(e.toString()));
    }
  }

  void _sortSongs(List<Song> songs, String field, bool ascending) {
    songs.sort((a, b) {
      int cmp;
      switch (field) {
        case 'title':
          cmp = a.title.compareTo(b.title);
          break;
        case 'artist':
          cmp = a.artist.compareTo(b.artist);
          break;
        case 'album':
          cmp = a.album.compareTo(b.album);
          break;
        case 'dateAdded':
          cmp = a.dateAdded.compareTo(b.dateAdded);
          break;
        case 'playCount':
          cmp = a.playCount.compareTo(b.playCount);
          break;
        case 'duration':
          cmp = a.duration.compareTo(b.duration);
          break;
        case 'rating':
          cmp = a.rating.compareTo(b.rating);
          break;
        default:
          cmp = a.title.compareTo(b.title);
      }
      return ascending ? cmp : -cmp;
    });
  }
}
