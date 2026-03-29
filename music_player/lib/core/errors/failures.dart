import 'package:equatable/equatable.dart';

abstract class Failure extends Equatable {
  final String message;
  const Failure(this.message);

  @override
  List<Object?> get props => [message];
}

class FileNotFoundFailure extends Failure {
  const FileNotFoundFailure(String path) : super('File not found: $path');
}

class DatabaseFailure extends Failure {
  const DatabaseFailure(String message) : super(message);
}

class NetworkFailure extends Failure {
  const NetworkFailure(String message) : super(message);
}

class PermissionFailure extends Failure {
  const PermissionFailure(String message) : super(message);
}

class MetadataFailure extends Failure {
  const MetadataFailure(String message) : super(message);
}

class LyricsNotFoundFailure extends Failure {
  const LyricsNotFoundFailure(String songId)
      : super('Lyrics not found for song: $songId');
}

class AudioPlayerFailure extends Failure {
  const AudioPlayerFailure(String message) : super(message);
}

class PlaylistFailure extends Failure {
  const PlaylistFailure(String message) : super(message);
}

class UnknownFailure extends Failure {
  const UnknownFailure(String message) : super(message);
}
