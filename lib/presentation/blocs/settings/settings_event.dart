part of 'settings_bloc.dart';

abstract class SettingsEvent extends Equatable {
  const SettingsEvent();
  @override
  List<Object?> get props => [];
}

class LoadSettingsEvent extends SettingsEvent {}

class UpdateSettingsEvent extends SettingsEvent {
  final AppSettings settings;
  const UpdateSettingsEvent(this.settings);
  @override
  List<Object?> get props => [settings];
}

class AddMusicFolderEvent extends SettingsEvent {
  final String path;
  const AddMusicFolderEvent(this.path);
  @override
  List<Object?> get props => [path];
}

class RemoveMusicFolderEvent extends SettingsEvent {
  final String path;
  const RemoveMusicFolderEvent(this.path);
  @override
  List<Object?> get props => [path];
}

class ToggleDarkThemeEvent extends SettingsEvent {
  final bool enabled;
  const ToggleDarkThemeEvent(this.enabled);
  @override
  List<Object?> get props => [enabled];
}

class ToggleDynamicColorEvent extends SettingsEvent {
  final bool enabled;
  const ToggleDynamicColorEvent(this.enabled);
  @override
  List<Object?> get props => [enabled];
}

class UpdatePlaybackSpeedEvent extends SettingsEvent {
  final double speed;
  const UpdatePlaybackSpeedEvent(this.speed);
  @override
  List<Object?> get props => [speed];
}

class UpdateVolumeEvent extends SettingsEvent {
  final double volume;
  const UpdateVolumeEvent(this.volume);
  @override
  List<Object?> get props => [volume];
}

class ToggleEqualizerEvent extends SettingsEvent {
  final bool enabled;
  const ToggleEqualizerEvent(this.enabled);
  @override
  List<Object?> get props => [enabled];
}

class SetEqualizerPresetEvent extends SettingsEvent {
  final String preset;
  const SetEqualizerPresetEvent(this.preset);
  @override
  List<Object?> get props => [preset];
}

class UpdateEqualizerBandsEvent extends SettingsEvent {
  final List<double> bands;
  const UpdateEqualizerBandsEvent(this.bands);
  @override
  List<Object?> get props => [bands];
}
