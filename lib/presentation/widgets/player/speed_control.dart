import 'package:flutter/material.dart';
import '../../../core/constants/app_constants.dart';

class SpeedControl extends StatelessWidget {
  final double speed;
  final ValueChanged<double> onChanged;

  const SpeedControl({
    super.key,
    required this.speed,
    required this.onChanged,
  });

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Column(
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            IconButton(
              icon: const Icon(Icons.remove),
              onPressed: speed > AppConstants.minPlaybackSpeed
                  ? () => onChanged(
                      (speed - AppConstants.playbackSpeedStep)
                          .clamp(AppConstants.minPlaybackSpeed,
                              AppConstants.maxPlaybackSpeed))
                  : null,
            ),
            Text(
              '${speed.toStringAsFixed(2)}x',
              style: theme.textTheme.titleMedium,
            ),
            IconButton(
              icon: const Icon(Icons.add),
              onPressed: speed < AppConstants.maxPlaybackSpeed
                  ? () => onChanged(
                      (speed + AppConstants.playbackSpeedStep)
                          .clamp(AppConstants.minPlaybackSpeed,
                              AppConstants.maxPlaybackSpeed))
                  : null,
            ),
          ],
        ),
        Slider(
          value: speed,
          min: AppConstants.minPlaybackSpeed,
          max: AppConstants.maxPlaybackSpeed,
          onChanged: onChanged,
          divisions:
              ((AppConstants.maxPlaybackSpeed - AppConstants.minPlaybackSpeed) /
                      AppConstants.playbackSpeedStep)
                  .round(),
          label: '${speed.toStringAsFixed(2)}x',
        ),
      ],
    );
  }
}
