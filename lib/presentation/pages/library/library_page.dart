import 'package:flutter/material.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import '../../blocs/library/library_bloc.dart';
import '../../blocs/audio/audio_bloc.dart';
import '../../widgets/library/song_list_item.dart';
import '../../widgets/common/loading_indicator.dart';
import '../../widgets/common/error_view.dart';
import '../../widgets/common/empty_state.dart';
import '../../../domain/entities/song.dart';
import '../../../domain/entities/music_library.dart';

class LibraryPage extends StatelessWidget {
  const LibraryPage({super.key});

  @override
  Widget build(BuildContext context) {
    return DefaultTabController(
      length: 6,
      child: BlocBuilder<LibraryBloc, LibraryState>(
        builder: (context, state) {
          final songCount = state is LibraryLoaded ? state.songs.length : 0;
          final artistCount = state is LibraryLoaded ? state.artists.length : 0;
          final genreCount = state is LibraryLoaded ? state.genres.length : 0;
          final recentCount = state is LibraryLoaded ? state.recentlyAdded.length : 0;
          final playedCount = state is LibraryLoaded ? state.mostPlayed.length : 0;
          final favCount = state is LibraryLoaded ? state.favorites.length : 0;
          
          return Scaffold(
            appBar: AppBar(
              title: const Text('Library'),
              bottom: TabBar(
                isScrollable: true,
                tabs: [
                  Tab(text: 'Songs ($songCount)'),
                  Tab(text: 'Artists ($artistCount)'),
                  Tab(text: 'Genres ($genreCount)'),
                  Tab(text: 'Recent ($recentCount)'),
                  Tab(text: 'Top ($playedCount)'),
                  Tab(text: 'Favorites ($favCount)'),
                ],
              ),
              actions: [
                IconButton(
                  icon: const Icon(Icons.sort),
                  onPressed: () => _showSortSheet(context),
                ),
              ],
            ),
            body: _buildBody(state),
          );
        },
      ),
    );
  }

  Widget _buildBody(LibraryState state) {
    return BlocBuilder<LibraryBloc, LibraryState>(
      builder: (context, state) {
        if (state is LibraryLoading) return const LoadingIndicator();
        if (state is LibraryError) {
          return ErrorView(
            message: state.message,
            onRetry: () =>
                context.read<LibraryBloc>().add(LoadLibraryEvent()),
          );
        }
        if (state is LibraryLoaded) {
          return TabBarView(
            children: [
              _SongsTab(songs: state.songs, showPlayCount: false),
              _ArtistsTab(artists: state.artists),
              _GenresTab(genres: state.genres),
              _SongsTab(songs: state.recentlyAdded, showPlayCount: false),
              _SongsTab(songs: state.mostPlayed, showPlayCount: true),
              _SongsTab(songs: state.favorites, showPlayCount: false),
            ],
          );
        }
        return const EmptyState(
          icon: Icons.library_music,
          title: 'Library is empty',
          subtitle: 'Add music folders in Settings',
        );
      },
    );
  }

  void _showSortSheet(BuildContext context) {
    showModalBottomSheet(
      context: context,
      builder: (_) => _SortSheet(),
    );
  }
}

class _SongsTab extends StatelessWidget {
  final List<Song> songs;
  final bool showPlayCount;
  const _SongsTab({required this.songs, this.showPlayCount = false});

  String _getSectionHeader(Song song, String sortField) {
    if (sortField == 'title') {
      final firstChar = song.title.isEmpty ? '#' : song.title[0].toUpperCase();
      return RegExp(r'[A-Z]').hasMatch(firstChar) ? firstChar : '#';
    } else if (sortField == 'dateAdded') {
      final now = DateTime.now();
      final diff = now.difference(song.dateAdded).inDays;
      if (diff == 0) return 'Today';
      if (diff == 1) return 'Yesterday';
      if (diff < 7) return 'This Week';
      if (diff < 30) return 'This Month';
      if (diff < 90) return 'Last 3 Months';
      return 'Older';
    }
    return '';
  }

  @override
  Widget build(BuildContext context) {
    if (songs.isEmpty) {
      return RefreshIndicator(
        onRefresh: () async {
          context.read<LibraryBloc>().add(RefreshLibraryEvent());
          // Wait a bit for the scan to start
          await Future.delayed(const Duration(milliseconds: 500));
        },
        child: SingleChildScrollView(
          physics: const AlwaysScrollableScrollPhysics(),
          child: SizedBox(
            height: MediaQuery.of(context).size.height - 200,
            child: const EmptyState(
              icon: Icons.music_note,
              title: 'No songs found',
            ),
          ),
        ),
      );
    }
    
    return BlocBuilder<LibraryBloc, LibraryState>(
      builder: (context, state) {
        final sortField = state is LibraryLoaded ? state.sortField : 'title';
        final showHeaders = sortField == 'title' || sortField == 'dateAdded';
        
        String? lastHeader;
        final items = <Widget>[];
        
        for (int i = 0; i < songs.length; i++) {
          final song = songs[i];
          
          if (showHeaders) {
            final header = _getSectionHeader(song, sortField);
            if (header != lastHeader) {
              items.add(
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
                  color: Theme.of(context).colorScheme.surfaceContainerHighest,
                  child: Text(
                    header,
                    style: Theme.of(context).textTheme.titleSmall?.copyWith(
                          color: Theme.of(context).colorScheme.primary,
                          fontWeight: FontWeight.bold,
                        ),
                  ),
                ),
              );
              lastHeader = header;
            }
          }
          
          items.add(
            SongListItem(
              song: song,
              showPlayCount: showPlayCount,
              onTap: () {
                context.read<AudioBloc>().add(
                      PlaySongEvent(song, queue: songs),
                    );
              },
            ),
          );
        }
        
        return RefreshIndicator(
          onRefresh: () async {
            context.read<LibraryBloc>().add(RefreshLibraryEvent());
            // Wait a bit for the scan to start
            await Future.delayed(const Duration(milliseconds: 500));
          },
          child: ListView(
            physics: const AlwaysScrollableScrollPhysics(),
            children: items,
          ),
        );
      },
    );
  }
}

class _ArtistsTab extends StatelessWidget {
  final List<Artist> artists;
  const _ArtistsTab({required this.artists});

  @override
  Widget build(BuildContext context) {
    if (artists.isEmpty) {
      return const EmptyState(icon: Icons.person, title: 'No artists found');
    }
    return ListView.builder(
      itemCount: artists.length,
      itemBuilder: (context, index) {
        final artist = artists[index];
        return ListTile(
          leading: const Icon(Icons.person),
          title: Text(artist.name),
          subtitle: Text('${artist.songCount} songs'),
          trailing: const Icon(Icons.chevron_right),
          onTap: () async {
            print('ArtistTile: Tapped on artist: ${artist.name}');
            // Get songs for this artist
            final libraryBloc = context.read<LibraryBloc>();
            final state = libraryBloc.state;
            if (state is LibraryLoaded) {
              final artistSongs = state.songs.where((s) => 
                s.artist.toLowerCase() == artist.name.toLowerCase()
              ).toList();
              
              print('ArtistTile: Found ${artistSongs.length} songs for artist ${artist.name}');
              
              if (artistSongs.isNotEmpty && context.mounted) {
                // Play the first song from the artist
                context.read<AudioBloc>().add(PlaySongEvent(artistSongs.first, queue: artistSongs));
              }
            }
          },
        );
      },
    );
  }
}

class _GenresTab extends StatelessWidget {
  final List<Genre> genres;
  const _GenresTab({required this.genres});

  @override
  Widget build(BuildContext context) {
    if (genres.isEmpty) {
      return const EmptyState(icon: Icons.category, title: 'No genres found');
    }
    return ListView.builder(
      itemCount: genres.length,
      itemBuilder: (context, index) {
        final genre = genres[index];
        return ListTile(
          leading: const Icon(Icons.category),
          title: Text(genre.name),
          subtitle: Text('${genre.songCount} songs'),
        );
      },
    );
  }
}

class _SortSheet extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    final fields = ['title', 'dateAdded', 'playCount', 'duration'];
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Padding(
          padding: const EdgeInsets.all(16),
          child: Text('Sort by',
              style: Theme.of(context).textTheme.titleLarge),
        ),
        ...fields.map((f) => ListTile(
              title: Text(_formatFieldName(f)),
              onTap: () {
                context
                    .read<LibraryBloc>()
                    .add(SortLibraryEvent(f));
                Navigator.of(context).pop();
              },
            )),
        const SizedBox(height: 16),
      ],
    );
  }
  
  String _formatFieldName(String field) {
    switch (field) {
      case 'title':
        return 'Title';
      case 'dateAdded':
        return 'Date Added';
      case 'playCount':
        return 'Play Count';
      case 'duration':
        return 'Duration';
      default:
        return field[0].toUpperCase() + field.substring(1);
    }
  }
}
