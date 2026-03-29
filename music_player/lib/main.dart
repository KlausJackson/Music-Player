import 'package:flutter/material.dart';
import 'core/di/injection_container.dart' as di;
import 'app/app.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();

  await di.init();

  runApp(const MusicPlayerApp());
}
