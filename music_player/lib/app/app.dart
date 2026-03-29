import 'package:flutter/material.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import '../core/di/injection_container.dart';
import '../core/theme/app_theme.dart';
import '../presentation/blocs/audio/audio_bloc.dart';
import '../presentation/blocs/library/library_bloc.dart';
import '../presentation/blocs/playlist/playlist_bloc.dart';
import '../presentation/blocs/settings/settings_bloc.dart';
import '../presentation/blocs/lyrics/lyrics_bloc.dart';
import '../presentation/pages/home/home_page.dart';

class MusicPlayerApp extends StatelessWidget {
  const MusicPlayerApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MultiBlocProvider(
      providers: [
        BlocProvider(create: (_) => sl<AudioBloc>()),
        BlocProvider(
            create: (_) => sl<LibraryBloc>()..add(LoadLibraryEvent())),
        BlocProvider(
            create: (_) =>
                sl<PlaylistBloc>()..add(LoadPlaylistsEvent())),
        BlocProvider(
            create: (_) =>
                sl<SettingsBloc>()..add(LoadSettingsEvent())),
        BlocProvider(create: (_) => sl<LyricsBloc>()),
      ],
      child: BlocBuilder<SettingsBloc, SettingsState>(
        builder: (context, state) {
          final isDarkTheme =
              state is SettingsLoaded ? state.settings.darkTheme : true;
          return MaterialApp(
            title: 'Music Player',
            theme: AppTheme.lightTheme,
            darkTheme: AppTheme.darkTheme,
            themeMode: isDarkTheme ? ThemeMode.dark : ThemeMode.light,
            home: const HomePage(),
            debugShowCheckedModeBanner: false,
          );
        },
      ),
    );
  }
}
