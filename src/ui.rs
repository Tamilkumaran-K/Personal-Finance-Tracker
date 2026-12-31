#[path = "components.rs"]
mod components;
#[path = "dialog.rs"]
mod dialog;
#[path = "quick.rs"]
mod quick;
use components::*;
#[path = "charts.rs"]
mod charts;
#[path = "design.rs"]
pub mod design;
#[cfg(all(windows, test))]
#[path = "entry_tests.rs"]
mod entry_tests;
#[path = "pages.rs"]
mod pages;
#[cfg(windows)]
#[path = "update_ui.rs"]
mod update_ui;
use crate::model::*;
use argon2::{
    password_hash::{PasswordHash, SaltString},
    Argon2, PasswordHasher, PasswordVerifier,
};
use egui::*;
use std::{fs, path::PathBuf};
const NAV: [&str; 12] = [
    "Overview",
    "Income",
    "Expenses",
    "Budgets",
    "Savings & goals",
    "Bills & loans",
    "Lent & borrowed",
    "Calendar",
    "Analytics",
    "Simulator & wishes",
    "Reports",
    "Settings",
];
const TYPES: [&[&str]; 12] = [
    &[],
    &["Income"],
    &["Expense"],
    &["Budget"],
    &["Goal", "Emergency", "Saving"],
    &["Bill", "Subscription", "Loan"],
    &["Lent", "Borrowed"],
    &[],
    &[],
    &["Wish"],
    &[],
    &[],
];
fn board_for(kind: &str) -> Option<usize> {
    TYPES.iter().position(|kinds| kinds.contains(&kind))
}
fn accent(_: &Ui) -> Color32 {
    Color32::from_rgb(222, 199, 161)
}
fn muted(ui: &mut Ui, t: impl Into<String>) {
    ui.label(RichText::new(t).size(14.).weak());
}
fn row(ui: &mut Ui, l: &str, r: &str) {
    let w = ui.available_width();
    let sizes = |ui: &Ui, t: &str| {
        ui.painter()
            .layout_no_wrap(
                t.into(),
                FontId::proportional(15.),
                ui.visuals().text_color(),
            )
            .size()
            .x
    };
    if sizes(ui, l) + sizes(ui, r) > w - 26. {
        ui.label(RichText::new(l).weak().size(13.));
        ui.label(RichText::new(r).strong());
    } else {
        ui.horizontal(|ui| {
            ui.label(l);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(r).strong());
            });
        });
    }
    ui.separator();
}
fn field(ui: &mut Ui, l: &str, v: &mut String) {
    input(ui, l, v, "0.00")
}
fn months(n: i64, v: i64) -> String {
    if n <= 0 {
        "Reached".into()
    } else if v <= 0 {
        "No monthly surplus".into()
    } else {
        format!("{} months", (n + v - 1) / v)
    }
}
fn percent(a: i64, b: i64) -> String {
    if b <= 0 {
        "—".into()
    } else {
        format!("{:.1}%", 100. * a as f64 / b as f64)
    }
}
fn cover(a: i64, b: i64) -> String {
    if b <= 0 {
        "Set essentials in Settings".into()
    } else {
        format!("{:.1} months", a as f64 / b as f64)
    }
}
fn open_dir(dir: &std::path::Path) {
    let _ = fs::create_dir_all(dir);
    let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
}
fn valid(pin: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|h| {
        Argon2::default()
            .verify_password(pin.as_bytes(), &h)
            .is_ok()
    })
}
struct Edit {
    item: Item,
    index: Option<usize>,
    fields: [String; 6],
    remove: bool,
    approved: bool,
}
impl Edit {
    fn new(item: Item, index: Option<usize>) -> Self {
        let fields = [
            dec(item.amount),
            dec(item.extra),
            dec(item.monthly),
            dec(item.rate),
            date(item.start).format("%Y-%m").to_string(),
            if item.end > 0 {
                date(item.end).format("%Y-%m").to_string()
            } else {
                String::new()
            },
        ];
        Self {
            item,
            index,
            fields,
            remove: false,
            approved: false,
        }
    }
    fn read(&mut self) -> Result<Item, String> {
        let r = &mut self.item;
        let f = &self.fields;
        if r.name.trim().is_empty() {
            return Err("Enter a name".into());
        }
        r.amount = amt(&f[0]).ok_or("Check amount")?;
        r.extra = amt(&f[1]).ok_or("Check saved or repaid value")?;
        r.monthly = amt(&f[2]).ok_or("Check contribution")?;
        r.rate = amt(&f[3]).ok_or("Check interest")?;
        r.start = parse(&f[4]).ok_or("Use YYYY-MM")?;
        r.end = if f[5].is_empty() {
            0
        } else {
            parse(&f[5]).ok_or("Use YYYY-MM")?
        };
        if r.end != 0 && r.end < r.start {
            return Err("End precedes start".into());
        }
        if r.debt() && r.extra > r.amount {
            return Err("Repayments exceed the original amount".into());
        }
        if r.amount == 0 {
            return Err("Enter an amount above zero".into());
        }
        Ok(r.clone())
    }
}
pub struct App {
    #[cfg(windows)]
    pub updates: update_ui::Updates,
    b: Book,
    dir: PathBuf,
    m: i32,
    page: usize,
    private: bool,
    locked: bool,
    pin: String,
    msg: String,
    draft: Option<Edit>,
    setup: Option<[String; 4]>,
    opened_at: Option<f64>,
    saved_notice: Option<(f64, String)>,
    reveal_entry: Option<usize>,
    all_entries: bool,
    entry_search: String,
    config: [String; 4],
    sim: [String; 3],
    calc: [String; 3],
    path: String,
    restore: Option<Book>,
    hwnd: isize,
    broken: bool,
    last: Option<Vec<u8>>,
}
impl App {
    pub fn new(dir: PathBuf) -> Self {
        let p = dir.join("Finance.json");
        let last = fs::read(&p).ok();
        let loaded = last
            .as_ref()
            .and_then(|v| serde_json::from_slice::<Book>(v).ok());
        let broken = p.exists() && loaded.is_none();
        let b = loaded.unwrap_or_default();
        let mut a = Self {
            #[cfg(windows)]
            updates: Default::default(),
            locked: !b.pin.is_empty(),
            b,
            dir,
            m: now(),
            page: if broken { 11 } else { 0 },
            private: false,
            pin: String::new(),
            msg: if broken {
                "Could not load data. Restore a backup before editing.".into()
            } else {
                String::new()
            },
            draft: None,
            setup: None,
            opened_at: None,
            saved_notice: None,
            reveal_entry: None,
            all_entries: false,
            entry_search: String::new(),
            config: Default::default(),
            calc: Default::default(),
            sim: ["0".into(), "0".into(), "0".into()],
            path: String::new(),
            restore: None,
            hwnd: 0,
            broken,
            last,
        };
        a.sync();
        a
    }
    fn sync(&mut self) {
        self.config = [
            self.b.opening,
            self.b.target,
            self.b.reserve,
            self.b.essential,
        ]
        .map(dec)
    }
    fn commit(&mut self, b: Book) -> bool {
        if self.broken && self.restore.is_none() {
            self.msg = "Restore a valid backup first".into();
            return false;
        }
        if fs::read(self.dir.join("Finance.json")).ok() != self.last {
            self.msg =
                "The file changed outside this window. Reopen My Finance before saving.".into();
            return false;
        }
        match save(&self.dir, &b) {
            Ok(()) => {
                self.last = serde_json::to_vec_pretty(&b).ok();
                self.b = b;
                self.reveal_entry = None;
                self.broken = false;
                self.sync();
                self.msg = "Saved on this laptop".into();
                self.setup = None;
                self.draft = None;
                self.restore = None;
                true
            }
            Err(e) => {
                self.msg = format!("Save failed. {e}");
                false
            }
        }
    }
    // Change the view only after the write succeeded. A recurring entry edited
    // in a later month should keep that month unless it no longer applies.
    fn commit_entry(&mut self, book: Book, index: usize) {
        if !self.commit(book) {
            return;
        }
        let item = &self.b.rows[index];
        let board = board_for(&item.kind).unwrap_or(self.page);
        if !item.active(self.m) {
            self.m = item.first_active_month().unwrap_or(item.start);
        }
        self.reveal_entry = Some(index);
        if self.all_entries {
            self.page = board;
            self.all_entries = !item.active(self.m);
            self.entry_search.clear();
        }
        self.msg = if item.kind == "Income" && !item.posted(self.m) {
            format!(
                "Scheduled in Income  ·  {} {}",
                item.day.min(days(self.m)),
                date(self.m).format("%b %Y")
            )
        } else {
            format!(
                "Saved to {}  ·  {}",
                NAV[board],
                date(self.m).format("%b %Y")
            )
        };
    }
    fn cash(&self, v: i64) -> String {
        if self.private {
            "••••••".into()
        } else {
            money(v)
        }
    }
    fn apply_edit(&mut self, action: i32) {
        let e = self.draft.as_mut().unwrap();
        if e.item.quick.is_some() && action == 1 {
            self.save_quick();
            return;
        }
        let mut b = self.b.clone();
        if action == 1 {
            if !e.item.target() && !e.item.debt() && e.item.kind != "Wish" && e.item.every == 0 {
                e.fields[5].clear();
            }
            match e.read() {
                Ok(item) => {
                    let index = e.index.unwrap_or(b.rows.len());
                    if let Some(i) = e.index {
                        b.rows[i] = item
                    } else {
                        b.rows.push(item)
                    }
                    self.commit_entry(b, index);
                    return;
                }
                Err(err) => {
                    self.msg = err;
                    return;
                }
            }
        } else if let Some(i) = e.index {
            match action {
                2 => {
                    b.rows[i].skip.insert(self.m);
                }
                3 if b.rows[i].start < self.m => {
                    b.rows[i].end = self.m - 1;
                }
                _ => {
                    if e.item.quick.is_some() {
                        b.undo_quick(i);
                    } else {
                        b.rows.remove(i);
                    }
                }
            }
        }
        self.commit(b);
    }
    fn simulator(&mut self, ui: &mut Ui) {
        let t = self.b.totals(self.m);
        let bal = self.b.balance(self.m);
        split(ui, 750., |ui, i| {
            card(ui, |ui| {
                if i == 0 {
                    title(ui, "Purchase simulator");
                    field(ui, "Purchase price (₹)", &mut self.sim[0]);
                    field(ui, "Monthly income change (+/−)", &mut self.sim[1]);
                    field(ui, "Monthly expense change (+/−)", &mut self.sim[2]);
                    return;
                }
                title(ui, "After the purchase");
                let n = self.sim.each_ref().map(|s| {
                    s.parse::<f64>()
                        .ok()
                        .filter(|x| x.abs() < 1e11)
                        .map(|x| (x * 100.).round() as i64)
                });
                if let [Some(cost), Some(inc), Some(ex)] = n {
                    if cost < 0 {
                        muted(ui, "Use a positive purchase price.");
                        return;
                    }
                    let rate = t.net() - t.due;
                    let after = rate + inc - ex;
                    caption(ui, "Savings after purchase");
                    ui.label(
                        RichText::new(self.cash(bal - cost))
                            .size(27.)
                            .color(accent(ui)),
                    );
                    ui.separator();
                    row(ui, "New monthly surplus", &self.cash(after));
                    row(
                        ui,
                        "Months covered by savings",
                        &cover(bal - cost, self.b.essential),
                    );
                    if self.b.target > 0 {
                        row(
                            ui,
                            "Target progress",
                            &format!(
                                "{}  →  {}",
                                percent(bal, self.b.target),
                                percent(bal - cost, self.b.target)
                            ),
                        );
                        row(
                            ui,
                            "Time to target",
                            &format!(
                                "{}  →  {}",
                                months(self.b.target - bal, rate),
                                months(self.b.target - bal + cost, after)
                            ),
                        )
                    }
                } else {
                    muted(ui, "Enter numeric values.")
                }
            })
        });
        card(ui, |ui| {
            title(ui, "Savings calculator");
            ui.columns(3, |col| {
                field(&mut col[0], "Starting savings", &mut self.calc[0]);
                field(&mut col[1], "Target", &mut self.calc[1]);
                field(&mut col[2], "Monthly amount", &mut self.calc[2]);
            });
            if let [Some(a), Some(b), Some(c)] = self.calc.each_ref().map(|s| amt(s)) {
                row(ui, "Estimated time", &months(b - a, c));
                row(ui, "Remaining", &money((b - a).max(0)));
            }
            muted(ui, "Assumes fixed monthly savings without interest.");
        });

        self.records(ui)
    }
    #[cfg(windows)]
    pub fn start_private(&mut self) {
        self.private = !self.locked;
    }
    fn settings(&mut self, ui: &mut Ui) {
        #[cfg(windows)]
        self.updates.settings(ui);
        split(ui, 804., |ui, i| {
            if i == 0 {
                card(ui, |ui| {
                    title(ui, "Savings setup");
                    for (v, l) in self.config.iter_mut().zip(dialog::AMOUNTS) {
                        field(ui, l, v)
                    }
                    ui.add_space(4.);
                    if action(ui, "Save amounts") {
                        self.save_amounts(self.config.clone())
                    }
                });
                return;
            }
            card(ui, |ui| {
                title(ui, "Startup and access");
                #[cfg(windows)]
                {
                    let on = crate::install::enabled();
                    if switch(ui, "Open when I sign in to Windows", on) {
                        self.msg = match crate::install::change(!on) {
                            Ok(()) => "Startup preference saved".into(),
                            Err(e) => e.to_string(),
                        };
                    }
                }
                ui.separator();
                caption(
                    ui,
                    "A PIN or Windows Hello locks the app. Files and exports remain unencrypted.",
                );
                input(ui, "New PIN", &mut self.pin, "6–12 digits");
                ui.horizontal_wrapped(|ui| {
                    if action(ui, "Set PIN") {
                        if (6..=12).contains(&self.pin.len())
                            && self.pin.bytes().all(|v| v.is_ascii_digit())
                        {
                            let mut b = self.b.clone();
                            let salt = SaltString::generate(&mut rand_core::OsRng);
                            if let Ok(hash) =
                                Argon2::default().hash_password(self.pin.as_bytes(), &salt)
                            {
                                b.pin = hash.to_string();
                                self.commit(b);
                                self.pin.clear();
                            }
                        } else {
                            self.msg = "Choose 6–12 digits".into()
                        }
                    }
                });
                if !self.b.pin.is_empty() {
                    if switch(ui, "Unlock with Windows Hello", self.b.hello) {
                        let mut b = self.b.clone();
                        b.hello = !b.hello;
                        self.commit(b);
                    }
                    if secondary(ui, "Remove screen PIN") {
                        let mut b = self.b.clone();
                        b.pin.clear();
                        b.hello = false;
                        self.commit(b);
                    }
                }
            });
        });
        card(ui, |ui| {
            title(ui, "Local data and recovery");

            ui.label(self.dir.display().to_string());
            muted(ui,"The last 100 revisions are stored in History. Copy backups to a separate drive for protection against disk loss.");
            ui.horizontal(|ui| {
                if secondary(ui, "Open data folder") {
                    open_dir(&self.dir)
                }
                if action(ui, "Export backup") {
                    let folder = self.dir.join("Backups");
                    let _ = fs::create_dir_all(&folder);
                    self.msg = match fs::copy(
                        self.dir.join("Finance.json"),
                        folder.join(
                            chrono::Local::now()
                                .format("%Y%m%d-%H%M%S.json")
                                .to_string(),
                        ),
                    ) {
                        Ok(_) => {
                            open_dir(&folder);
                            "Backup saved".into()
                        }
                        Err(e) => e.to_string(),
                    }
                }
            });
            muted(ui,"Import a trusted website backup or restore a saved revision. Paste its full path below or drop a JSON file here.");
            input(
                ui,
                "Backup file",
                &mut self.path,
                "Drop your JSON file here",
            );
            if secondary(ui, "Review backup") {
                self.restore = None;
                match fs::read_to_string(self.path.trim().trim_matches('"'))
                    .map_err(|e| e.to_string())
                    .and_then(|s| Book::import(&s))
                {
                    Ok(mut b) => {
                        b.pin = self.b.pin.clone();
                        b.hello = self.b.hello;
                        self.restore = Some(b);
                        self.msg.clear()
                    }
                    Err(e) => self.msg = e,
                }
            }
            if let Some(b) = self.restore.clone() {
                ui.label(format!("{} entries. Replace current data?", b.rows.len()));
                if action(ui, "Restore and replace") {
                    self.commit(b);
                }
                if secondary(ui, "Cancel restore") {
                    self.restore = None
                }
            }
        });
    }
    fn view(&mut self, ctx: &Context) {
        design::style(ctx);
        if self.broken {
            self.all_entries = false;
            self.page = 11;
            self.draft = None;
            self.setup = None;
        }
        if self.locked {
            CentralPanel::default().show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space((ui.available_height() * 0.5 - 135.).max(12.));
                    ui.set_max_width(336.);
                    let (r, _) = ui.allocate_exact_size(vec2(46., 46.), Sense::hover());
                    ui.painter()
                        .circle_filled(r.center(), 22., accent(ui).gamma_multiply(0.12));
                    design::glyph(ui, 14, r.center(), accent(ui));
                    title(ui, "Unlock My Finance");
                    let field = ui.add(
                        TextEdit::singleline(&mut self.pin)
                            .password(true)
                            .margin(Margin::symmetric(14, 11))
                            .desired_width(270.)
                            .hint_text("PIN"),
                    );
                    if action(ui, "Unlock")
                        || field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        self.locked = !valid(&self.pin, &self.b.pin);
                        self.pin.clear();
                        self.msg = if self.locked {
                            "Incorrect PIN".into()
                        } else {
                            String::new()
                        };
                    }
                    if self.b.hello && secondary(ui, "Windows Hello") {
                        self.locked = !hello(self.hwnd);
                        self.msg = if self.locked {
                            "Verification unavailable or cancelled. Use your PIN.".into()
                        } else {
                            String::new()
                        };
                    }
                    ui.label(&self.msg);
                });
            });
            return;
        }
        self.rail(ctx);
        let pad = ((ctx.screen_rect().width() - 780.) * 0.085).clamp(14., 65.) as i8;
        CentralPanel::default()
            .frame(
                Frame::central_panel(&ctx.style()).inner_margin(Margin::symmetric(
                    pad,
                    if ctx.screen_rect().height() < 720. {
                        10
                    } else {
                        20
                    },
                )),
            )
            .show(ctx, |ui| {
                self.header(ui);
                if self.private {
                    ui.centered_and_justified(|ui| ui.label("Figures hidden"));
                    return;
                }
                if !self.dialog_open() && !self.msg.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&self.msg).color(accent(ui)));
                        if link(ui, "Dismiss") {
                            self.msg.clear();
                        }
                    });
                }
                #[cfg(windows)]
                if !self.dialog_open()
                    && self.restore.is_none()
                    && !self.broken
                    && !self.all_entries
                {
                    self.salary_notice(ui);
                }
                let _page_output = ScrollArea::vertical()
                    .id_salt(("page", self.page, self.all_entries))
                    .enable_scrolling(!self.dialog_open())
                    .show(ui, |ui| {
                        ui.set_width((ui.available_width() - 10.).max(1.));
                        ui.spacing_mut().item_spacing = vec2(18., 18.);
                        if self.all_entries {
                            self.entry_list(ui);
                            return;
                        }
                        match self.page {
                            0 => self.dashboard(ui),
                            7 => self.calendar(ui),
                            8 => self.analytics(ui),
                            9 => self.simulator(ui),
                            10 => self.reports(ui),
                            11 => {
                                if let Some(path) = ctx.input(|i| {
                                    i.raw.dropped_files.first().and_then(|f| f.path.clone())
                                }) {
                                    self.path = path.display().to_string()
                                }
                                self.settings(ui)
                            }
                            _ => self.records(ui),
                        }
                    });
                #[cfg(test)]
                assert!(
                    _page_output.content_size.x <= _page_output.inner_rect.width() + 1.,
                    "Horizontal overflow on {} at {:?}, content {:?} vs available {:?}",
                    NAV[self.page],
                    ctx.screen_rect(),
                    _page_output.content_size,
                    _page_output.inner_rect
                );
            });
        if !self.private && !self.locked {
            self.show_dialog(ctx);
            self.save_notice(ctx);
        }
    }
}
#[cfg(windows)]
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, f: &mut eframe::Frame) {
        // An app left open overnight must refresh on payday and at month close.
        ctx.request_repaint_after(std::time::Duration::from_secs(60));
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        if let Ok(h) = f.window_handle() {
            if let RawWindowHandle::Win32(w) = h.as_raw() {
                self.hwnd = w.hwnd.get();
            }
        }
        self.view(ctx);
        if !self.locked && !self.private && !self.dialog_open() && self.restore.is_none() {
            self.updates.show(ctx);
        }
    }
}
#[cfg(windows)]
fn hello(hwnd: isize) -> bool {
    use windows::{
        core::*,
        Foundation::IAsyncOperation,
        Security::Credentials::UI::*,
        Win32::{Foundation::HWND, System::WinRT::*},
    };
    let check = || -> windows::core::Result<bool> {
        let factory = factory::<UserConsentVerifier, IUserConsentVerifierInterop>()?;
        let op: IAsyncOperation<UserConsentVerificationResult> = unsafe {
            factory.RequestVerificationForWindowAsync(
                HWND(hwnd as *mut _),
                &HSTRING::from("Unlock My Finance"),
            )?
        };
        Ok(op.get()? == UserConsentVerificationResult::Verified)
    };
    check().unwrap_or(false)
}
#[cfg(not(windows))]
fn hello(_: isize) -> bool {
    false
}
#[cfg(test)]
#[test]
fn render_screens() {
    let ctx = Context::default();
    design::fonts(&ctx);
    let mut app = App::new(std::env::temp_dir().join("finance-test-empty-window"));
    for t in TYPES.iter().flat_map(|a| a.iter()) {
        app.b.rows.push(Item {
            kind: t.to_string(),
            amount: 60000,
            extra: 3000,
            start: now(),
            day: 2,
            name: "Sample".into(),
            ..Default::default()
        });
    }
    for (w, h) in [
        (620., 420.),
        (860., 590.),
        (1024., 576.),
        (990., 600.),
        (1160., 780.),
        (1534., 934.),
        (1366., 768.),
        (1920., 1080.),
    ] {
        app.page = 0;
        app.quick_start();
        let e = app.draft.as_mut().unwrap();
        e.item.name = "Clothing".into();
        e.item.note = "Dresses".into();
        e.fields[0] = "10k".into();
        for _ in 0..3 {
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
                    ..Default::default()
                },
                |ctx| app.view(ctx),
            );
        }
        app.draft = None;
        app.opened_at = None;
        for i in 0..NAV.len() {
            app.page = i;
            if i == 0 || !TYPES[i].is_empty() {
                app.all_entries = true;
                let _ = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
                        ..Default::default()
                    },
                    |ctx| app.view(ctx),
                );
                app.all_entries = false;
            }
            let out = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
                    ..Default::default()
                },
                |ctx| app.view(ctx),
            );
            assert!(!out.shapes.is_empty());
            for kind in TYPES[i] {
                app.add_item(kind);
                // Include the first visible frame after the modal sizing pass.
                for _ in 0..3 {
                    let _ = ctx.run(
                        RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
                            ..Default::default()
                        },
                        |ctx| app.view(ctx),
                    );
                }
                assert!(app.dialog_open());
                app.draft = None;
                app.opened_at = None;
            }
        }
    }
}

#[test]
fn edit_income_with_month_picker() {
    let dir = std::env::temp_dir().join(format!("finance-ui-test-{}", std::process::id()));
    let mut app = App::new(dir.clone());
    app.page = 1;
    app.m = parse("2026-12").unwrap();
    let ctx = Context::default();
    design::fonts(&ctx);
    let frame = |app: &mut App, events: Vec<Event>| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1366., 768.))),
                events,
                ..Default::default()
            },
            |ctx| app.view(ctx),
        )
    };
    let click = |app: &mut App, text: &str| {
        frame(app, vec![]);
        let result = frame(app, vec![]);
        let pos = result
            .shapes
            .iter()
            .rev()
            .find_map(|shape| match &shape.shape {
                Shape::Text(t) if t.galley.text() == text => Some(t.pos + t.galley.size() / 2.),
                _ => None,
            })
            .unwrap_or_else(|| panic!("Control missing: {text}"));
        frame(app, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::default(),
                }],
            );
        }
    };
    click(&mut app, "Add income");
    click(&mut app, "Save entry");
    assert!(app.dialog_open());
    assert_eq!(app.msg, "Enter a name");
    let edit = app.draft.as_mut().unwrap();
    edit.item.name = "Example".into();
    edit.fields[0] = "12000".into();
    click(&mut app, "Monthly");
    click(&mut app, "December 2026");
    click(&mut app, "Feb");
    assert_eq!(app.draft.as_ref().unwrap().fields[4], "2026-02");
    click(&mut app, "Save entry");
    assert!(app.draft.is_none());
    let mut app = App::new(dir.clone());
    assert_eq!(app.b.totals(parse("2026-12").unwrap()).income, 1200000);
    app.m = parse("2026-12").unwrap();
    app.page = 1;
    click(&mut app, "Edit");
    click(&mut app, "Cancel");
    click(&mut app, "Remove");
    click(&mut app, "Skip this month only");
    assert_eq!(app.b.totals(app.m).income, 0);
    // A skipped payday leaves the next scheduled occurrence intact, but
    // it is counted only when that date arrives.
    assert_eq!(app.b.totals_at(app.m + 1, date(app.m + 2)).income, 1200000);
    app.page = 0;
    for (text, kind) in [
        ("Set budget", "Budget"),
        ("Add goal", "Goal"),
        ("Add bill", "Bill"),
    ] {
        click(&mut app, text);
        assert_eq!(
            app.draft.as_ref().map(|e| e.item.kind.as_str()),
            Some(kind),
            "Overview control {text}"
        );
        click(&mut app, "×");
        assert_eq!(app.page, 0);
        assert!(!app.dialog_open());
    }
    click(&mut app, "Set savings target");
    assert!(app.setup.is_some());
    click(&mut app, "Cancel");
    assert!(app.setup.is_none());
    click(&mut app, "+ Quick Spend");
    click(&mut app, "Dresses, or type “Spent 10k on dresses”");
    frame(&mut app, vec![Event::Text("Spent 10k on dresses".into())]);
    let q = app.draft.as_ref().unwrap();
    assert_eq!(q.fields[0], "10000");
    assert_eq!(q.item.name, "Clothing");
    click(&mut app, "Save expense");
    assert_eq!(app.page, 0);
    assert!(!app.dialog_open());
    let saved = App::new(dir.clone());
    assert_eq!(saved.b.unexpected(app.m), 1000000);
    assert_eq!(saved.b.totals(app.m).spent, 1000000);
    app.page = 2;
    click(&mut app, "Edit");
    app.draft.as_mut().unwrap().fields[0] = "3k".into();
    click(&mut app, "Save expense");
    assert_eq!(app.b.unexpected(app.m), 300000);
    click(&mut app, "Remove");
    click(&mut app, "Remove entire entry including past months");
    assert_eq!(app.b.unexpected(app.m), 0);
    // Isolate the emergency case from the recurring income accumulated above.
    app.b = Book {
        opening: 1200000,
        ..Book::default()
    };
    app.b.rows.push(Item {
        kind: "Emergency".into(),
        name: "Buffer".into(),
        amount: 1500000,
        extra: 1200000,
        start: app.m,
        ..Default::default()
    });
    app.page = 0;
    click(&mut app, "+ Quick Spend");
    click(&mut app, "Dresses, or type “Spent 10k on dresses”");
    frame(&mut app, vec![Event::Text("Dresses 10k".into())]);
    assert!(!app.draft.as_ref().unwrap().approved);
    click(&mut app, "Use ₹10,000 from the emergency fund");
    assert!(app.draft.as_ref().unwrap().approved);
    click(&mut app, "Save expense");
    assert_eq!(app.b.fund(app.m), 200000);
    assert_eq!(app.b.balance(app.m), 200000);
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(test)]
#[test]
fn modal_preserves_scroll_and_blocks_background() {
    let ctx = Context::default();
    design::fonts(&ctx);
    let mut app = App::new(std::env::temp_dir().join("my-finance-scroll-test"));
    app.page = 2;
    app.m = parse("2026-12").unwrap();
    for i in 0..22 {
        app.b.rows.push(Item {
            kind: "Expense".into(),
            name: format!("Expense {i}"),
            start: app.m,
            amount: 12000,
            day: 1,
            ..Default::default()
        });
    }
    let frame = |app: &mut App, events: Vec<Event>| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1024., 576.))),
                events,
                ..Default::default()
            },
            |ctx| app.view(ctx),
        )
    };
    let scroll = |pos| {
        vec![
            Event::PointerMoved(pos),
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0., -284.),
                modifiers: Modifiers::default(),
            },
        ]
    };
    let get_y = |out: &FullOutput| {
        out.shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == "Expense 3" => Some(t.pos.y),
                _ => None,
            })
            .expect("background list")
    };
    frame(&mut app, vec![]);
    frame(&mut app, scroll(pos2(478., 311.)));
    for _ in 0..45 {
        frame(&mut app, vec![]);
    }
    let y = get_y(&frame(&mut app, vec![]));
    assert!(y > 60. && y < 425.);
    app.add_item("Expense");
    for _ in 0..16 {
        frame(&mut app, vec![]);
    }
    let modal = frame(&mut app, scroll(pos2(975., 380.)));
    assert!(modal
        .shapes
        .iter()
        .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="Add expense")));
    assert!((get_y(&modal) - y).abs() < 1.);
    for _ in 0..45 {
        frame(&mut app, vec![]);
    }
    let esc = Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::default(),
    };
    frame(&mut app, vec![esc]);
    assert!(!app.dialog_open());
    let after = frame(&mut app, vec![]);
    assert!((get_y(&after) - y).abs() < 1.);
    app.add_item("Expense");
    for _ in 0..16 {
        frame(&mut app, vec![]);
    }
    let pos = pos2(96., 143.);
    frame(&mut app, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            &mut app,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::default(),
            }],
        );
    }
    assert!(!app.dialog_open());
    assert_eq!(
        (app.page, app.m, app.b.rows.len()),
        (2, parse("2026-12").unwrap(), 22)
    );
}
#[cfg(test)]
#[test]
fn dark_mode_for_older_files() {
    let b = Book::import(r#"{"light":true,"rows":[],"opening":78900}"#).unwrap();
    assert_eq!(b.opening, 78900);
    assert!(serde_json::to_value(&b).unwrap().get("light").is_none());
    let ctx = Context::default();
    ctx.set_theme(Theme::Light);
    design::fonts(&ctx);
    design::style(&ctx);
    assert!(ctx.style().visuals.dark_mode);
}
