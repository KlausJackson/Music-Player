import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:audio_service/audio_service.dart';
import '../../blocs/audio/audio_bloc.dart';
import '../../blocs/lyrics/lyrics_bloc.dart';
import '../../blocs/settings/settings_bloc.dart';
import '../../widgets/player/progress_bar.dart';
import '../../widgets/player/speed_control.dart';
import '../lyrics/lyrics_page.dart';
import '../../../domain/entities/song.dart';
import '../../../core/utils/duration_formatter.dart';

class PlayerPage extends StatelessWidget {
  const PlayerPage({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        leading: IconButton(
          icon: const Icon(Icons.keyboard_arrow_down),
          onPressed: () => Navigator.of(context).pop(),
        ),
        title: const Text('Now Playing'),
        actions: [
          IconButton(
            icon: const Icon(Icons.lyrics_outlined),
            onPressed: () => Navigator.of(context).push(
              MaterialPageRoute(builder: (_) => const LyricsPage()),
            ),
          ),
          IconButton(
            icon: const Icon(Icons.queue_music),
            onPressed: () => _showQueue(context),
          ),
        ],
      ),
      body: BlocBuilder<AudioBloc, AudioState>(
        builder: (context, state) {
          if (state is! AudioPlaying) {
            return const Center(child: Text('Nothing playing'));
          }
          return _PlayerContent(state: state);
        },
      ),
    );
  }

  void _showQueue(BuildContext context) {
    final state = context.read<AudioBloc>().state;
    if (state is! AudioPlaying) return;
    showModalBottomSheet(
      context: context,
      builder: (_) => _QueueSheet(queue: state.queue, currentIndex: state.currentIndex),
    );
  }
}

class _PlayerContent extends StatelessWidget {
  final AudioPlaying state;
  const _PlayerContent({required this.state});

  @override
  Widget build(BuildContext context) {
    final song = state.currentSong;
    final theme = Theme.of(context);

    return SingleChildScrollView(
      padding: const EdgeInsets.all(24),
      child: Column(
        children: [
          // Artwork
          Container(
            width: double.infinity,
            height: 280,
            decoration: BoxDecoration(
              borderRadius: BorderRadius.circular(16),
              boxShadow: [
                BoxShadow(
                  color: Colors.black.withOpacity(0.3),
                  blurRadius: 20,
                  offset: const Offset(0, 8),
                ),
              ],
            ),
            child: ClipRRect(
              borderRadius: BorderRadius.circular(16),
              child: song?.artworkPath != null
                  ? Image.file(File(song!.artworkPath!), fit: BoxFit.cover)
                  : Container(
                      color: theme.colorScheme.surfaceContainerHighest,
                      child: Icon(Icons.music_note,
                          size: 80, color: theme.colorScheme.primary),
                    ),
            ),
          ),
          const SizedBox(height: 24),
          // Title & Artist
          Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      song?.title ?? 'Unknown',
                      style: theme.textTheme.titleLarge,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                    const SizedBox(height: 4),
                    Text(
                      song?.artist ?? 'Unknown',
                      style: theme.textTheme.bodyMedium,
                    ),
                    Text(
                      song?.album ?? '',
                      style: theme.textTheme.bodyMedium?.copyWith(
                        fontStyle: FontStyle.italic,
                      ),
                    ),
                  ],
                ),
              ),
              IconButton(
                icon: Icon(
                  (song?.isFavorite ?? false)
                      ? Icons.favorite
                      : Icons.favorite_border,
                  color: (song?.isFavorite ?? false)
                      ? theme.colorScheme.primary
                      : null,
                ),
                onPressed: () {
                  // Toggle favorite via library bloc
                },
              ),
            ],
          ),
          const SizedBox(height: 16),
          // Progress bar
          ProgressBar(
            position: state.position,
            duration: state.duration,
            onSeek: (pos) =>
                context.read<AudioBloc>().add(SeekToEvent(pos)),
          ),
          const SizedBox(height: 16),
          // Main controls
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceEvenly,
            children: [
              // Shuffle
              IconButton(
                icon: Icon(
                  Icons.shuffle,
                  color: state.shuffleMode != AudioServiceShuffleMode.none
                      ? theme.colorScheme.primary
                      : null,
                ),
                onPressed: () => context.read<AudioBloc>().add(
                      SetShuffleModeEvent(
                        state.shuffleMode == AudioServiceShuffleMode.none
                            ? AudioServiceShuffleMode.all
                            : AudioServiceShuffleMode.none,
                      ),
                    ),
              ),
              // Previous
              IconButton(
                iconSize: 36,
                icon: const Icon(Icons.skip_previous),
                onPressed: () =>
                    context.read<AudioBloc>().add(const SkipPreviousEvent()),
              ),
              // Play/Pause
              Container(
                width: 64,
                height: 64,
                decoration: BoxDecoration(
                  color: theme.colorScheme.primary,
                  shape: BoxShape.circle,
                ),
                child: IconButton(
                  iconSize: 36,
                  icon: Icon(
                    state.isPlaying ? Icons.pause : Icons.play_arrow,
                    color: theme.colorScheme.onPrimary,
                  ),
                  onPressed: () {
                    if (state.isPlaying) {
                      context
                          .read<AudioBloc>()
                          .add(const PauseSongEvent());
                    } else {
                      context
                          .read<AudioBloc>()
                          .add(const ResumeSongEvent());
                    }
                  },
                ),
              ),
              // Next
              IconButton(
                iconSize: 36,
                icon: const Icon(Icons.skip_next),
                onPressed: () =>
                    context.read<AudioBloc>().add(const SkipNextEvent()),
              ),
              // Repeat
              IconButton(
                icon: Icon(
                  state.repeatMode == AudioServiceRepeatMode.one
                      ? Icons.repeat_one
                      : Icons.repeat,
                  color: state.repeatMode != AudioServiceRepeatMode.none
                      ? theme.colorScheme.primary
                      : null,
                ),
                onPressed: () {
                  final next = state.repeatMode == AudioServiceRepeatMode.none
                      ? AudioServiceRepeatMode.all
                      : state.repeatMode == AudioServiceRepeatMode.all
                          ? AudioServiceRepeatMode.one
                          : AudioServiceRepeatMode.none;
                  context.read<AudioBloc>().add(SetRepeatModeEvent(next));
                },
              ),
            ],
          ),
          const SizedBox(height: 16),
          // Volume
          Row(
            children: [
              const Icon(Icons.volume_down),
              Expanded(
                child: Slider(
                  value: state.volume,
                  onChanged: (v) =>
                      context.read<AudioBloc>().add(SetVolumeEvent(v)),
                ),
              ),
              const Icon(Icons.volume_up),
            ],
          ),
          const SizedBox(height: 8),
          // Speed
          SpeedControl(
            speed: state.speed,
            onChanged: (s) =>
                context.read<AudioBloc>().add(SetSpeedEvent(s)),
          ),
        ],
      ),
    );
  }
}

class _QueueSheet extends StatelessWidget {
  final List<Song> queue;
  final int currentIndex;
  const _QueueSheet({required this.queue, required this.currentIndex});

  @override
  Widget build(BuildContext context) {
    return DraggableScrollableSheet(
      initialChildSize: 0.6,
      expand: false,
      builder: (_, controller) => Column(
        children: [
          Padding(
            padding: const EdgeInsets.all(16),
            child: Text('Queue',
                style: Theme.of(context).textTheme.titleLarge),
          ),
          Expanded(
            child: ListView.builder(
              controller: controller,
              itemCount: queue.length,
              itemBuilder: (context, index) {
                final song = queue[index];
                return ListTile(
                  leading: Text('${index + 1}',
                      style: Theme.of(context).textTheme.bodyMedium),
                  title: Text(
                    song.title,
                    style: TextStyle(
                      color: index == currentIndex
                          ? Theme.of(context).colorScheme.primary
                          : null,
                    ),
                  ),
                  subtitle: Text(song.artist),
                  onTap: () {
                    context
                        .read<AudioBloc>()
                        .add(PlaySongEvent(song, queue: queue));
                    Navigator.of(context).pop();
                  },
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}
