#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[macro_use]
mod pt_pt;
mod config;
mod data;
mod icons;
mod theme;
mod ui;

use std::path::PathBuf;

struct CliArgs {
    autodata_dir: Option<PathBuf>,
    open_mid: Option<String>,
    open_cat: Option<ui::categories::CategoryKind>,
    theme: Option<config::AppTheme>,
    windowed: bool,
}

fn parse_cli() -> CliArgs {
    let mut out = CliArgs {
        autodata_dir: None,
        open_mid: None,
        open_cat: None,
        theme: None,
        windowed: false,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--autodata-dir" || arg == "--data-dir" {
            out.autodata_dir = args.next().map(PathBuf::from);
        } else if let Some(rest) = arg
            .strip_prefix("--autodata-dir=")
            .or_else(|| arg.strip_prefix("--data-dir="))
        {
            out.autodata_dir = Some(PathBuf::from(rest));
        } else if arg == "--open-mid" {
            out.open_mid = args.next();
        } else if let Some(rest) = arg.strip_prefix("--open-mid=") {
            out.open_mid = Some(rest.to_string());
        } else if arg == "--open-cat" {
            out.open_cat = args
                .next()
                .and_then(|s| ui::categories::CategoryKind::from_cli_name(&s));
        } else if let Some(rest) = arg.strip_prefix("--open-cat=") {
            out.open_cat = ui::categories::CategoryKind::from_cli_name(rest);
        } else if arg == "--theme" {
            out.theme = args.next().and_then(|s| parse_theme(&s));
        } else if let Some(rest) = arg.strip_prefix("--theme=") {
            out.theme = parse_theme(rest);
        } else if arg == "--windowed" {
            out.windowed = true;
        }
    }
    out
}

fn parse_theme(s: &str) -> Option<config::AppTheme> {
    match s.to_lowercase().as_str() {
        "dark" => Some(config::AppTheme::WorkshopDark),
        "light" | "classic" => Some(config::AppTheme::ClassicWorkshop),
        _ => None,
    }
}

fn main() -> eframe::Result<()> {
    let cli = parse_cli();
    let startup_cfg = config::AppConfig::load();
    pt_pt::LANGUAGE.set(startup_cfg.language.unwrap_or_else(pt_pt::system_language)).expect("language already initialized");

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(tr!("OpenWorkshop - Offline Technical Reference"))
        .with_inner_size([1360.0, 840.0])
        .with_min_inner_size([860.0, 580.0])
        .with_maximized(!cli.windowed);
    if startup_cfg.borderless_fullscreen && !cli.windowed {
        viewport = viewport.with_fullscreen(true);
    }
    if let Some(icon) = icons::load_window_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "OpenWorkshop",
        options,
        Box::new(move |cc| {
            Ok(Box::new(ui::OpenWorkshopApp::new(
                cc,
                cli.autodata_dir,
                cli.open_mid,
                cli.open_cat,
                cli.theme,
            )))
        }),
    )
}
