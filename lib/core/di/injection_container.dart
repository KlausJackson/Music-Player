import 'package:audio_service/audio_service.dart';
import 'package:dio/dio.dart';
import 'package:get_it/get_it.dart';
import '../../data/datasources/local/audio_handler.dart';
import '../../data/datasources/local/hive_local_datasource.dart';
import '../../data/datasources/remote/lyrics_remote_datasource.dart';
import '../../data/repositories/library_repository_impl.dart';
import '../../data/repositories/lyrics_repository_impl.dart';
import '../../data/repositories/playlist_repository_impl.dart';
import '../../data/repositories/scanner_repository_impl.dart';
import '../../data/repositories/settings_repository_impl.dart';
import '../../domain/repositories/library_repository.dart';
import '../../domain/repositories/lyrics_repository.dart';
import '../../domain/repositories/playlist_repository.dart';
import '../../domain/repositories/scanner_repository.dart';
import '../../domain/repositories/settings_repository.dart';
import '../utils/metadata_extractor.dart';
import '../../presentation/blocs/audio/audio_bloc.dart';
import '../../presentation/blocs/library/library_bloc.dart';
import '../../presentation/blocs/playlist/playlist_bloc.dart';
import '../../presentation/blocs/settings/settings_bloc.dart';
import '../../presentation/blocs/lyrics/lyrics_bloc.dart';
import '../../presentation/blocs/equalizer/equalizer_bloc.dart';

final sl = GetIt.instance;

Future<void> init() async {
  // Hive local datasource (init first)
  final hiveDataSource = HiveLocalDataSource();
  await hiveDataSource.initialize();
  sl.registerSingleton<HiveLocalDataSource>(hiveDataSource);

  // Utilities
  sl.registerSingleton<MetadataExtractor>(MetadataExtractor());

  // Networking
  sl.registerSingleton<Dio>(Dio(BaseOptions(
    connectTimeout: const Duration(seconds: 10),
    receiveTimeout: const Duration(seconds: 15),
  )));

  // Remote datasources
  sl.registerSingleton<LyricsRemoteDataSource>(
    LyricsRemoteDataSource(sl<Dio>()),
  );

  // Repository implementations
  sl.registerSingleton<LibraryRepositoryImpl>(
    LibraryRepositoryImpl(sl<HiveLocalDataSource>()),
  );
  sl.registerSingleton<LibraryRepository>(sl<LibraryRepositoryImpl>());

  sl.registerSingleton<PlaylistRepositoryImpl>(
    PlaylistRepositoryImpl(
        sl<HiveLocalDataSource>(), sl<LibraryRepositoryImpl>()),
  );
  sl.registerSingleton<PlaylistRepository>(sl<PlaylistRepositoryImpl>());

  sl.registerSingleton<SettingsRepository>(
    SettingsRepositoryImpl(sl<HiveLocalDataSource>()),
  );

  sl.registerSingleton<LyricsRepository>(
    LyricsRepositoryImpl(
        sl<HiveLocalDataSource>(), sl<LyricsRemoteDataSource>()),
  );

  sl.registerSingleton<ScannerRepository>(
    ScannerRepositoryImpl(sl<MetadataExtractor>()),
  );

  // Audio handler (via AudioService.init)
  final audioHandler = await AudioService.init(
    builder: () => MusicPlayerHandler(),
    config: const AudioServiceConfig(
      androidNotificationChannelId: 'com.musicplayer.channel.audio',
      androidNotificationChannelName: 'Music Player',
      androidNotificationOngoing: true,
      androidStopForegroundOnPause: true,
    ),
  );
  sl.registerSingleton<MusicPlayerHandler>(audioHandler);

  // BLoCs (registered as factories so each BlocProvider gets a new instance)
  sl.registerFactory<AudioBloc>(
    () => AudioBloc(sl<MusicPlayerHandler>(), sl<LibraryRepository>()),
  );
  sl.registerFactory<LibraryBloc>(
    () => LibraryBloc(
      sl<LibraryRepository>(),
      sl<ScannerRepository>(),
      sl<SettingsRepository>(),
    ),
  );
  sl.registerFactory<PlaylistBloc>(
    () => PlaylistBloc(sl<PlaylistRepository>()),
  );
  sl.registerFactory<SettingsBloc>(
    () => SettingsBloc(sl<SettingsRepository>()),
  );
  sl.registerFactory<LyricsBloc>(
    () => LyricsBloc(sl<LyricsRepository>()),
  );
  sl.registerFactory<EqualizerBloc>(
    () => EqualizerBloc(),
  );
}
