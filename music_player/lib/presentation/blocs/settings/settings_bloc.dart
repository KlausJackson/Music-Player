import 'package:bloc/bloc.dart';
import 'package:equatable/equatable.dart';
import '../../../domain/entities/app_settings.dart';
import '../../../domain/repositories/settings_repository.dart';

part 'settings_event.dart';
part 'settings_state.dart';

class SettingsBloc extends Bloc<SettingsEvent, SettingsState> {
  final SettingsRepository _repository;

  SettingsBloc(this._repository) : super(SettingsInitial()) {
    on<LoadSettingsEvent>(_onLoadSettings);
    on<UpdateSettingsEvent>(_onUpdateSettings);
    on<AddMusicFolderEvent>(_onAddFolder);
    on<RemoveMusicFolderEvent>(_onRemoveFolder);
    on<ToggleDarkThemeEvent>(_onToggleDarkTheme);
    on<ToggleDynamicColorEvent>(_onToggleDynamicColor);
    on<UpdatePlaybackSpeedEvent>(_onUpdateSpeed);
    on<UpdateVolumeEvent>(_onUpdateVolume);
    on<ToggleEqualizerEvent>(_onToggleEqualizer);
    on<SetEqualizerPresetEvent>(_onSetPreset);
    on<UpdateEqualizerBandsEvent>(_onUpdateBands);
  }

  Future<void> _onLoadSettings(
      LoadSettingsEvent event, Emitter<SettingsState> emit) async {
    emit(SettingsLoading());
    try {
      final settings = await _repository.getSettings();
      emit(SettingsLoaded(settings));
    } catch (e) {
      emit(SettingsError(e.toString()));
    }
  }

  Future<void> _onUpdateSettings(
      UpdateSettingsEvent event, Emitter<SettingsState> emit) async {
    await _repository.saveSettings(event.settings);
    emit(SettingsLoaded(event.settings));
  }

  Future<void> _onAddFolder(
      AddMusicFolderEvent event, Emitter<SettingsState> emit) async {
    await _repository.addMusicFolder(event.path);
    final settings = await _repository.getSettings();
    emit(SettingsLoaded(settings));
  }

  Future<void> _onRemoveFolder(
      RemoveMusicFolderEvent event, Emitter<SettingsState> emit) async {
    await _repository.removeMusicFolder(event.path);
    final settings = await _repository.getSettings();
    emit(SettingsLoaded(settings));
  }

  Future<void> _onToggleDarkTheme(
      ToggleDarkThemeEvent event, Emitter<SettingsState> emit) async {
    await _repository.toggleDarkTheme(event.enabled);
    final settings = await _repository.getSettings();
    emit(SettingsLoaded(settings));
  }

  Future<void> _onToggleDynamicColor(
      ToggleDynamicColorEvent event, Emitter<SettingsState> emit) async {
    await _repository.toggleDynamicColor(event.enabled);
    final settings = await _repository.getSettings();
    emit(SettingsLoaded(settings));
  }

  Future<void> _onUpdateSpeed(
      UpdatePlaybackSpeedEvent event, Emitter<SettingsState> emit) async {
    await _repository.updatePlaybackSpeed(event.speed);
    final settings = await _repository.getSettings();
    emit(SettingsLoaded(settings));
  }

  Future<void> _onUpdateVolume(
      UpdateVolumeEvent event, Emitter<SettingsState> emit) async {
    await _repository.updateVolume(event.volume);
    final settings = await _repository.getSettings();
    emit(SettingsLoaded(settings));
  }

  Future<void> _onToggleEqualizer(
      ToggleEqualizerEvent event, Emitter<SettingsState> emit) async {
    await _repository.toggleEqualizer(event.enabled);
    final settings = await _repository.getSettings();
    emit(SettingsLoaded(settings));
  }

  Future<void> _onSetPreset(
      SetEqualizerPresetEvent event, Emitter<SettingsState> emit) async {
    await _repository.setEqualizerPreset(event.preset);
    final settings = await _repository.getSettings();
    emit(SettingsLoaded(settings));
  }

  Future<void> _onUpdateBands(
      UpdateEqualizerBandsEvent event, Emitter<SettingsState> emit) async {
    await _repository.updateEqualizerBands(event.bands);
    final settings = await _repository.getSettings();
    emit(SettingsLoaded(settings));
  }
}
