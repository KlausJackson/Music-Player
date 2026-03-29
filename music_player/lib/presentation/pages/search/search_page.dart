import 'package:flutter/material.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import '../../blocs/library/library_bloc.dart';
import '../../blocs/audio/audio_bloc.dart';
import '../../widgets/library/song_list_item.dart';
import '../../widgets/library/album_card.dart';
import '../../widgets/library/artist_card.dart';
import '../../widgets/common/empty_state.dart';

class SearchPage extends StatefulWidget {
  const SearchPage({super.key});

  @override
  State<SearchPage> createState() => _SearchPageState();
}

class _SearchPageState extends State<SearchPage> {
  final _controller = TextEditingController();

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: TextField(
          controller: _controller,
          autofocus: true,
          decoration: InputDecoration(
            hintText: 'Search songs, artists, albums...',
            border: InputBorder.none,
            suffixIcon: _controller.text.isNotEmpty
                ? IconButton(
                    icon: const Icon(Icons.clear),
                    onPressed: () {
                      _controller.clear();
                      context
                          .read<LibraryBloc>()
                          .add(const SearchLibraryEvent(''));
                    },
                  )
                : null,
          ),
          onChanged: (query) {
            if (query.length >= 2) {
              context
                  .read<LibraryBloc>()
                  .add(SearchLibraryEvent(query));
            }
          },
        ),
      ),
      body: BlocBuilder<LibraryBloc, LibraryState>(
        builder: (context, state) {
          if (state is! LibraryLoaded) {
            return const EmptyState(
              icon: Icons.search,
              title: 'Search your library',
            );
          }
          if (state.searchQuery.isEmpty) {
            return const EmptyState(
              icon: Icons.search,
              title: 'Search your library',
              subtitle: 'Type at least 2 characters to search',
            );
          }
          if (state.isSearching) {
            return const Center(child: CircularProgressIndicator());
          }

          final hasResults = state.searchResults.isNotEmpty ||
              state.searchAlbums.isNotEmpty ||
              state.searchArtists.isNotEmpty;

          if (!hasResults) {
            return EmptyState(
              icon: Icons.search_off,
              title: 'No results for "${state.searchQuery}"',
            );
          }

          return SingleChildScrollView(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                if (state.searchResults.isNotEmpty) ...[
                  _SectionHeader('Songs (${state.searchResults.length})'),
                  ...state.searchResults.take(5).map((s) => SongListItem(
                        song: s,
                        onTap: () => context
                            .read<AudioBloc>()
                            .add(PlaySongEvent(s,
                                queue: state.searchResults)),
                      )),
                ],
                if (state.searchAlbums.isNotEmpty) ...[
                  _SectionHeader('Albums (${state.searchAlbums.length})'),
                  SizedBox(
                    height: 160,
                    child: ListView.builder(
                      scrollDirection: Axis.horizontal,
                      padding: const EdgeInsets.symmetric(horizontal: 12),
                      itemCount: state.searchAlbums.length,
                      itemBuilder: (_, i) => SizedBox(
                        width: 120,
                        child: Padding(
                          padding: const EdgeInsets.only(right: 8),
                          child:
                              AlbumCard(album: state.searchAlbums[i]),
                        ),
                      ),
                    ),
                  ),
                ],
                if (state.searchArtists.isNotEmpty) ...[
                  _SectionHeader(
                      'Artists (${state.searchArtists.length})'),
                  SizedBox(
                    height: 120,
                    child: ListView.builder(
                      scrollDirection: Axis.horizontal,
                      padding: const EdgeInsets.symmetric(horizontal: 12),
                      itemCount: state.searchArtists.length,
                      itemBuilder: (_, i) => SizedBox(
                        width: 90,
                        child: Padding(
                          padding: const EdgeInsets.only(right: 8),
                          child: ArtistCard(
                              artist: state.searchArtists[i]),
                        ),
                      ),
                    ),
                  ),
                ],
              ],
            ),
          );
        },
      ),
    );
  }
}

class _SectionHeader extends StatelessWidget {
  final String title;
  const _SectionHeader(this.title);

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 16, 16, 8),
      child: Text(title,
          style: Theme.of(context).textTheme.titleMedium),
    );
  }
}
