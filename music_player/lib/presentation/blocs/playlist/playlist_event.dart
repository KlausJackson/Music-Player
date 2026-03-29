part of 'playlist_bloc.dart';

abstract class PlaylistEvent extends Equatable {
  const PlaylistEvent();
  @override
  List<Object?> get props => [];
}

class LoadPlaylistsEvent extends PlaylistEvent {}

class CreatePlaylistEvent extends PlaylistEvent {
  final String name;
  final String? description;
  const CreatePlaylistEvent(this.name, {this.description});
  @override
  List<Object?> get props => [name, description];
}

class UpdatePlaylistEvent extends PlaylistEvent {
  final Playlist playlist;
  const UpdatePlaylistEvent(this.playlist);
  @override
  List<Object?> get props => [playlist];
}

class DeletePlaylistEvent extends PlaylistEvent {
  final String playlistId;
  const DeletePlaylistEvent(this.playlistId);
  @override
  List<Object?> get props => [playlistId];
}

class AddSongToPlaylistEvent extends PlaylistEvent {
  final String playlistId;
  final String songId;
  const AddSongToPlaylistEvent(this.playlistId, this.songId);
  @override
  List<Object?> get props => [playlistId, songId];
}

class RemoveSongFromPlaylistEvent extends PlaylistEvent {
  final String playlistId;
  final String songId;
  const RemoveSongFromPlaylistEvent(this.playlistId, this.songId);
  @override
  List<Object?> get props => [playlistId, songId];
}

class ReorderSongsEvent extends PlaylistEvent {
  final String playlistId;
  final int oldIndex;
  final int newIndex;
  const ReorderSongsEvent(this.playlistId, this.oldIndex, this.newIndex);
  @override
  List<Object?> get props => [playlistId, oldIndex, newIndex];
}

class LoadPlaylistSongsEvent extends PlaylistEvent {
  final String playlistId;
  const LoadPlaylistSongsEvent(this.playlistId);
  @override
  List<Object?> get props => [playlistId];
}

class PinPlaylistEvent extends PlaylistEvent {
  final String playlistId;
  const PinPlaylistEvent(this.playlistId);
  @override
  List<Object?> get props => [playlistId];
}

class UnpinPlaylistEvent extends PlaylistEvent {
  final String playlistId;
  const UnpinPlaylistEvent(this.playlistId);
  @override
  List<Object?> get props => [playlistId];
}
