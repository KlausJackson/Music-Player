use std::{collections::HashMap, env};

fn main() {
    let ui = env::var("DEP_SLIMUI_UI").expect("slimui sets this");
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(HashMap::from([("slimui".into(), ui.into())]))
        .with_style("fluent".into());
    slint_build::compile_with_config("ui/app.slint", config).unwrap();

    #[cfg(windows)]
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("icons/icon.ico")
            .set("ProductName", "Music Player")
            .set("FileDescription", "Music Player")
            .compile()
            .unwrap();
    }
}
