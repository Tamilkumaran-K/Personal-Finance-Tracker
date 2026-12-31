use super::*;
use crate::update::{self, Update, CURRENT};
use std::{
    thread::{self, JoinHandle},
    time::Duration,
};

#[derive(Default)]
pub enum Updates {
    #[default]
    Idle,
    Checking(JoinHandle<Result<Option<Update>, String>>),
    Available(Update),
    Downloading(JoinHandle<Result<Vec<u8>, String>>),
    Failed(String),
    Status(String),
}

impl Updates {
    pub fn check(&mut self) {
        *self = Self::Checking(thread::spawn(update::check));
    }

    pub(super) fn settings(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            title(ui, &format!("My Finance {CURRENT} · Windows x64"));
            match self {
                Self::Checking(_) => caption(ui, "Checking GitHub for updates…"),
                Self::Downloading(_) => caption(ui, "Downloading update…"),
                _ => {
                    if let Self::Status(text) = self {
                        caption(ui, text.as_str());
                    }
                    if secondary(ui, "Check for updates") {
                        self.check();
                    }
                }
            }
            ui.collapsing("Licenses", |ui| {
                ui.label(include_str!("../LICENSE"));
                ui.separator();
                ui.label(include_str!("../fonts/OFL.txt"));
            });
        });
    }

    pub(super) fn show(&mut self, ctx: &Context) {
        match self {
            Self::Checking(job) if job.is_finished() => {
                let Self::Checking(job) = std::mem::take(self) else {
                    unreachable!()
                };
                *self = match job.join() {
                    Ok(Ok(Some(update))) => Self::Available(update),
                    Ok(Ok(None)) => Self::Status("You have the latest version.".into()),
                    // Offline use should never trigger an error popup.
                    Ok(Err(e)) => Self::Status(e),
                    Err(_) => Self::Status("Update check interrupted.".into()),
                };
            }
            Self::Downloading(job) if job.is_finished() => {
                let Self::Downloading(job) = std::mem::take(self) else {
                    unreachable!()
                };
                let result = job
                    .join()
                    .unwrap_or_else(|_| Err("Download interrupted.".into()))
                    .and_then(|bytes| update::install(&bytes));
                match result {
                    Ok(()) => ctx.send_viewport_cmd(ViewportCommand::Close),
                    Err(e) => *self = Self::Failed(e),
                }
            }
            Self::Checking(_) => {
                ctx.request_repaint_after(Duration::from_millis(250));
                return;
            }
            _ => {}
        }
        if matches!(self, Self::Idle | Self::Status(_) | Self::Checking(_)) {
            return;
        }
        let mut accept = false;
        let mut dismiss = false;
        Modal::new(Id::new("windows-update")).show(ctx, |ui| {
            ui.set_width(390.);
            ui.spacing_mut().item_spacing = vec2(12., 12.);
            match self {
                Self::Available(update) => {
                    title(ui, &format!("My Finance {} is available", update.version));
                    caption(ui, format!("You’re using {CURRENT}. Download the update from GitHub and restart now? Your saved records and settings will stay on this PC. Unsaved edits will be lost."));
                    ui.horizontal(|ui| {
                        accept = action(ui, "Update and restart");
                        dismiss = secondary(ui, "Later");
                    });
                }
                Self::Downloading(_) => {
                    title(ui, "Updating My Finance");
                    ui.spinner();
                    caption(ui, "Downloading and verifying the Windows app…");
                    ctx.request_repaint_after(Duration::from_millis(200));
                }
                Self::Failed(e) => {
                    title(ui, "Update unsuccessful");
                    caption(ui, e.as_str());
                    dismiss = secondary(ui, "Close");
                }
                _ => {}
            }
        });
        if accept {
            if let Self::Available(update) = std::mem::take(self) {
                *self = Self::Downloading(thread::spawn(move || update.download()));
                ctx.request_repaint();
            }
        } else if dismiss {
            *self = Self::Idle;
        }
    }
}

#[test]
fn offers_update_and_respects_later() {
    let mut state = Updates::Available(Update::sample());
    let ctx = Context::default();
    let mut frame = |events: Vec<Event>| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(620., 420.))),
                events,
                ..Default::default()
            },
            |ctx| state.show(ctx),
        )
    };
    frame(vec![]);
    frame(vec![]);
    let out = frame(vec![]);
    let position = |label| {
        out.shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Text(t) if t.galley.text() == label => Some(t.pos + t.galley.size() / 2.),
                _ => None,
            })
            .unwrap_or_else(|| panic!("Missing update control {label}"))
    };
    position("My Finance 5.3.1 is available");
    position("Update and restart");
    let pos = position("Later");
    frame(vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::default(),
        }]);
    }
    assert!(matches!(state, Updates::Idle));
}
