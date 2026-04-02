part of 'library_bloc.dart';

abstract class LibraryEvent extends Equatable {
  const LibraryEvent();
  @override
  List<Object?> get props => [];
}

class LoadLibraryEvent extends LibraryEvent {}

class RefreshLibraryEvent extends LibraryEvent {}

class SearchLibraryEvent extends LibraryEvent {
  final String query;
  const SearchLibraryEvent(this.query);
  @override
  List<Object?> get props => [query];
}

class SortLibraryEvent extends LibraryEvent {
  final String sortField;
  final bool ascending;
  const SortLibraryEvent(this.sortField, {this.ascending = true});
  @override
  List<Object?> get props => [sortField, ascending];
}

class ToggleFavoriteEvent extends LibraryEvent {
  final String songId;
  const ToggleFavoriteEvent(this.songId);
  @override
  List<Object?> get props => [songId];
}

class ScanCompletedEvent extends LibraryEvent {
  final int songCount;
  const ScanCompletedEvent(this.songCount);
  @override
  List<Object?> get props => [songCount];
}

class RemoveDuplicatesEvent extends LibraryEvent {}
