#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod csg;
mod geom;
mod i18n;
mod render;
mod scene;
mod slicer;

use eframe::egui;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let mut screenshot: Option<std::path::PathBuf> = None;
    let mut open_file: Option<std::path::PathBuf> = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--screenshot" && i + 1 < args.len() {
            screenshot = Some(args[i + 1].clone().into());
            i += 2;
        } else {
            if !args[i].starts_with("-") {
                open_file = Some(args[i].clone().into());
            }
            i += 1;
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("ShapeShop 3D")
        .with_inner_size([1400.0, 880.0])
        .with_min_inner_size([980.0, 620.0]);

    let shot = screenshot.is_some();
    if shot {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    let mut options = eframe::NativeOptions {
        viewport,
        depth_buffer: 24,
        multisampling: 4,
        persist_window: !shot,
        ..Default::default()
    };

    #[cfg(target_os = "macos")]
    if shot {
        options.event_loop_builder = Some(Box::new(|builder| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            builder.with_activate_ignoring_other_apps(false);
        }));
    }
    #[cfg(not(target_os = "macos"))]
    let _ = &mut options;

    eframe::run_native(
        "ShapeShop 3D",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, screenshot, open_file)))),
    )
}
