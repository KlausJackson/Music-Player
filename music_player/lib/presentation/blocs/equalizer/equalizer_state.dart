part of 'equalizer_bloc.dart';

abstract class EqualizerState extends Equatable {
  const EqualizerState();
  @override
  List<Object?> get props => [];
}

class EqualizerInitial extends EqualizerState {}

class EqualizerLoaded extends EqualizerState {
  final List<double> bands;
  final String preset;
  final bool isEnabled;

  const EqualizerLoaded({
    required this.bands,
    required this.preset,
    required this.isEnabled,
  });

  EqualizerLoaded copyWith({
    List<double>? bands,
    String? preset,
    bool? isEnabled,
  }) {
    return EqualizerLoaded(
      bands: bands ?? this.bands,
      preset: preset ?? this.preset,
      isEnabled: isEnabled ?? this.isEnabled,
    );
  }

  @override
  List<Object?> get props => [bands, preset, isEnabled];
}
