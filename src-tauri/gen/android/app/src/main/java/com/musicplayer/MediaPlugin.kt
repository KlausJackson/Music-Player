package com.musicplayer

import android.Manifest
import android.app.Activity
import android.os.Build
import app.tauri.PermissionState
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Channel
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class WatchArgs {
  lateinit var channel: Channel
}

@InvokeArg
class NowPlaying {
  var title: String = ""
  var artist: String = ""
  var durationMs: Long = 0
  var positionMs: Long = 0
  var speed: Float = 1f
  var playing: Boolean = false
  var cover: String? = null
}

/** Bridge between the Rust player and [MediaService]. */
@TauriPlugin(
  permissions = [
    Permission(strings = [Manifest.permission.READ_MEDIA_AUDIO], alias = "audio"),
    Permission(strings = [Manifest.permission.READ_EXTERNAL_STORAGE], alias = "storage"),
  ]
)
class MediaPlugin(private val activity: Activity) : Plugin(activity) {
  private val access = if (Build.VERSION.SDK_INT >= 33) "audio" else "storage"

  @Command
  fun watch(invoke: Invoke) {
    val channel = invoke.parseArgs(WatchArgs::class.java).channel
    MediaService.send = { action, positionMs ->
      channel.send(JSObject().apply {
        put("action", action)
        put("position", positionMs / 1000.0)
      })
    }
    invoke.resolve()
  }

  @Command
  fun update(invoke: Invoke) {
    MediaService.update(activity.applicationContext, invoke.parseArgs(NowPlaying::class.java))
    invoke.resolve()
  }

  @Command
  fun clear(invoke: Invoke) {
    MediaService.stop(activity.applicationContext)
    invoke.resolve()
  }

  @Command
  fun requestAccess(invoke: Invoke) {
    if (getPermissionState(access) == PermissionState.GRANTED) answer(invoke)
    else requestPermissionForAlias(access, invoke, "answer")
  }

  @PermissionCallback
  fun answer(invoke: Invoke) {
    invoke.resolve(JSObject().apply {
      put("granted", getPermissionState(access) == PermissionState.GRANTED)
    })
  }
}
