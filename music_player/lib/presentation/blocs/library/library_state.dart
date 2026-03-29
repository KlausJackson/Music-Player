part of 'library_bloc.dart';

abstract class LibraryState extends Equatable {
  const LibraryState();
  @override
  List<Object?> get props => [];
}

class LibraryInitial extends LibraryState {}

class LibraryLoading extends LibraryState {}

class LibraryError extends LibraryState {
  final String message;
  const LibraryError(this.message);
  @override
  List<Object?> get props => [message];
}

class LibraryLoaded extends LibraryState {
  final List<Song> songs;
  final List<Album> albums;
  final List<Artist> artists;
  final List<Genre> genres;
  final List<Song> recentlyAdded;
  final List<Song> mostPlayed;
  final List<Song> favorites;
  final bool isRefreshing;
  final bool isSearching;
  final String searchQuery;
  final List<Song> searchResults;
  final List<Album> searchAlbums;
  final List<Artist> searchArtists;
  final String sortField;
  final bool sortAscending;

  const LibraryLoaded({
    required this.songs,
    required this.albums,
    required this.artists,
    required this.genres,
    this.recentlyAdded = const [],
    this.mostPlayed = const [],
    this.favorites = const [],
    this.isRefreshing = false,
    this.isSearching = false,
    this.searchQuery = '',
    this.searchResults = const [],
    this.searchAlbums = const [],
    this.searchArtists = const [],
    this.sortField = 'title',
    this.sortAscending = true,
  });

  LibraryLoaded copyWith({
    List<Song>? songs,
    List<Album>? albums,
    List<Artist>? artists,
    List<Genre>? genres,
    List<Song>? recentlyAdded,
    List<Song>? mostPlayed,
    List<Song>? favorites,
    bool? isRefreshing,
    bool? isSearching,
    String? searchQuery,
    List<Song>? searchResults,
    List<Album>? searchAlbums,
    List<Artist>? searchArtists,
    String? sortField,
    bool? sortAscending,
  }) {
    return LibraryLoaded(
      songs: songs ?? this.songs,
      albums: albums ?? this.albums,
      artists: artists ?? this.artists,
      genres: genres ?? this.genres,
      recentlyAdded: recentlyAdded ?? this.recentlyAdded,
      mostPlayed: mostPlayed ?? this.mostPlayed,
      favorites: favorites ?? this.favorites,
      isRefreshing: isRefreshing ?? this.isRefreshing,
      isSearching: isSearching ?? this.isSearching,
      searchQuery: searchQuery ?? this.searchQuery,
      searchResults: searchResults ?? this.searchResults,
      searchAlbums: searchAlbums ?? this.searchAlbums,
      searchArtists: searchArtists ?? this.searchArtists,
      sortField: sortField ?? this.sortField,
      sortAscending: sortAscending ?? this.sortAscending,
    );
  }

  @override
  List<Object?> get props => [
        songs,
        albums,
        artists,
        genres,
        recentlyAdded,
        mostPlayed,
        favorites,
        isRefreshing,
        isSearching,
        searchQuery,
        searchResults,
        searchAlbums,
        searchArtists,
        sortField,
        sortAscending,
      ];
}
