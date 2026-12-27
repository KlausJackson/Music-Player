//! Android only: starting up, and the media service that keeps music playing in the
//! background. The Kotlin half is in `app/android`.

use crate::{
    core::{Core, News},
    engine::Cmd,
};
use jni::{
    objects::{GlobalRef, JClass, JString, JValue},
    sys::jlong,
    JNIEnv, JavaVM,
};
use slint::{android::AndroidApp, ComponentHandle};
use std::sync::{Arc, OnceLock};

/// What is needed to reach the service, also while there is no activity.
struct Service {
    vm: JavaVM,
    class: GlobalRef,
    context: GlobalRef,
}

static SERVICE: OnceLock<Service> = OnceLock::new();

#[no_mangle]
fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("MusicPlayer"),
    );
    if let Err(e) = start(app) {
        log::error!("can't start: {e}");
    }
    // The activity is gone. Music plays on without it.
    crate::UI.take();
    crate::show::undress("main");
    if let Some(core) = Core::get() {
        core.set_visible(false);
        core.save_session();
    }
}

fn start(app: AndroidApp) -> Result<(), Box<dyn std::error::Error>> {
    let files = app.internal_data_path().ok_or("no folder for data")?;
    let data = files.parent().unwrap_or(&files).to_path_buf();
    slimui::android::init(app, |on| {
        if let Some(core) = Core::get() {
            core.set_visible(on);
            // Changes that nobody could see were not shown.
            if let Some(ui) = crate::ui().filter(|_| on) {
                ui.player_changed(true);
                crate::show::play(&core);
            }
        }
    })?;
    if SERVICE.get().is_none() {
        if let Some(s) = find_service() {
            let _ = SERVICE.set(s);
        }
    }
    let core = Core::start(&data, data.join("cache"), crate::news)?;
    let ui = crate::open(&core)?;
    ui.win.on_theme_changed(slimui::android::set_dark);
    slimui::android::set_dark(ui.win.invoke_is_dark());
    ui.scan();
    ui.win.run()?;
    Ok(())
}

/// Native threads can't look up the app's classes by name, so keep this one.
fn find_service() -> Option<Service> {
    slimui::android::with_activity(|env, activity| {
        let loader = env.call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?.l()?;
        let name = env.new_string("com.musicplayer.MediaService")?;
        let class = env
            .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[(&name).into()])?
            .l()?;
        let context =
            env.call_method(activity, "getApplicationContext", "()Landroid/content/Context;", &[])?.l()?;
        Ok(Service { vm: env.get_java_vm()?, class: env.new_global_ref(class)?, context: env.new_global_ref(context)? })
    })
}

/// `done` gets whether music files may be read.
pub fn request_access(done: impl FnOnce(bool) + 'static) {
    let name = if AndroidApp::sdk_version() >= 33 { "READ_MEDIA_AUDIO" } else { "READ_EXTERNAL_STORAGE" };
    slimui::android::permission(&format!("android.permission.{name}"), done);
}

pub fn on_news(_: &Arc<Core>, _: &News) {}

/// Shows what is playing in the notification and on the lock screen. Works on any thread.
pub fn media_changed(core: &Core) {
    let Some(s) = SERVICE.get() else { return };
    let song = core.current_song();
    let cover = song.as_ref().and_then(|s| core.cover_file(s));
    let cover = cover.map_or(String::new(), |f| f.to_string_lossy().into_owned());
    let (position, speed, playing) = {
        let p = core.player.lock().unwrap();
        ((p.position * 1000.0) as i64, p.speed, p.playing)
    };
    let sent = (|| -> jni::errors::Result<()> {
        let mut env = s.vm.attach_current_thread()?;
        let result = env.with_local_frame(16, |env| -> jni::errors::Result<()> {
            let class = <&JClass>::from(s.class.as_obj());
            let context = JValue::from(s.context.as_obj());
            let Some(song) = song else {
                env.call_static_method(class, "stop", "(Landroid/content/Context;)V", &[context])?;
                return Ok(());
            };
            let title = env.new_string(&song.title)?;
            let artist = env.new_string(&song.artist)?;
            let cover = env.new_string(cover)?;
            env.call_static_method(
                class,
                "update",
                "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;JJFZLjava/lang/String;)V",
                &[
                    context,
                    (&title).into(),
                    (&artist).into(),
                    song.duration_ms.into(),
                    position.into(),
                    speed.into(),
                    playing.into(),
                    (&cover).into(),
                ],
            )?;
            Ok(())
        });
        if env.exception_check()? {
            env.exception_describe()?;
            env.exception_clear()?;
        }
        result
    })();
    if let Err(e) = sent {
        log::warn!("media service: {e}");
    }
}

/// The notification, lock screen, headset buttons and audio focus.
#[no_mangle]
extern "system" fn Java_com_musicplayer_MediaService_send(
    mut env: JNIEnv,
    _: JClass,
    action: JString,
    position: jlong,
) {
    let Some(core) = Core::get() else { return };
    let action = env.get_string(&action).map(String::from).unwrap_or_default();
    core.engine.send(match action.as_str() {
        "play" => Cmd::Play,
        "pause" => Cmd::Pause,
        "next" => Cmd::Next,
        "previous" => Cmd::Previous,
        "seek" => Cmd::Seek(position as f64 / 1000.0),
        _ => return,
    });
}
