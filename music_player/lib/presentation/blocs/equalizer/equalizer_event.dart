part of 'equalizer_bloc.dart';

abstract class EqualizerEvent extends Equatable {
  const EqualizerEvent();
  @override
  List<Object?> get props => [];
}

class LoadEqualizerEvent extends EqualizerEvent {
  final List<double> initialBands;
  final String initialPreset;
  final bool isEnabled;
  const LoadEqualizerEvent({
    required this.initialBands,
    required this.initialPreset,
    required this.isEnabled,
  });
  @override
  List<Object?> get props => [initialBands, initialPreset, isEnabled];
}

class SetBandEvent extends EqualizerEvent {
  final int bandIndex;
  final double value;
  const SetBandEvent(this.bandIndex, this.value);
  @override
  List<Object?> get props => [bandIndex, value];
}

class SetPresetEvent extends EqualizerEvent {
  final String preset;
  const SetPresetEvent(this.preset);
  @override
  List<Object?> get props => [preset];
}

class ToggleEqualizerEnabledEvent extends EqualizerEvent {
  final bool enabled;
  const ToggleEqualizerEnabledEvent(this.enabled);
  @override
  List<Object?> get props => [enabled];
}

class ResetEqualizerEvent extends EqualizerEvent {
  const ResetEqualizerEvent();
}
