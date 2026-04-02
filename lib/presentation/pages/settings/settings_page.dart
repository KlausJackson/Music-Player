import 'package:flutter/material.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:file_picker/file_picker.dart';
import '../../blocs/settings/settings_bloc.dart';
import '../../blocs/library/library_bloc.dart';
import '../equalizer/equalizer_page.dart';

class SettingsPage extends StatelessWidget {
  const SettingsPage({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Settings')),
      body: BlocBuilder<SettingsBloc, SettingsState>(
        builder: (context, state) {
          if (state is! SettingsLoaded) {
            return const Center(child: CircularProgressIndicator());
          }
          final settings = state.settings;
          return ListView(
            children: [
              // Music Library
              _SectionHeader('Music Library'),
              ListTile(
                leading: const Icon(Icons.folder),
                title: const Text('Music Folders'),
                subtitle: Text(
                    '${settings.musicFolders.length} folder(s) selected'),
                trailing: const Icon(Icons.chevron_right),
                onTap: () => _showFoldersSheet(context, settings.musicFolders),
              ),
              ListTile(
                leading: const Icon(Icons.sync),
                title: const Text('Scan Now'),
                onTap: () async {
                  final libraryBloc = context.read<LibraryBloc>();
                  final messenger = ScaffoldMessenger.of(context);
                  
                  messenger.showSnackBar(
                    const SnackBar(content: Text('Scanning library...')),
                  );
                  
                  // Track the current song count
                  final currentState = libraryBloc.state;
                  final initialCount = currentState is LibraryLoaded ? currentState.songs.length : 0;
                  
                  libraryBloc.add(RefreshLibraryEvent());
                  
                  // Wait for scan to complete
                  await for (final state in libraryBloc.stream) {
                    if (state is LibraryLoaded && !state.isRefreshing) {
                      final newCount = state.songs.length;
                      final added = newCount - initialCount;
                      if (context.mounted && added >= 0) {
                        messenger.showSnackBar(
                          SnackBar(content: Text('Scan complete! Library has $newCount songs${added > 0 ? " (+$added new)" : ""}')),
                        );
                      }
                      break;
                    }
                  }
                },
              ),
              const Divider(),

              // Playback
              _SectionHeader('Playback'),
              SwitchListTile(
                secondary: const Icon(Icons.graphic_eq),
                title: const Text('Replay Gain'),
                value: settings.replayGainEnabled,
                onChanged: (v) => context.read<SettingsBloc>().add(
                      UpdateSettingsEvent(
                          settings.copyWith(replayGainEnabled: v)),
                    ),
              ),
              ListTile(
                leading: const Icon(Icons.equalizer),
                title: const Text('Equalizer'),
                trailing: const Icon(Icons.chevron_right),
                onTap: () => Navigator.of(context)
                    .push(MaterialPageRoute(builder: (_) => const EqualizerPage())),
              ),
              const Divider(),

              // Lyrics
              _SectionHeader('Lyrics'),
              SwitchListTile(
                secondary: const Icon(Icons.lyrics),
                title: const Text('Auto-fetch Lyrics'),
                value: settings.lyricsAutoFetch,
                onChanged: (v) => context
                    .read<SettingsBloc>()
                    .add(UpdateSettingsEvent(
                        settings.copyWith(lyricsAutoFetch: v))),
              ),
              const Divider(),

              // Storage
              _SectionHeader('Storage'),
              ListTile(
                leading: const Icon(Icons.storage),
                title: const Text('Cache Size Limit'),
                subtitle: Text('${settings.cacheSizeLimitMb} MB'),
                trailing: SizedBox(
                  width: 150,
                  child: Slider(
                    value: settings.cacheSizeLimitMb.toDouble(),
                    min: 100,
                    max: 2000,
                    divisions: 19,
                    label: '${settings.cacheSizeLimitMb}MB',
                    onChanged: (v) => context.read<SettingsBloc>().add(
                          UpdateSettingsEvent(
                              settings.copyWith(cacheSizeLimitMb: v.toInt())),
                        ),
                  ),
                ),
              ),
              
              // Debug/Testing
              _SectionHeader('Debug (Testing Only)'),
              ListTile(
                leading: const Icon(Icons.cleaning_services),
                title: const Text('Remove Duplicate Songs'),
                subtitle: const Text('Remove duplicate entries from library'),
                onTap: () async {
                  final confirmed = await showDialog<bool>(
                    context: context,
                    builder: (ctx) => AlertDialog(
                      title: const Text('Remove Duplicates?'),
                      content: const Text('This will remove duplicate song entries from your library.'),
                      actions: [
                        TextButton(
                          onPressed: () => Navigator.of(ctx).pop(false),
                          child: const Text('Cancel'),
                        ),
                        TextButton(
                          onPressed: () => Navigator.of(ctx).pop(true),
                          child: const Text('Remove'),
                        ),
                      ],
                    ),
                  );
                  
                  if (confirmed == true && context.mounted) {
                    final libraryBloc = context.read<LibraryBloc>();
                    libraryBloc.add(RemoveDuplicatesEvent());
                    ScaffoldMessenger.of(context).showSnackBar(
                      const SnackBar(content: Text('Removing duplicates...')),
                    );
                  }
                },
              ),
              const SizedBox(height: 24),
            ],
          );
        },
      ),
    );
  }

  void _showFoldersSheet(BuildContext context, List<String> folders) {
    showModalBottomSheet(
      context: context,
      isScrollControlled: true,
      builder: (ctx) => DraggableScrollableSheet(
        initialChildSize: 0.5,
        expand: false,
        builder: (_, controller) => Column(
          children: [
            Padding(
              padding: const EdgeInsets.all(16),
              child: Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Music Folders',
                      style: Theme.of(ctx).textTheme.titleLarge),
                  IconButton(
                    icon: const Icon(Icons.add),
                    onPressed: () async {
                      final result = await FilePicker.platform.getDirectoryPath();
                      if (result != null && ctx.mounted) {
                        ctx
                            .read<SettingsBloc>()
                            .add(AddMusicFolderEvent(result));
                      }
                    },
                  ),
                ],
              ),
            ),
            Expanded(
              child: folders.isEmpty
                  ? const Center(child: Text('No folders added'))
                  : ListView.builder(
                      controller: controller,
                      itemCount: folders.length,
                      itemBuilder: (_, i) => ListTile(
                        leading: const Icon(Icons.folder),
                        title: Text(folders[i], maxLines: 2),
                        trailing: IconButton(
                          icon: const Icon(Icons.delete),
                          onPressed: () => ctx
                              .read<SettingsBloc>()
                              .add(RemoveMusicFolderEvent(folders[i])),
                        ),
                      ),
                    ),
            ),
          ],
        ),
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
      child: Text(
        title,
        style: Theme.of(context).textTheme.titleMedium?.copyWith(
              color: Theme.of(context).colorScheme.primary,
            ),
      ),
    );
  }
}
