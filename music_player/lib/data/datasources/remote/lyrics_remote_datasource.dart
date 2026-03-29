import 'package:dio/dio.dart';
import '../../../core/constants/app_constants.dart';

class LyricsRemoteDataSource {
  final Dio _dio;

  LyricsRemoteDataSource(this._dio);

  Future<String?> fetchLyrics(String artist, String title) async {
    try {
      final encodedArtist = Uri.encodeComponent(artist);
      final encodedTitle = Uri.encodeComponent(title);
      final url = '${AppConstants.lyricsOvhBaseUrl}/$encodedArtist/$encodedTitle';
      final response = await _dio.get(url);
      if (response.statusCode == 200) {
        final data = response.data as Map<String, dynamic>;
        return data['lyrics'] as String?;
      }
      return null;
    } catch (_) {
      return null;
    }
  }
}
