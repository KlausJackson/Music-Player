import 'package:flutter/material.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import '../../blocs/library/library_bloc.dart';
import '../../blocs/audio/audio_bloc.dart';
import '../../widgets/library/song_list_item.dart';
import '../../widgets/library/album_card.dart';
import '../../widgets/library/artist_card.dart';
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
      length: 7,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Library'),
          bottom: const TabBar(
            isScrollable: true,
            tabs: [
              Tab(text: 'Songs'),
              Tab(text: 'Albums'),
              Tab(text: 'Artists'),
              Tab(text: 'Genres'),
              Tab(text: 'Recently Added'),
              Tab(text: 'Most Played'),
              Tab(text: 'Favorites'),
            ],
          ),
          actions: [
            IconButton(
              icon: const Icon(Icons.sort),
              onPressed: () => _showSortSheet(context),
            ),
          ],
        ),
        body: BlocBuilder<LibraryBloc, LibraryState>(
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
                  _SongsTab(songs: state.songs),
                  _AlbumsTab(albums: state.albums),
                  _ArtistsTab(artists: state.artists),
                  _GenresTab(genres: state.genres),
                  _SongsTab(songs: state.recentlyAdded),
                  _SongsTab(songs: state.mostPlayed),
                  _SongsTab(songs: state.favorites),
                ],
              );
            }
            return const EmptyState(
              icon: Icons.library_music,
              title: 'Library is empty',
              subtitle: 'Add music folders in Settings',
            );
          },
        ),
      ),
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
  const _SongsTab({required this.songs});

  @override
  Widget build(BuildContext context) {
    if (songs.isEmpty) {
      return const EmptyState(
        icon: Icons.music_note,
        title: 'No songs found',
      );
    }
    return ListView.builder(
      itemCount: songs.length,
      itemBuilder: (context, index) {
        final song = songs[index];
        return SongListItem(
          song: song,
          onTap: () {
            context.read<AudioBloc>().add(
                  PlaySongEvent(song, queue: songs),
                );
          },
        );
      },
    );
  }
}

class _AlbumsTab extends StatelessWidget {
  final List<Album> albums;
  const _AlbumsTab({required this.albums});

  @override
  Widget build(BuildContext context) {
    if (albums.isEmpty) {
      return const EmptyState(icon: Icons.album, title: 'No albums found');
    }
    return GridView.builder(
      padding: const EdgeInsets.all(12),
      gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
        crossAxisCount: 2,
        childAspectRatio: 0.75,
        crossAxisSpacing: 12,
        mainAxisSpacing: 12,
      ),
      itemCount: albums.length,
      itemBuilder: (context, index) => AlbumCard(album: albums[index]),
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
    return GridView.builder(
      padding: const EdgeInsets.all(12),
      gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
        crossAxisCount: 3,
        childAspectRatio: 0.8,
        crossAxisSpacing: 8,
        mainAxisSpacing: 8,
      ),
      itemCount: artists.length,
      itemBuilder: (context, index) => ArtistCard(artist: artists[index]),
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
    final fields = ['title', 'artist', 'album', 'dateAdded', 'playCount'];
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Padding(
          padding: const EdgeInsets.all(16),
          child: Text('Sort by',
              style: Theme.of(context).textTheme.titleLarge),
        ),
        ...fields.map((f) => ListTile(
              title: Text(f[0].toUpperCase() + f.substring(1)),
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
}
