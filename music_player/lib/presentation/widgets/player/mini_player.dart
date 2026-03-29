import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import '../../blocs/audio/audio_bloc.dart';
import '../../pages/player/player_page.dart';
import '../../../core/utils/duration_formatter.dart';

class MiniPlayer extends StatelessWidget {
  const MiniPlayer({super.key});

  @override
  Widget build(BuildContext context) {
    return BlocBuilder<AudioBloc, AudioState>(
      builder: (context, state) {
        if (state is! AudioPlaying || state.currentSong == null) {
          return const SizedBox.shrink();
        }
        final song = state.currentSong!;
        final theme = Theme.of(context);

        return GestureDetector(
          onTap: () => Navigator.of(context).push(
            MaterialPageRoute(builder: (_) => const PlayerPage()),
          ),
          child: Container(
            height: 72,
            decoration: BoxDecoration(
              color: theme.colorScheme.surface,
              boxShadow: [
                BoxShadow(
                  color: Colors.black.withOpacity(0.2),
                  blurRadius: 8,
                  offset: const Offset(0, -2),
                )
              ],
            ),
            child: Column(
              children: [
                // Progress indicator
                LinearProgressIndicator(
                  value: state.duration.inMilliseconds > 0
                      ? state.position.inMilliseconds /
                          state.duration.inMilliseconds
                      : 0,
                  minHeight: 2,
                  backgroundColor:
                      theme.colorScheme.primary.withOpacity(0.2),
                  valueColor: AlwaysStoppedAnimation<Color>(
                      theme.colorScheme.primary),
                ),
                Expanded(
                  child: Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 12),
                    child: Row(
                      children: [
                        // Artwork
                        ClipRRect(
                          borderRadius: BorderRadius.circular(6),
                          child: SizedBox(
                            width: 44,
                            height: 44,
                            child: song.artworkPath != null
                                ? Image.file(File(song.artworkPath!),
                                    fit: BoxFit.cover)
                                : Container(
                                    color: theme.colorScheme
                                        .surfaceContainerHighest,
                                    child: Icon(Icons.music_note,
                                        color: theme.colorScheme.primary),
                                  ),
                          ),
                        ),
                        const SizedBox(width: 10),
                        // Title & artist
                        Expanded(
                          child: Column(
                            mainAxisAlignment: MainAxisAlignment.center,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                song.title,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: theme.textTheme.titleMedium?.copyWith(
                                  fontSize: 14,
                                ),
                              ),
                              Text(
                                song.artist,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: theme.textTheme.bodyMedium,
                              ),
                            ],
                          ),
                        ),
                        // Controls
                        IconButton(
                          icon: Icon(
                            state.isPlaying
                                ? Icons.pause
                                : Icons.play_arrow,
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
                        IconButton(
                          icon: const Icon(Icons.skip_next),
                          onPressed: () => context
                              .read<AudioBloc>()
                              .add(const SkipNextEvent()),
                        ),
                      ],
                    ),
                  ),
                ),
              ],
            ),
          ),
        );
      },
    );
  }
}
