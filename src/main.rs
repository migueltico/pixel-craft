#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent;
mod catalog;
mod controls;
mod edit;
mod effects;
mod example;
mod export;
mod mcp;
mod onion;
mod palettes;
mod pattern;
mod pixels;
mod project;
mod rig;
mod selection;
mod session;
mod skeleton;
mod storage;
#[cfg(test)]
mod tests;
mod timing;
mod ui;
mod workspace;

use eframe::egui;
#[cfg(test)]
use project::{Character, Project, Selection};
#[cfg(test)]
use session::Session;
use std::path::PathBuf;

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.iter().any(|a| a == "--mcp") {
        let slot = args
            .windows(2)
            .find(|p| p[0] == "--session")
            .and_then(|p| p[1].to_str()?.parse::<u16>().ok())
            .unwrap_or(1);
        if let Err(e) = mcp::serve(args.iter().any(|a| a == "--headless"), slot) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    let open = args.first().map(PathBuf::from).filter(|p| p.is_file());
    let bitmap = image::load_from_memory(include_bytes!("../icons/icon.png"))
        .expect("Icono")
        .into_rgba8();
    let icon = egui::IconData {
        width: bitmap.width(),
        height: bitmap.height(),
        rgba: bitmap.into_raw(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Pixel Craft")
            .with_maximized(true)
            .with_min_inner_size([880., 600.])
            .with_icon(icon),
        persist_window: false,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "Pixel Craft",
        options,
        Box::new(move |cc| Ok(Box::new(ui::Editor::new(cc, open)))),
    ) {
        let _ = rfd::MessageDialog::new()
            .set_title("Pixel Craft")
            .set_description(e.to_string())
            .show();
        std::process::exit(1);
    }
}
