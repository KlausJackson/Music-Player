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
                leading: const Icon(Icons.refresh),
                title: const Text('Scan Frequency'),
                subtitle: Text('Every ${settings.scanFrequencyMinutes} min'),
                trailing: DropdownButton<int>(
                  value: settings.scanFrequencyMinutes,
                  items: [15, 30, 60, 120, 240].map((v) {
                    return DropdownMenuItem(value: v, child: Text('${v}m'));
                  }).toList(),
                  onChanged: (v) {
                    if (v != null) {
                      context.read<SettingsBloc>().add(
                            UpdateSettingsEvent(
                                settings.copyWith(scanFrequencyMinutes: v)),
                          );
                    }
                  },
                ),
              ),
              ListTile(
                leading: const Icon(Icons.sync),
                title: const Text('Scan Now'),
                onTap: () {
                  context
                      .read<LibraryBloc>()
                      .add(RefreshLibraryEvent());
                  ScaffoldMessenger.of(context).showSnackBar(
                    const SnackBar(content: Text('Scanning library...')),
                  );
                },
              ),
              const Divider(),

              // Playback
              _SectionHeader('Playback'),
              ListTile(
                leading: const Icon(Icons.swap_calls),
                title: const Text('Crossfade'),
                subtitle: Text('${settings.crossfadeDuration.toInt()}s'),
                trailing: SizedBox(
                  width: 150,
                  child: Slider(
                    value: settings.crossfadeDuration,
                    min: 0,
                    max: 12,
                    divisions: 12,
                    onChanged: (v) {
                      context.read<SettingsBloc>().add(
                            UpdateSettingsEvent(
                                settings.copyWith(crossfadeDuration: v)),
                          );
                    },
                  ),
                ),
              ),
              SwitchListTile(
                secondary: const Icon(Icons.skip_next),
                title: const Text('Gapless Playback'),
                value: settings.gaplessPlayback,
                onChanged: (v) => context.read<SettingsBloc>().add(
                      UpdateSettingsEvent(
                          settings.copyWith(gaplessPlayback: v)),
                    ),
              ),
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

              // Appearance
              _SectionHeader('Appearance'),
              SwitchListTile(
                secondary: const Icon(Icons.dark_mode),
                title: const Text('Dark Theme'),
                value: settings.darkTheme,
                onChanged: (v) =>
                    context.read<SettingsBloc>().add(ToggleDarkThemeEvent(v)),
              ),
              SwitchListTile(
                secondary: const Icon(Icons.color_lens),
                title: const Text('Dynamic Color'),
                value: settings.dynamicColor,
                onChanged: (v) => context
                    .read<SettingsBloc>()
                    .add(ToggleDynamicColorEvent(v)),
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
