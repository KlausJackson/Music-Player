package com.musicplayer

import dev.slimui.SlimActivity

class MainActivity : SlimActivity() {
  companion object {
    init {
      System.loadLibrary("musicplayer")
    }
  }
}
