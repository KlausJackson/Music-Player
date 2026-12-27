package com.musicplayer

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.graphics.BitmapFactory
import android.graphics.drawable.Icon
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.media.MediaMetadata
import android.media.session.MediaSession
import android.media.session.PlaybackState
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import android.util.Log

/** What Rust says is playing. */
private class NowPlaying(
  val title: String = "",
  val artist: String = "",
  val durationMs: Long = 0,
  val positionMs: Long = 0,
  val speed: Float = 1f,
  val playing: Boolean = false,
  val cover: String? = null,
)

/**
 * Keeps the app alive while music plays and shows it in the notification shade and on the lock
 * screen. The audio itself comes from Rust; this only reports state and forwards buttons.
 */
class MediaService : Service() {
  companion object {
    private const val CHANNEL = "playback"
    private const val ID = 1

    init {
      System.loadLibrary("musicplayer")
    }

    /** Sends a button press to Rust. */
    @JvmStatic private external fun send(action: String, positionMs: Long)

    @Volatile private var running: MediaService? = null
    @Volatile private var now = NowPlaying()
    private val main = Handler(Looper.getMainLooper())

    /** Called by Rust, from any thread. */
    @JvmStatic
    fun update(
      context: Context, title: String, artist: String, durationMs: Long, positionMs: Long,
      speed: Float, playing: Boolean, cover: String,
    ) {
      now = NowPlaying(title, artist, durationMs, positionMs, speed, playing, cover.ifEmpty { null })
      main.post {
        val service = running
        if (service != null) service.show()
        else if (now.playing) {
          try {
            context.startForegroundService(Intent(context, MediaService::class.java))
          } catch (e: Exception) {
            Log.w("MediaService", "cannot start in the background", e)
          }
        }
      }
    }

    /** Called by Rust when nothing is left to play. */
    @JvmStatic
    fun stop(context: Context) {
      main.post { context.stopService(Intent(context, MediaService::class.java)) }
    }
  }

  private lateinit var session: MediaSession
  private lateinit var audio: AudioManager
  private lateinit var wake: PowerManager.WakeLock
  private lateinit var focus: AudioFocusRequest
  private var hasFocus = false
  /** Paused by a call or another app, so resume when it is done. */
  private var interrupted = false

  private val unplugged = object : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = send("pause", 0)
  }

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onCreate() {
    super.onCreate()
    audio = getSystemService(AudioManager::class.java)
    wake = getSystemService(PowerManager::class.java)
      .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "musicplayer:playback")
      .apply { setReferenceCounted(false) }
    focus = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
      .setAudioAttributes(
        AudioAttributes.Builder()
          .setUsage(AudioAttributes.USAGE_MEDIA)
          .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
          .build()
      )
      .setOnAudioFocusChangeListener(::onFocus)
      .build()

    getSystemService(NotificationManager::class.java).createNotificationChannel(
      NotificationChannel(CHANNEL, "Playback", NotificationManager.IMPORTANCE_LOW)
    )
    session = MediaSession(this, "MusicPlayer").apply {
      setCallback(object : MediaSession.Callback() {
        override fun onPlay() = send("play", 0)
        override fun onPause() = send("pause", 0)
        override fun onStop() = send("pause", 0)
        override fun onSkipToNext() = send("next", 0)
        override fun onSkipToPrevious() = send("previous", 0)
        override fun onSeekTo(pos: Long) = send("seek", pos)
      })
      isActive = true
    }
    registerReceiver(unplugged, IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY))
    running = this
  }

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    // Buttons in the notification come back here.
    intent?.action?.let { send(it, 0) }
    show()
    // A button of a notification that outlived the app: there is nothing to play.
    if (now.title.isEmpty()) stopSelf()
    return START_NOT_STICKY
  }

  private fun onFocus(change: Int) {
    when (change) {
      AudioManager.AUDIOFOCUS_GAIN -> if (interrupted) {
        interrupted = false
        send("play", 0)
      }
      AudioManager.AUDIOFOCUS_LOSS_TRANSIENT -> if (now.playing) {
        interrupted = true
        send("pause", 0)
      }
      AudioManager.AUDIOFOCUS_LOSS -> {
        hasFocus = false
        interrupted = false
        send("pause", 0)
      }
      // For short sounds Android lowers our volume by itself.
    }
  }

  private fun show() {
    val state = now
    if (state.playing) {
      interrupted = false
      if (!hasFocus) {
        hasFocus = audio.requestAudioFocus(focus) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED
      }
      wake.acquire(12 * 60 * 60 * 1000L)
    } else {
      wake.release()
    }

    val cover = state.cover?.let(::loadCover)
    session.setMetadata(
      MediaMetadata.Builder()
        .putString(MediaMetadata.METADATA_KEY_TITLE, state.title)
        .putString(MediaMetadata.METADATA_KEY_ARTIST, state.artist)
        .putLong(MediaMetadata.METADATA_KEY_DURATION, state.durationMs)
        .putBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART, cover)
        .build()
    )
    session.setPlaybackState(
      PlaybackState.Builder()
        .setActions(
          PlaybackState.ACTION_PLAY or PlaybackState.ACTION_PAUSE or
            PlaybackState.ACTION_PLAY_PAUSE or PlaybackState.ACTION_SKIP_TO_NEXT or
            PlaybackState.ACTION_SKIP_TO_PREVIOUS or PlaybackState.ACTION_SEEK_TO
        )
        .setState(
          if (state.playing) PlaybackState.STATE_PLAYING else PlaybackState.STATE_PAUSED,
          state.positionMs,
          state.speed,
        )
        .build()
    )

    val open = PendingIntent.getActivity(
      this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE
    )
    val notification = Notification.Builder(this, CHANNEL)
      .setSmallIcon(if (state.playing) android.R.drawable.ic_media_play else android.R.drawable.ic_media_pause)
      .setContentTitle(state.title)
      .setContentText(state.artist)
      .setLargeIcon(cover)
      .setContentIntent(open)
      .setVisibility(Notification.VISIBILITY_PUBLIC)
      .setShowWhen(false)
      .addAction(button("previous", "Previous", android.R.drawable.ic_media_previous))
      .addAction(
        if (state.playing) button("pause", "Pause", android.R.drawable.ic_media_pause)
        else button("play", "Play", android.R.drawable.ic_media_play)
      )
      .addAction(button("next", "Next", android.R.drawable.ic_media_next))
      .setStyle(
        Notification.MediaStyle()
          .setMediaSession(session.sessionToken)
          .setShowActionsInCompactView(0, 1, 2)
      )
      .build()
    try {
      if (Build.VERSION.SDK_INT >= 29) {
        startForeground(ID, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK)
      } else {
        startForeground(ID, notification)
      }
    } catch (e: Exception) {
      Log.w("MediaService", "cannot enter the foreground", e)
    }
  }

  private fun button(action: String, label: String, icon: Int) = Notification.Action.Builder(
    Icon.createWithResource(this, icon),
    label,
    PendingIntent.getService(
      this, 0, Intent(this, MediaService::class.java).setAction(action), PendingIntent.FLAG_IMMUTABLE
    ),
  ).build()

  /** Decoded at reduced size: full covers can be larger than a notification may be. */
  private fun loadCover(path: String) = BitmapFactory.Options().run {
    inJustDecodeBounds = true
    BitmapFactory.decodeFile(path, this)
    inSampleSize = maxOf(1, maxOf(outWidth, outHeight) / 512)
    inJustDecodeBounds = false
    BitmapFactory.decodeFile(path, this)
  }

  /** Swiping the app away keeps music playing; when paused it closes everything. */
  override fun onTaskRemoved(rootIntent: Intent?) {
    if (!now.playing) stopSelf()
  }

  override fun onDestroy() {
    running = null
    send("pause", 0)
    unregisterReceiver(unplugged)
    audio.abandonAudioFocusRequest(focus)
    wake.release()
    session.release()
    super.onDestroy()
  }
}
