import 'package:bloc/bloc.dart';
import 'package:equatable/equatable.dart';
import '../../../domain/entities/song.dart';
import '../../../domain/entities/music_library.dart';
import '../../../domain/repositories/library_repository.dart';
import '../../../domain/repositories/scanner_repository.dart';
import '../../../domain/repositories/settings_repository.dart';

part 'library_event.dart';
part 'library_state.dart';

class LibraryBloc extends Bloc<LibraryEvent, LibraryState> {
  final LibraryRepository _repository;
  final ScannerRepository _scannerRepository;
  final SettingsRepository _settingsRepository;

  LibraryBloc(
    this._repository,
    this._scannerRepository,
    this._settingsRepository,
  ) : super(LibraryInitial()) {
    on<LoadLibraryEvent>(_onLoadLibrary);
    on<RefreshLibraryEvent>(_onRefreshLibrary);
    on<SearchLibraryEvent>(_onSearchLibrary);
    on<SortLibraryEvent>(_onSortLibrary);
    on<ToggleFavoriteEvent>(_onToggleFavorite);
    on<ScanCompletedEvent>(_onScanCompleted);
    on<RemoveDuplicatesEvent>(_onRemoveDuplicates);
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
    } else {
      emit(LibraryLoading());
    }
    
    // Get music folders from settings
    final folders = await _settingsRepository.getMusicFolders();
    
    if (folders.isEmpty) {
      // No folders configured, just load existing library
      await _loadAll(emit);
      return;
    }
    
    // Scan all configured folders
    try {
      final scannedSongs = await _scannerRepository.scanAllFolders(folders);
      
      // Save all scanned songs to library
      if (scannedSongs.isNotEmpty) {
        await _repository.saveAllSongs(scannedSongs);
      }
      
      // Load the updated library
      await _loadAll(emit);
      
      // Emit scan complete event (will be handled by UI via state or events)
      add(ScanCompletedEvent(scannedSongs.length));
    } catch (e) {
      emit(LibraryError('Scan failed: ${e.toString()}'));
    }
  }

  Future<void> _onScanCompleted(
      ScanCompletedEvent event, Emitter<LibraryState> emit) async {
    // This event is just for tracking - the actual state is already loaded
    // UI can listen to this event to show a snackbar
  }

  Future<void> _onSearchLibrary(
      SearchLibraryEvent event, Emitter<LibraryState> emit) async {
    final current = state;
    if (current is! LibraryLoaded) return;
    emit(current.copyWith(isSearching: true, searchQuery: event.query));
    try {
      final songs = await _repository.searchSongs(event.query);
      final artists = await _repository.searchArtists(event.query);
      emit(current.copyWith(
        searchResults: songs,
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

  Future<void> _onRemoveDuplicates(
      RemoveDuplicatesEvent event, Emitter<LibraryState> emit) async {
    try {
      await _repository.removeDuplicateSongs();
      await _loadAll(emit);
    } catch (e) {
      emit(LibraryError('Failed to remove duplicates: $e'));
    }
  }

  Future<void> _loadAll(Emitter<LibraryState> emit) async {
    try {
      final songs = await _repository.getAllSongs();
      final artists = await _repository.getAllArtists();
      final genres = await _repository.getAllGenres();
      final recentlyAdded = await _repository.getRecentlyAdded();
      final mostPlayed = await _repository.getMostPlayed();
      final favorites = await _repository.getFavoriteSongs();
      emit(LibraryLoaded(
        songs: songs,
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
        case 'dateAdded':
          cmp = a.dateAdded.compareTo(b.dateAdded);
          break;
        case 'playCount':
          cmp = a.playCount.compareTo(b.playCount);
          break;
        case 'duration':
          cmp = a.duration.compareTo(b.duration);
          break;
        default:
          cmp = a.title.compareTo(b.title);
      }
      return ascending ? cmp : -cmp;
    });
  }
}
