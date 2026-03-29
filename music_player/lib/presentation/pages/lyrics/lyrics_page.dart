import 'package:flutter/material.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import '../../blocs/lyrics/lyrics_bloc.dart';
import '../../blocs/audio/audio_bloc.dart';

class LyricsPage extends StatelessWidget {
  const LyricsPage({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Lyrics'),
        actions: [
          BlocBuilder<LyricsBloc, LyricsState>(
            builder: (context, state) {
              return IconButton(
                icon: const Icon(Icons.edit),
                onPressed: () => _showEditDialog(context, state),
              );
            },
          ),
        ],
      ),
      body: BlocBuilder<AudioBloc, AudioState>(
        builder: (audioCtx, audioState) {
          if (audioState is! AudioPlaying || audioState.currentSong == null) {
            return const Center(child: Text('Nothing playing'));
          }
          return BlocBuilder<LyricsBloc, LyricsState>(
            builder: (context, lyricsState) {
              if (lyricsState is LyricsLoading) {
                return const Center(child: CircularProgressIndicator());
              }
              if (lyricsState is LyricsError) {
                return _ErrorView(
                  message: lyricsState.message,
                  onRetry: () {
                    final song = audioState.currentSong!;
                    context.read<LyricsBloc>().add(
                          FetchLyricsEvent(song.id, song.title, song.artist),
                        );
                  },
                );
              }
              if (lyricsState is LyricsNotFound) {
                return _NotFoundView(
                  onFetch: () {
                    final song = audioState.currentSong!;
                    context.read<LyricsBloc>().add(
                          FetchLyricsEvent(song.id, song.title, song.artist),
                        );
                  },
                );
              }
              if (lyricsState is LyricsLoaded) {
                return _LyricsView(
                  lyricsState: lyricsState,
                  currentPosition: audioState.position,
                );
              }
              // Initial state - try to load
              final song = audioState.currentSong!;
              context.read<LyricsBloc>().add(LoadLyricsEvent(song.id));
              return const Center(child: CircularProgressIndicator());
            },
          );
        },
      ),
    );
  }

  void _showEditDialog(BuildContext context, LyricsState state) {
    final audioState = context.read<AudioBloc>().state;
    if (audioState is! AudioPlaying || audioState.currentSong == null) return;

    final currentText = state is LyricsLoaded ? state.lyrics.plainText ?? '' : '';
    final controller = TextEditingController(text: currentText);

    showDialog(
      context: context,
      builder: (_) => AlertDialog(
        title: const Text('Edit Lyrics'),
        content: SizedBox(
          width: double.maxFinite,
          child: TextField(
            controller: controller,
            maxLines: 15,
            decoration: const InputDecoration(
              border: OutlineInputBorder(),
            ),
          ),
        ),
        actions: [
          TextButton(
              onPressed: () => Navigator.of(context).pop(),
              child: const Text('Cancel')),
          ElevatedButton(
            onPressed: () {
              context.read<LyricsBloc>().add(
                    UpdateLyricsEvent(
                        audioState.currentSong!.id, controller.text),
                  );
              Navigator.of(context).pop();
            },
            child: const Text('Save'),
          ),
        ],
      ),
    );
  }
}

class _LyricsView extends StatelessWidget {
  final LyricsLoaded lyricsState;
  final Duration currentPosition;

  const _LyricsView({
    required this.lyricsState,
    required this.currentPosition,
  });

  @override
  Widget build(BuildContext context) {
    final lyrics = lyricsState.lyrics;
    final theme = Theme.of(context);

    if (lyrics.isSynced) {
      return ListView.builder(
        padding: const EdgeInsets.all(16),
        itemCount: lyrics.syncedLines.length,
        itemBuilder: (context, index) {
          final line = lyrics.syncedLines[index];
          final isCurrent = index == lyricsState.currentLineIndex;
          return AnimatedDefaultTextStyle(
            duration: const Duration(milliseconds: 200),
            style: TextStyle(
              fontFamily: 'Poppins',
              fontSize: isCurrent ? 18 : 14,
              fontWeight:
                  isCurrent ? FontWeight.w600 : FontWeight.normal,
              color: isCurrent
                  ? theme.colorScheme.primary
                  : theme.colorScheme.onSurface.withOpacity(0.6),
            ),
            child: Padding(
              padding: const EdgeInsets.symmetric(vertical: 8),
              child: Text(line.text, textAlign: TextAlign.center),
            ),
          );
        },
      );
    }

    return SingleChildScrollView(
      padding: const EdgeInsets.all(24),
      child: Text(
        lyrics.plainText ?? '',
        style: theme.textTheme.bodyLarge?.copyWith(height: 1.8),
        textAlign: TextAlign.center,
      ),
    );
  }
}

class _ErrorView extends StatelessWidget {
  final String message;
  final VoidCallback? onRetry;

  const _ErrorView({required this.message, this.onRetry});

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Icon(Icons.error_outline,
              size: 64,
              color: Theme.of(context).colorScheme.error),
          const SizedBox(height: 16),
          Text(message,
              textAlign: TextAlign.center,
              style: Theme.of(context).textTheme.bodyLarge),
          if (onRetry != null) ...[
            const SizedBox(height: 16),
            ElevatedButton.icon(
              onPressed: onRetry,
              icon: const Icon(Icons.refresh),
              label: const Text('Retry'),
            ),
          ],
        ],
      ),
    );
  }
}

class _NotFoundView extends StatelessWidget {
  final VoidCallback onFetch;

  const _NotFoundView({required this.onFetch});

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Icon(Icons.lyrics_outlined,
              size: 64,
              color: Theme.of(context)
                  .colorScheme
                  .onSurface
                  .withOpacity(0.3)),
          const SizedBox(height: 16),
          Text('No lyrics found',
              style: Theme.of(context).textTheme.titleLarge),
          const SizedBox(height: 8),
          ElevatedButton.icon(
            onPressed: onFetch,
            icon: const Icon(Icons.search),
            label: const Text('Fetch Lyrics'),
          ),
        ],
      ),
    );
  }
}
