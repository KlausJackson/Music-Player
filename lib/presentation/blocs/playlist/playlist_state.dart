part of 'playlist_bloc.dart';

abstract class PlaylistState extends Equatable {
  const PlaylistState();
  @override
  List<Object?> get props => [];
}

class PlaylistInitial extends PlaylistState {}

class PlaylistLoading extends PlaylistState {}

class PlaylistError extends PlaylistState {
  final String message;
  const PlaylistError(this.message);
  @override
  List<Object?> get props => [message];
}

class PlaylistLoaded extends PlaylistState {
  final List<Playlist> playlists;
  final List<Song> currentPlaylistSongs;
  final bool isLoading;

  const PlaylistLoaded({
    required this.playlists,
    this.currentPlaylistSongs = const [],
    this.isLoading = false,
  });

  PlaylistLoaded copyWith({
    List<Playlist>? playlists,
    List<Song>? currentPlaylistSongs,
    bool? isLoading,
  }) {
    return PlaylistLoaded(
      playlists: playlists ?? this.playlists,
      currentPlaylistSongs: currentPlaylistSongs ?? this.currentPlaylistSongs,
      isLoading: isLoading ?? this.isLoading,
    );
  }

  @override
  List<Object?> get props => [playlists, currentPlaylistSongs, isLoading];
}
