import 'package:flutter/material.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import '../../blocs/equalizer/equalizer_bloc.dart';
import '../../blocs/settings/settings_bloc.dart';
import '../../../core/constants/supported_formats.dart';

class EqualizerPage extends StatelessWidget {
  const EqualizerPage({super.key});

  static const _bandLabels = [
    '32', '64', '125', '250', '500', '1K', '2K', '4K', '8K', '16K'
  ];

  @override
  Widget build(BuildContext context) {
    return BlocBuilder<SettingsBloc, SettingsState>(
      builder: (context, settingsState) {
        if (settingsState is! SettingsLoaded) {
          return const Scaffold(
            body: Center(child: CircularProgressIndicator()),
          );
        }
        final settings = settingsState.settings;

        return BlocProvider(
          create: (_) => EqualizerBloc()
            ..add(LoadEqualizerEvent(
              initialBands: settings.equalizerBands,
              initialPreset: settings.equalizerPreset,
              isEnabled: settings.equalizerEnabled,
            )),
          child: BlocBuilder<EqualizerBloc, EqualizerState>(
            builder: (context, state) {
              if (state is! EqualizerLoaded) {
                return const Scaffold(
                    body: Center(child: CircularProgressIndicator()));
              }
              return Scaffold(
                appBar: AppBar(
                  title: const Text('Equalizer'),
                  actions: [
                    Switch(
                      value: state.isEnabled,
                      onChanged: (v) {
                        context
                            .read<EqualizerBloc>()
                            .add(ToggleEqualizerEnabledEvent(v));
                        context
                            .read<SettingsBloc>()
                            .add(ToggleEqualizerEvent(v));
                      },
                    ),
                  ],
                ),
                body: Column(
                  children: [
                    // Preset selector
                    Padding(
                      padding: const EdgeInsets.all(16),
                      child: Row(
                        children: [
                          const Text('Preset: '),
                          Expanded(
                            child: DropdownButton<String>(
                              isExpanded: true,
                              value: state.preset,
                              items: [
                                ...SupportedFormats.equalizerPresets,
                                if (state.preset == 'custom') 'custom',
                              ]
                                  .toSet()
                                  .map((p) => DropdownMenuItem(
                                      value: p, child: Text(p)))
                                  .toList(),
                              onChanged: (preset) {
                                if (preset != null) {
                                  context
                                      .read<EqualizerBloc>()
                                      .add(SetPresetEvent(preset));
                                }
                              },
                            ),
                          ),
                          IconButton(
                            icon: const Icon(Icons.refresh),
                            onPressed: () => context
                                .read<EqualizerBloc>()
                                .add(const ResetEqualizerEvent()),
                          ),
                        ],
                      ),
                    ),
                    // Bands
                    Expanded(
                      child: AbsorbPointer(
                        absorbing: !state.isEnabled,
                        child: Opacity(
                          opacity: state.isEnabled ? 1.0 : 0.4,
                          child: Row(
                            children: List.generate(
                              state.bands.length,
                              (index) => Expanded(
                                child: _BandSlider(
                                  label: _bandLabels[index],
                                  value: state.bands[index],
                                  onChanged: (v) => context
                                      .read<EqualizerBloc>()
                                      .add(SetBandEvent(index, v)),
                                ),
                              ),
                            ),
                          ),
                        ),
                      ),
                    ),
                    // Save button
                    Padding(
                      padding: const EdgeInsets.all(16),
                      child: SizedBox(
                        width: double.infinity,
                        child: ElevatedButton(
                          onPressed: () {
                            context.read<SettingsBloc>().add(
                                  UpdateEqualizerBandsEvent(state.bands),
                                );
                            context.read<SettingsBloc>().add(
                                  SetEqualizerPresetEvent(state.preset),
                                );
                            ScaffoldMessenger.of(context).showSnackBar(
                              const SnackBar(
                                  content: Text('Equalizer settings saved')),
                            );
                          },
                          child: const Text('Apply'),
                        ),
                      ),
                    ),
                  ],
                ),
              );
            },
          ),
        );
      },
    );
  }
}

class _BandSlider extends StatelessWidget {
  final String label;
  final double value;
  final ValueChanged<double> onChanged;

  const _BandSlider({
    required this.label,
    required this.value,
    required this.onChanged,
  });

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        Text(
          '${value > 0 ? '+' : ''}${value.toStringAsFixed(0)}',
          style: Theme.of(context).textTheme.bodyMedium,
          textAlign: TextAlign.center,
        ),
        Expanded(
          child: RotatedBox(
            quarterTurns: 3,
            child: Slider(
              value: value,
              min: -12,
              max: 12,
              onChanged: onChanged,
            ),
          ),
        ),
        Text(label,
            style: Theme.of(context).textTheme.bodyMedium,
            textAlign: TextAlign.center),
      ],
    );
  }
}
