import 'dart:io';
import 'package:path/path.dart' as p;
import 'package:crypto/crypto.dart'; // For hashing file contents to generate unique IDs

class FileUtils {
  static Future<String> computeFileHash(String filePath) async {
    final file = File(filePath);
    final bytes = await file.readAsBytes();
    return sha256.convert(bytes).toString();
  }

  static String getFileExtension(String filePath) =>
      p.extension(filePath).toLowerCase().replaceAll('.', '');

  static String getFileName(String filePath) => p.basename(filePath);

  static String getDirectory(String filePath) => p.dirname(filePath);

  static Future<bool> fileExists(String filePath) => File(filePath).exists();

  static Future<int> getFileSize(String filePath) async {
    final stat = await File(filePath).stat();
    return stat.size;
  }

  static String formatFileSize(int bytes) {
    if (bytes < 1024) return '${bytes}B';
    if (bytes < 1024 * 1024) {
      return '${(bytes / 1024).toStringAsFixed(1)}KB';
    }
    if (bytes < 1024 * 1024 * 1024) {
      return '${(bytes / (1024 * 1024)).toStringAsFixed(1)}MB';
    }
    return '${(bytes / (1024 * 1024 * 1024)).toStringAsFixed(1)}GB';
  }
}
