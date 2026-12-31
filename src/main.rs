#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod install;
mod model;
mod report;
mod spending;
#[cfg(test)]
mod tests;
mod ui;
#[cfg(windows)]
mod update;
#[cfg(not(windows))]
fn main() {}
#[cfg(windows)]
fn main() -> eframe::Result<()> {
    match install::prepare() {
        Ok(true) => return Ok(()),
        Err(e) => {
            install::warning(&format!("Could not complete setup. {e}"));
            return Ok(());
        }
        _ => {}
    }
    let mut icon = egui::IconData {
        rgba: vec![],
        width: 64,
        height: 64,
    };
    for y in 0..64 {
        for x in 0..64 {
            icon.rgba.extend(
                if y < 48
                    && ((x >= 12 && x < 22 && y > 33)
                        || (x >= 27 && x < 37 && y > 23)
                        || (x >= 42 && x < 52 && y > 12))
                {
                    [222, 199, 161, 255]
                } else {
                    [22, 22, 24, 255]
                },
            )
        }
    }
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900., 600.])
            .with_maximized(true)
            .with_min_inner_size([620., 420.])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "My Finance",
        opts,
        Box::new(|cc| {
            ui::design::fonts(&cc.egui_ctx);
            let dir = std::path::PathBuf::from(
                std::env::var_os("LOCALAPPDATA").expect("Windows LocalAppData"),
            )
            .join("My Finance");
            let mut app = ui::App::new(dir);
            app.updates.check();
            if std::env::args().any(|a| a == "--sign-in") {
                app.start_private();
            }
            Ok(Box::new(app))
        }),
    )
}
