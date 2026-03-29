import 'package:flutter/material.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import '../../blocs/playlist/playlist_bloc.dart';
import '../../blocs/audio/audio_bloc.dart';
import '../../widgets/common/loading_indicator.dart';
import '../../widgets/common/empty_state.dart';
import '../../widgets/library/song_list_item.dart';
import '../../../domain/entities/song.dart';

class PlaylistDetailPage extends StatefulWidget {
  final String playlistId;
  const PlaylistDetailPage({super.key, required this.playlistId});

  @override
  State<PlaylistDetailPage> createState() => _PlaylistDetailPageState();
}

class _PlaylistDetailPageState extends State<PlaylistDetailPage> {
  @override
  void initState() {
    super.initState();
    context
        .read<PlaylistBloc>()
        .add(LoadPlaylistSongsEvent(widget.playlistId));
  }

  @override
  Widget build(BuildContext context) {
    return BlocBuilder<PlaylistBloc, PlaylistState>(
      builder: (context, state) {
        if (state is! PlaylistLoaded) return const LoadingIndicator();
        final playlist = state.playlists
            .where((p) => p.id == widget.playlistId)
            .firstOrNull;
        if (playlist == null) {
          return Scaffold(
            appBar: AppBar(title: const Text('Playlist')),
            body: const EmptyState(
              icon: Icons.queue_music,
              title: 'Playlist not found',
            ),
          );
        }
        final songs = state.currentPlaylistSongs;

        return Scaffold(
          appBar: AppBar(
            title: Text(playlist.name),
            actions: [
              if (songs.isNotEmpty)
                IconButton(
                  icon: const Icon(Icons.play_arrow),
                  onPressed: () {
                    context.read<AudioBloc>().add(PlayPlaylistEvent(songs));
                    Navigator.of(context).pop();
                  },
                ),
              IconButton(
                icon: const Icon(Icons.shuffle),
                onPressed: songs.isNotEmpty
                    ? () {
                        final shuffled = List.of(songs)..shuffle();
                        context
                            .read<AudioBloc>()
                            .add(PlayPlaylistEvent(shuffled));
                        Navigator.of(context).pop();
                      }
                    : null,
              ),
            ],
          ),
          body: songs.isEmpty
              ? const EmptyState(
                  icon: Icons.music_note,
                  title: 'No songs in playlist',
                  subtitle: 'Add songs from the library',
                )
              : ReorderableListView.builder(
                  itemCount: songs.length,
                  onReorder: (oldIndex, newIndex) {
                    if (newIndex > oldIndex) newIndex--;
                    context.read<PlaylistBloc>().add(
                          ReorderSongsEvent(
                              widget.playlistId, oldIndex, newIndex),
                        );
                  },
                  itemBuilder: (context, index) {
                    final song = songs[index];
                    return Dismissible(
                      key: Key(song.id),
                      direction: DismissDirection.endToStart,
                      background: Container(
                        alignment: Alignment.centerRight,
                        padding: const EdgeInsets.only(right: 16),
                        color: Colors.red,
                        child: const Icon(Icons.delete, color: Colors.white),
                      ),
                      onDismissed: (_) {
                        context.read<PlaylistBloc>().add(
                              RemoveSongFromPlaylistEvent(
                                  widget.playlistId, song.id),
                            );
                      },
                      child: SongListItem(
                        key: Key(song.id),
                        song: song,
                        onTap: () {
                          context.read<AudioBloc>().add(
                                PlaySongEvent(song, queue: songs),
                              );
                        },
                      ),
                    );
                  },
                ),
        );
      },
    );
  }
}
