import 'package:bloc/bloc.dart';
import 'package:equatable/equatable.dart';
import '../../../core/constants/supported_formats.dart';

part 'equalizer_event.dart';
part 'equalizer_state.dart';

class EqualizerBloc extends Bloc<EqualizerEvent, EqualizerState> {
  EqualizerBloc() : super(EqualizerInitial()) {
    on<LoadEqualizerEvent>(_onLoad);
    on<SetBandEvent>(_onSetBand);
    on<SetPresetEvent>(_onSetPreset);
    on<ToggleEqualizerEnabledEvent>(_onToggle);
    on<ResetEqualizerEvent>(_onReset);
  }

  void _onLoad(LoadEqualizerEvent event, Emitter<EqualizerState> emit) {
    emit(EqualizerLoaded(
      bands: List<double>.from(event.initialBands),
      preset: event.initialPreset,
      isEnabled: event.isEnabled,
    ));
  }

  void _onSetBand(SetBandEvent event, Emitter<EqualizerState> emit) {
    final current = state;
    if (current is! EqualizerLoaded) return;
    final bands = List<double>.from(current.bands);
    bands[event.bandIndex] = event.value;
    emit(current.copyWith(bands: bands, preset: 'custom'));
  }

  void _onSetPreset(SetPresetEvent event, Emitter<EqualizerState> emit) {
    final current = state;
    if (current is! EqualizerLoaded) return;
    final presetBands = SupportedFormats.equalizerPresetValues[event.preset] ??
        List.filled(10, 0.0);
    emit(current.copyWith(
      bands: List<double>.from(presetBands),
      preset: event.preset,
    ));
  }

  void _onToggle(ToggleEqualizerEnabledEvent event, Emitter<EqualizerState> emit) {
    final current = state;
    if (current is! EqualizerLoaded) return;
    emit(current.copyWith(isEnabled: event.enabled));
  }

  void _onReset(ResetEqualizerEvent event, Emitter<EqualizerState> emit) {
    final current = state;
    if (current is! EqualizerLoaded) return;
    emit(current.copyWith(
      bands: List.filled(10, 0.0),
      preset: 'flat',
    ));
  }
}
