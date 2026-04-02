import 'package:flutter/material.dart';
import '../../../domain/entities/song.dart';
import '../../../core/utils/duration_formatter.dart';

class SongListItem extends StatelessWidget {
  final Song song;
  final VoidCallback? onTap;
  final VoidCallback? onLongPress;
  final bool isPlaying;
  final bool showPlayCount;

  const SongListItem({
    super.key,
    required this.song,
    this.onTap,
    this.onLongPress,
    this.isPlaying = false,
    this.showPlayCount = false,
  });

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return ListTile(
      onTap: onTap,
      onLongPress: onLongPress,
      leading: ClipRRect(
        borderRadius: BorderRadius.circular(6),
        child: SizedBox(
          width: 48,
          height: 48,
          child: Container(
            color: theme.colorScheme.surfaceContainerHighest,
            child: Icon(Icons.music_note,
                color: theme.colorScheme.primary),
          ),
        ),
      ),
      title: Text(
        song.title,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: theme.textTheme.titleMedium?.copyWith(
          color: isPlaying ? theme.colorScheme.primary : null,
          fontWeight: isPlaying ? FontWeight.w600 : FontWeight.w500,
        ),
      ),
      subtitle: Text(
        showPlayCount
            ? '${song.artist} • ${song.duration.toFormattedString()} • ${song.playCount} plays'
            : '${song.artist} • ${song.duration.toFormattedString()}',
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: theme.textTheme.bodyMedium,
      ),
      trailing: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (song.isFavorite)
            Icon(Icons.favorite, size: 16, color: theme.colorScheme.primary),
          PopupMenuButton<String>(
            icon: Icon(Icons.more_vert, color: theme.colorScheme.onSurface),
            onSelected: (value) => _handleMenuAction(context, value),
            itemBuilder: (context) => [
              const PopupMenuItem(
                  value: 'add_to_playlist',
                  child: Text('Add to Playlist')),
              const PopupMenuItem(
                  value: 'add_to_queue',
                  child: Text('Add to Queue')),
              PopupMenuItem(
                value: 'toggle_favorite',
                child: Text(
                    song.isFavorite ? 'Remove Favorite' : 'Add Favorite'),
              ),
              const PopupMenuItem(
                  value: 'details', child: Text('Song Details')),
            ],
          ),
        ],
      ),
    );
  }

  void _handleMenuAction(BuildContext context, String action) {
    // Actions are handled by parent via callbacks in real usage
    switch (action) {
      case 'add_to_playlist':
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Select a playlist')),
        );
        break;
      case 'add_to_queue':
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Added to queue')),
        );
        break;
    }
  }
}
