#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod engine;
mod i18n;
mod log_file;
mod models;
mod platform;
mod theme;
mod ui;

use crate::engine::JailSpyEngine;
use crate::models::APP_VERSION;
use crate::ui::JailSpyApp;
use std::env;
use std::path::PathBuf;

fn build_window_icon() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    let c = (size as f32 - 1.0) / 2.0;

    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let dx = x as f32 - c;
            let dy = y as f32 - c;
            let dist = (dx * dx + dy * dy).sqrt();

            // Rounded square background (#19191b)
            let rx = (dx.abs() - 20.0).max(0.0);
            let ry = (dy.abs() - 20.0).max(0.0);
            if (rx * rx + ry * ry).sqrt() > 11.0 {
                continue;
            }
            let mut col = [0x19u8, 0x19, 0x1b, 0xff];

            // Outer hairline border
            if (rx * rx + ry * ry).sqrt() > 9.6 {
                col = [0x38, 0x38, 0x3b, 0xff];
            }
            // Crosshair circle (#ededed)
            if (dist - 16.5).abs() <= 1.8 {
                col = [0xed, 0xed, 0xed, 0xff];
            }
            // Crosshair ticks
            let on_v = dx.abs() <= 1.6 && ((dy.abs() >= 11.5 && dy.abs() <= 22.5));
            let on_h = dy.abs() <= 1.6 && ((dx.abs() >= 11.5 && dx.abs() <= 22.5));
            if on_v || on_h {
                col = [0xed, 0xed, 0xed, 0xff];
            }
            // Warm amber center dot (#d99b38)
            if dist <= 5.0 {
                col = [0xd9, 0x9b, 0x38, 0xff];
            }
            rgba[idx..idx + 4].copy_from_slice(&col);
        }
    }

    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("JailSpy {APP_VERSION}");
        return Ok(());
    }
    if args.iter().any(|a| a == "--diagnose") {
        for line in platform::diagnose() {
            println!("{line}");
        }
        return Ok(());
    }
    let force_setup = args.iter().any(|a| a == "--setup");
    let custom_config = args
        .windows(2)
        .find(|w| w[0] == "--config")
        .map(|w| PathBuf::from(&w[1]));

    let (data_dir, config_dir) = platform::app_dirs();
    let config_path = custom_config.unwrap_or_else(|| config_dir.join("config.json"));
    let token_path = data_dir.join("muffinhook-token");

    log_file::init(data_dir.join("jailspy.log"), platform::latest_log_path());
    log_file::info(
        "app",
        format!(
            "start JailSpy {APP_VERSION} (native Rust) os={} arch={}",
            env::consts::OS,
            env::consts::ARCH
        ),
    );
    for line in platform::diagnose() {
        log_file::info("diag", line);
    }

    let engine = JailSpyEngine::new(config_path, token_path);
    engine.start();

    let options = eframe::NativeOptions {
        // Disable blocking swap-interval vsync so Wayland (Hyprland) never stalls
        // eglSwapBuffers and triggers "Not Responding" while the window is occluded.
        vsync: false,
        viewport: egui::ViewportBuilder::default()
            .with_title("JailSpy")
            .with_app_id("jailspy")
            .with_inner_size([1240.0, 800.0])
            .with_min_inner_size([920.0, 620.0])
            .with_icon(build_window_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "JailSpy",
        options,
        Box::new(move |cc| Ok(Box::new(JailSpyApp::new(cc, engine, force_setup)))),
    )
}
