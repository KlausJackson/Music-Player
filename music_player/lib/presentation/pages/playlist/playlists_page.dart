import 'package:flutter/material.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import '../../blocs/playlist/playlist_bloc.dart';
import '../../widgets/common/loading_indicator.dart';
import '../../widgets/common/empty_state.dart';
import 'playlist_detail_page.dart';

class PlaylistsPage extends StatelessWidget {
  const PlaylistsPage({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Playlists'),
        actions: [
          IconButton(
            icon: const Icon(Icons.add),
            onPressed: () => _showCreateDialog(context),
          ),
        ],
      ),
      body: BlocBuilder<PlaylistBloc, PlaylistState>(
        builder: (context, state) {
          if (state is PlaylistLoading) return const LoadingIndicator();
          if (state is PlaylistLoaded) {
            if (state.playlists.isEmpty) {
              return EmptyState(
                icon: Icons.queue_music,
                title: 'No playlists yet',
                subtitle: 'Create a playlist to organize your music',
                action: ElevatedButton.icon(
                  onPressed: () => _showCreateDialog(context),
                  icon: const Icon(Icons.add),
                  label: const Text('Create Playlist'),
                ),
              );
            }
            return ListView.builder(
              itemCount: state.playlists.length,
              itemBuilder: (context, index) {
                final playlist = state.playlists[index];
                return ListTile(
                  leading: Container(
                    width: 48,
                    height: 48,
                    decoration: BoxDecoration(
                      color: Theme.of(context)
                          .colorScheme
                          .surfaceContainerHighest,
                      borderRadius: BorderRadius.circular(8),
                    ),
                    child: Icon(
                      playlist.isSmartPlaylist
                          ? Icons.auto_awesome
                          : Icons.queue_music,
                      color: Theme.of(context).colorScheme.primary,
                    ),
                  ),
                  title: Row(
                    children: [
                      if (playlist.isPinned)
                        const Icon(Icons.push_pin, size: 14),
                      if (playlist.isPinned) const SizedBox(width: 4),
                      Expanded(
                        child: Text(
                          playlist.name,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                    ],
                  ),
                  subtitle: Text(
                    '${playlist.totalTracks} tracks'
                    '${playlist.isSmartPlaylist ? ' • Smart' : ''}',
                  ),
                  trailing: PopupMenuButton<String>(
                    onSelected: (value) =>
                        _handleMenuAction(context, value, playlist.id),
                    itemBuilder: (_) => [
                      PopupMenuItem(
                        value: playlist.isPinned ? 'unpin' : 'pin',
                        child: Text(playlist.isPinned ? 'Unpin' : 'Pin'),
                      ),
                      const PopupMenuItem(
                          value: 'delete', child: Text('Delete')),
                    ],
                  ),
                  onTap: () => Navigator.of(context).push(
                    MaterialPageRoute(
                      builder: (_) =>
                          PlaylistDetailPage(playlistId: playlist.id),
                    ),
                  ),
                );
              },
            );
          }
          return const SizedBox.shrink();
        },
      ),
    );
  }

  void _showCreateDialog(BuildContext context) {
    final controller = TextEditingController();
    showDialog(
      context: context,
      builder: (_) => AlertDialog(
        title: const Text('Create Playlist'),
        content: TextField(
          controller: controller,
          decoration: const InputDecoration(
            hintText: 'Playlist name',
            border: OutlineInputBorder(),
          ),
          autofocus: true,
        ),
        actions: [
          TextButton(
              onPressed: () => Navigator.of(context).pop(),
              child: const Text('Cancel')),
          ElevatedButton(
            onPressed: () {
              if (controller.text.isNotEmpty) {
                context
                    .read<PlaylistBloc>()
                    .add(CreatePlaylistEvent(controller.text));
                Navigator.of(context).pop();
              }
            },
            child: const Text('Create'),
          ),
        ],
      ),
    );
  }

  void _handleMenuAction(BuildContext context, String action, String id) {
    switch (action) {
      case 'pin':
        context.read<PlaylistBloc>().add(PinPlaylistEvent(id));
        break;
      case 'unpin':
        context.read<PlaylistBloc>().add(UnpinPlaylistEvent(id));
        break;
      case 'delete':
        context.read<PlaylistBloc>().add(DeletePlaylistEvent(id));
        break;
    }
  }
}
