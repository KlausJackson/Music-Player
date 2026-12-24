//! Android only: permission prompt and the media service that keeps playback alive in the
//! background. The Kotlin half is in gen/android/app/src/main/java/com/musicplayer.

use crate::{engine::Cmd, App};
use serde::{Deserialize, Serialize};
use tauri::{
    ipc::{Channel, InvokeResponseBody},
    plugin::{Builder, PluginHandle, TauriPlugin},
    AppHandle, Manager, Wry,
};

struct Media(PluginHandle<Wry>);

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("media")
        .setup(|app, api| {
            app.manage(Media(api.register_android_plugin("com.musicplayer", "MediaPlugin")?));
            Ok(())
        })
        .build()
}

#[derive(Deserialize)]
struct Pressed {
    action: String,
    #[serde(default)]
    position: f64,
}

/// Listens for the notification, lock screen, headset buttons and audio focus.
pub fn setup(handle: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    #[derive(Serialize)]
    struct Args {
        channel: Channel,
    }
    let h = handle.clone();
    let channel = Channel::new(move |body| {
        let InvokeResponseBody::Json(json) = body else { return Ok(()) };
        let p: Pressed = serde_json::from_str(&json)?;
        h.state::<App>().engine.send(match p.action.as_str() {
            "play" => Cmd::Play,
            "pause" => Cmd::Pause,
            "next" => Cmd::Next,
            "previous" => Cmd::Previous,
            "seek" => Cmd::Seek(p.position),
            _ => return Ok(()),
        });
        Ok(())
    });
    handle.state::<Media>().0.run_mobile_plugin::<()>("watch", Args { channel })?;
    Ok(())
}

pub fn request_access(handle: &AppHandle) -> bool {
    #[derive(Deserialize)]
    struct Access {
        granted: bool,
    }
    handle
        .state::<Media>()
        .0
        .run_mobile_plugin::<Access>("requestAccess", ())
        .is_ok_and(|a| a.granted)
}

pub fn media_changed(handle: &AppHandle) {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Now {
        title: String,
        artist: String,
        duration_ms: i64,
        position_ms: i64,
        speed: f32,
        playing: bool,
        cover: Option<String>,
    }
    let app = handle.state::<App>();
    let Some(song) = app.current_song() else {
        let _ = handle.state::<Media>().0.run_mobile_plugin::<()>("clear", ());
        return;
    };
    let p = app.player.lock().unwrap().clone();
    let now = Now {
        cover: crate::cover_file(handle, &song).map(|f| f.to_string_lossy().into_owned()),
        title: song.title,
        artist: song.artist,
        duration_ms: song.duration_ms,
        position_ms: (p.position * 1000.0) as i64,
        speed: p.speed,
        playing: p.playing,
    };
    if let Err(e) = handle.state::<Media>().0.run_mobile_plugin::<()>("update", now) {
        log::warn!("media session: {e}");
    }
}
