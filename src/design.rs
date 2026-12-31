use super::*;
pub fn fonts(ctx: &Context) {
    ctx.set_theme(Theme::Dark);
    let mut f = FontDefinitions::default();
    for (name, bytes, family) in [
        (
            "Inter",
            include_bytes!("../fonts/Inter_400Regular.ttf").as_slice(),
            FontFamily::Proportional,
        ),
        (
            "Bold",
            include_bytes!("../fonts/Inter_700Bold.ttf").as_slice(),
            FontFamily::Name("Bold".into()),
        ),
    ] {
        f.font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        f.families.entry(family).or_default().insert(0, name.into());
    }
    ctx.set_fonts(f)
}
pub fn tone(_: &Ui, n: u8) -> Color32 {
    Color32::from_rgb(n, n, n.saturating_add(2))
}
pub fn ink(_: &Ui) -> Color32 {
    Color32::from_rgb(245, 244, 241)
}
fn text(ui: &Ui, p: Pos2, anchor: Align2, t: impl ToString, size: f32, c: Color32) {
    ui.painter()
        .text(p, anchor, t, FontId::proportional(size), c);
}
fn rule(ui: &Ui, a: Pos2, b: Pos2) {
    ui.painter()
        .line_segment([a, b], Stroke::new(1., tone(ui, 49)));
}
pub fn style(ctx: &Context) {
    let mut s = Visuals::dark();
    let c = |n: u8| Color32::from_rgb(n, n, n.saturating_add(2));
    s.panel_fill = c(16);
    s.window_fill = c(24);
    s.faint_bg_color = c(29);
    s.extreme_bg_color = c(20);
    s.selection.bg_fill = Color32::from_rgb(79, 66, 48);
    s.selection.stroke = Stroke::new(1., c(240));
    for (w, n) in [
        (&mut s.widgets.noninteractive, 26),
        (&mut s.widgets.inactive, 35),
        (&mut s.widgets.hovered, 48),
        (&mut s.widgets.active, 60),
        (&mut s.widgets.open, 45),
    ] {
        w.weak_bg_fill = c(n);
        w.bg_fill = c(n);
        w.bg_stroke = Stroke::new(1., c(n + 20));
        w.fg_stroke = Stroke::new(1.4, c(if n == 26 { 225 } else { 242 }));
        w.corner_radius = 7.into();
    }
    ctx.set_visuals(s);
    ctx.style_mut(|s| {
        s.animation_time = 0.16;
        s.spacing.item_spacing = vec2(10., 9.);
        s.spacing.button_padding = vec2(14., 9.);
        s.spacing.interact_size.y = 32.;
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(15.));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(14.));
    });
}
pub fn glyph(ui: &Ui, i: usize, p: Pos2, color: Color32) {
    let st = Stroke::new(1.45, color);
    let painter = ui.painter();
    let path = |points: &[(i8, i8)]| {
        painter.add(Shape::line(
            points
                .iter()
                .map(|&(x, y)| p + vec2(x as f32, y as f32))
                .collect(),
            st,
        ))
    };
    let ring = |r| painter.circle_stroke(p, r, st);
    let rect = |x: f32, y: f32, w, h| {
        painter.rect_stroke(
            Rect::from_center_size(p + vec2(x, y), vec2(w, h)),
            2.,
            st,
            StrokeKind::Middle,
        )
    };
    match i {
        0 => {
            for x in [-5., 5.] {
                for y in [-5., 5.] {
                    rect(x, y, 6., 6.);
                }
            }
        }
        1 | 2 => {
            let d = if i == 1 { 1 } else { -1 };
            path(&[(0, -1 - 7 * d), (0, -1 + 6 * d)]);
            path(&[(-5, -1 + d), (0, -1 + 6 * d), (5, -1 + d)]);
            path(&[(-8, 5), (-8, 9), (8, 9), (8, 5)]);
        }
        3 => {
            path(&[(-8, -8), (-8, 8), (9, 8)]);
            for (x, y) in [(-4, 0), (1, -6), (6, -3)] {
                path(&[(x, 4), (x, y)]);
            }
        }
        4 => {
            ring(8.5);
            ring(4.5);
            ring(1.);
        }
        5 => {
            rect(0., 0., 14., 18.);
            for y in [-4, 0, 4] {
                path(&[(-4, y), (3, y)]);
            }
        }
        6 => {
            path(&[(-8, -4), (8, -4), (4, -8)]);
            path(&[(8, 4), (-8, 4), (-4, 8)]);
        }
        7 => {
            rect(0., 1., 17., 15.);
            path(&[(-8, -2), (8, -2)]);
            for x in [-4, 4] {
                path(&[(x, -9), (x, -5)]);
            }
        }
        8 => {
            path(&[(-8, 6), (-3, 0), (1, 3), (8, -6)]);
            path(&[(2, -6), (8, -6), (8, 0)]);
        }
        9 => {
            path(&[
                (0, -9),
                (3, -3),
                (9, -2),
                (5, 3),
                (6, 9),
                (0, 6),
                (-6, 9),
                (-5, 3),
                (-9, -2),
                (-3, -3),
                (0, -9),
            ]);
        }
        10 => {
            path(&[(-7, -9), (2, -9), (7, -4), (7, 9), (-7, 9), (-7, -9)]);
            path(&[(2, -9), (2, -4), (7, -4)]);
            path(&[(-3, 0), (3, 0)]);
            path(&[(-3, 4), (3, 4)]);
        }
        11 => {
            ring(3.);
            ring(7.);
            for j in 0..8 {
                let v = Vec2::angled(j as f32 * std::f32::consts::FRAC_PI_4);
                painter.line_segment([p + v * 7., p + v * 9.], st);
            }
        }
        12 => {
            path(&[
                (-9, 0),
                (-5, -4),
                (0, -6),
                (5, -4),
                (9, 0),
                (5, 4),
                (0, 6),
                (-5, 4),
                (-9, 0),
            ]);
            ring(2.7);
        }
        13 => {
            path(&[(-7, 7), (-6, 3), (4, -7), (7, -4), (-3, 6), (-7, 7)]);
        }
        _ => {
            rect(0., 3., 13., 10.);
            path(&[(-4, -2), (-4, -6), (0, -9), (4, -6), (4, -2)]);
        }
    }
}
fn wave(ui: &Ui, r: Rect, phase: f32) {
    let p = ui
        .painter()
        .with_clip_rect(ui.clip_rect().intersect(r.shrink(1.)));
    let w = r.width() * 0.68;
    for i in 0..82 {
        let f = i as f32 / 81.;
        let alpha = (46. + 110. * (f * 5.).sin().powi(2)) as u8;
        let mut pts = Vec::new();
        for j in 0..=200 {
            let t = j as f32 / 200.;
            let y = 0.65 + 0.42 * f - 0.22 * t
                + (0.21 + 0.14 * f) * (t * 7.8 + 1.5 + f * 3.5 + phase).sin()
                - 0.22 * (4. * t - 2. * f).cos();
            let x = r.right() - w + w * t;
            let py = r.top() + r.height() * y;
            let edge = r.right() - x;
            if edge < 17. && py > r.bottom() - 17. + (289. - (17. - edge).powi(2)).sqrt() {
                break;
            }
            pts.push(pos2(x, py));
        }
        let a = (alpha as f32 * 0.72) as u8;
        let c = Color32::from_rgba_unmultiplied(224, 203, 166, a);
        p.add(Shape::line(pts, Stroke::new(0.74, c)));
    }
    let mut mesh = Mesh::default();
    for (f, opacity) in [(0.30, 1.), (0.46, 1.), (0.59, 0.68), (0.79, 0.)] {
        let x = r.left() + r.width() * f;
        let c = tone(ui, 27).gamma_multiply(opacity);
        mesh.colored_vertex(pos2(x, r.top()), c);
        mesh.colored_vertex(pos2(x, r.bottom()), c);
    }
    for j in [0, 2, 4] {
        mesh.add_triangle(j, j + 1, j + 2);
        mesh.add_triangle(j + 1, j + 3, j + 2);
    }
    p.add(mesh);
}
pub fn hero(ui: &mut Ui, caption: &str, amount: String, compact: bool, phase: f32) -> Rect {
    let (r, _) = ui.allocate_exact_size(
        vec2(
            ui.available_width(),
            if compact {
                if ui.ctx().screen_rect().height() < 700. {
                    106.
                } else {
                    139.
                }
            } else {
                (ui.ctx().screen_rect().height() * 0.34 - 17.).clamp(158., 250.)
            },
        ),
        Sense::hover(),
    );
    ui.painter().rect(
        r,
        17.,
        tone(ui, 27),
        Stroke::new(1., tone(ui, 56)),
        StrokeKind::Inside,
    );
    wave(ui, r, phase);
    let x = r.left() + r.width() * 0.044;
    text(
        ui,
        pos2(x, r.top() + if compact { 26. } else { r.height() * 0.165 }),
        Align2::LEFT_CENTER,
        caption,
        16.,
        tone(ui, 202),
    );
    let size = (r.width() * 0.52 / (amount.chars().count() as f32 * 0.61)).min(if compact {
        47.
    } else {
        r.height() * 0.28
    });
    text(
        ui,
        pos2(
            x,
            r.center().y + if compact { 15. } else { -r.height() * 0.035 },
        ),
        Align2::LEFT_CENTER,
        amount,
        size,
        ink(ui),
    );
    r
}
impl App {
    pub fn rail(&mut self, ctx: &Context) {
        let narrow = ctx.screen_rect().width() < 990.;
        let width = if narrow {
            68.
        } else if ctx.screen_rect().width() > 1120. {
            225.
        } else {
            195.
        };
        SidePanel::left("navigation")
            .exact_width(width)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(Color32::from_rgb(20, 20, 22))
                    .inner_margin(if narrow { 10. } else { 15. })
                    .stroke(Stroke::new(1., Color32::from_gray(47))),
            )
            .show(ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(
                    vec2(
                        ui.available_width(),
                        if ctx.screen_rect().height() < 510. {
                            39.
                        } else {
                            61.
                        },
                    ),
                    Sense::hover(),
                );
                let p = r.left_center() + vec2(9., 13.);
                for i in 0..3 {
                    let a = p + vec2(9. * i as f32, 0.);
                    let b = a + vec2(5. + i as f32 * 2., -13. - i as f32 * 7.);
                    ui.painter()
                        .line_segment([a, b], Stroke::new(5.5, accent(ui)));
                }
                if !narrow {
                    ui.painter().text(
                        r.left_center() + vec2(51., 0.),
                        Align2::LEFT_CENTER,
                        "My Finance",
                        FontId::new(19., FontFamily::Name("Bold".into())),
                        ink(ui),
                    );
                }
                ui.add_space(7.);
                ScrollArea::vertical()
                    .enable_scrolling(!self.dialog_open())
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 3.;
                        let h = ((ui.available_height() - 46.) / 12.).clamp(23., 46.);
                        for (i, s) in NAV.iter().enumerate() {
                            if i == 11 {
                                ui.add_space((ui.available_height() - h - 4.).max(6.));
                            }
                            let (r, res) = ui
                                .allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
                            let res = res.on_hover_cursor(CursorIcon::PointingHand);
                            let active = self.page == i;
                            let c = if active {
                                accent(ui)
                            } else if res.hovered() {
                                ink(ui)
                            } else {
                                tone(ui, 173)
                            };
                            if active || res.hovered() {
                                ui.painter().rect_filled(
                                    r,
                                    8.,
                                    tone(ui, if active { 41 } else { 32 }),
                                );
                            }
                            glyph(
                                ui,
                                i,
                                if narrow {
                                    r.center()
                                } else {
                                    r.left_center() + vec2(21., 0.)
                                },
                                c,
                            );
                            if !narrow {
                                text(
                                    ui,
                                    r.left_center() + vec2(42., 0.),
                                    Align2::LEFT_CENTER,
                                    s,
                                    if width > 200. { 14.5 } else { 13. },
                                    c,
                                );
                            } else {
                                res.clone().on_hover_text(*s);
                            }
                            if res.clicked() {
                                self.page = i;
                                self.all_entries = false;
                                self.entry_search.clear();
                                self.draft = None;
                                self.msg.clear();
                                self.pin.clear();
                            }
                        }
                    });
            });
    }
    pub fn header(&mut self, ui: &mut Ui) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.), Sense::hover());
        let switch = self.page == 0 || !TYPES[self.page].is_empty();
        let inline = switch && r.width() >= 690.;
        let show_month = self.page != 11 && !self.all_entries;
        let controls = if show_month { 311. } else { 92. };
        fit(
            ui,
            r.left_center(),
            Align2::LEFT_CENTER,
            NAV[self.page],
            r.width() - controls - if inline { 132. } else { 0. },
            if r.width() < 620. { 20. } else { 27. },
            ink(ui),
        );
        let mut edge = r.right();
        if show_month {
            let d = Rect::from_center_size(pos2(edge - 107., r.center().y), vec2(214., 40.));
            ui.painter()
                .rect_stroke(d, 9., Stroke::new(1., tone(ui, 50)), StrokeKind::Inside);
            for i in [-1, 0, 1] {
                let p = d.center() + vec2(i as f32 * 88., 0.);
                let boxr = Rect::from_center_size(p, vec2(if i == 0 { 138. } else { 34. }, 36.));
                let res = ui
                    .interact(boxr, ui.id().with(("month", i)), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                text(
                    ui,
                    p,
                    Align2::CENTER_CENTER,
                    if i == 0 {
                        label(self.m)
                    } else if i < 0 {
                        "‹".into()
                    } else {
                        "›".into()
                    },
                    if i == 0 { 14. } else { 23. },
                    if res.hovered() { accent(ui) } else { ink(ui) },
                );
                if res.clicked() {
                    self.m = if i == 0 {
                        now()
                    } else {
                        (self.m + i).clamp(22800, 26411)
                    }
                }
            }
            edge -= 228.;
        }
        for i in [12, 14] {
            if i == 14 && self.b.pin.is_empty() {
                continue;
            }
            let p = pos2(edge - 17., r.center().y);
            let res = ui
                .interact(
                    Rect::from_center_size(p, Vec2::splat(34.)),
                    ui.id().with(i),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(if i == 14 {
                    "Lock"
                } else if self.private {
                    "Show figures"
                } else {
                    "Hide figures"
                });
            glyph(
                ui,
                i,
                p,
                if res.hovered() {
                    accent(ui)
                } else {
                    tone(ui, 172)
                },
            );
            if res.clicked() {
                if i == 12 {
                    self.private = !self.private
                } else {
                    self.locked = true;
                    self.pin.clear();
                    self.msg.clear();
                }
            }
            edge -= 42.;
        }
        if switch && !self.private {
            let name = if self.all_entries {
                "This month"
            } else {
                "All entries"
            };
            let button = Button::new(RichText::new(name).color(accent(ui)).size(14.))
                .fill(tone(ui, 34))
                .stroke(Stroke::new(1.0_f32, tone(ui, 57)))
                .corner_radius(8.);
            let response = if inline {
                let rect = Rect::from_center_size(
                    pos2(r.right() - controls - 66., r.center().y),
                    vec2(116., 38.),
                );
                ui.put(rect, button)
            } else {
                ui.add_sized([ui.available_width(), 34.], button)
            };
            if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.all_entries = !self.all_entries;
                self.entry_search.clear();
            }
        }
        ui.add_space(if ui.ctx().screen_rect().height() < 720. {
            1.
        } else {
            12.
        });
    }
    pub fn dashboard(&mut self, ui: &mut Ui) {
        let h = ui.ctx().screen_rect().height();
        let compact = ui.clip_rect().height() < 660.;
        ui.spacing_mut().item_spacing.y = if compact { 5. } else { 10. };
        let t = self.b.totals(self.m);
        let bal = self.b.balance(self.m);
        let free = self.b.available(self.m);
        let gold = accent(ui);
        let r = hero(ui, "Total savings", self.cash(bal), false, 0.);
        let x = r.left() + r.width() * 0.044;
        let pen = pos2(x + 120., r.top() + r.height() * 0.165);
        glyph(ui, 13, pen, tone(ui, 180));
        if ui
            .interact(
                Rect::from_center_size(pen, Vec2::splat(32.)),
                ui.id().with("pencil"),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Edit savings")
            .clicked()
        {
            self.start_setup()
        }
        let base = pos2(x, r.bottom() - r.height() * 0.19);
        if self.b.target > 0 {
            fit(
                ui,
                base,
                Align2::LEFT_CENTER,
                &format!(
                    "{} target     ·     {}",
                    self.cash(self.b.target),
                    percent(bal, self.b.target)
                ),
                r.width() * 0.54,
                14.,
                gold,
            );
            let bar =
                Rect::from_min_size(base + vec2(0., 18.), vec2((r.width() * 0.35).min(320.), 4.));
            ui.painter().rect_filled(bar, 2., tone(ui, 61));
            ui.painter().rect_filled(
                Rect::from_min_size(
                    bar.min,
                    vec2(
                        bar.width() * (bal as f32 / self.b.target as f32).clamp(0., 1.),
                        4.,
                    ),
                ),
                2.,
                gold,
            );
        } else {
            let b = Rect::from_min_size(base - vec2(0., 18.), vec2(160., 36.));
            let res = ui
                .interact(b, ui.id().with("target"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            ui.painter().rect(
                b,
                8.,
                gold.gamma_multiply(if res.hovered() { 0.15 } else { 0.05 }),
                Stroke::new(1., gold.gamma_multiply(0.45)),
                StrokeKind::Inside,
            );
            text(
                ui,
                b.center(),
                Align2::CENTER_CENTER,
                "Set savings target",
                14.,
                gold,
            );
            if res.clicked() {
                self.start_setup();
            }
        }
        let sh = if compact { 68. } else { 98. };
        ui.add_space(if compact { 8. } else { 17. });
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), sh), Sense::hover());
        for (i, (title, value, page)) in [
            ("Income", t.income, 1),
            ("Expenses", t.spent, 2),
            ("Monthly savings", t.saved(), 8),
        ]
        .iter()
        .enumerate()
        {
            let w = r.width() / 3.;
            let x = r.left() + w * i as f32;
            let pad = if i == 0 { 0. } else { w * 0.11 };
            if i != 0 {
                rule(ui, pos2(x, r.top() + 9.), pos2(x, r.bottom() - 9.))
            }
            let res = ui
                .interact(
                    Rect::from_min_size(pos2(x, r.top()), vec2(w, sh)),
                    ui.id().with(("stat", i)),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            let gap = if i == 2 { 0. } else { w * 0.11 };
            let available = w - pad - gap;
            let side = if i == 2 {
                if w > 218. {
                    percent(t.saved() - t.deposits, t.funds())
                } else {
                    String::new()
                }
            } else {
                "Add".into()
            };
            let n = if side.is_empty() {
                0.
            } else if i == 2 {
                available * 0.34
            } else {
                40.
            };
            fit(
                ui,
                pos2(x + pad, r.top() + sh * 0.20),
                Align2::LEFT_CENTER,
                title,
                available - n,
                15.,
                tone(ui, 170),
            );
            if n > 0. {
                fit(
                    ui,
                    pos2(x + w - gap, r.top() + sh * 0.20),
                    Align2::RIGHT_CENTER,
                    &side,
                    n - 6.,
                    13.,
                    gold,
                );
            }
            let n = self.cash(*value);
            let size = (0.79 * w / (n.chars().count() as f32 * 0.62)).min(sh * 0.39);
            text(
                ui,
                pos2(x + pad, r.top() + sh * 0.68),
                Align2::LEFT_CENTER,
                n,
                size,
                if res.hovered() { gold } else { ink(ui) },
            );
            if res.clicked() {
                if i < 2
                    && res
                        .interact_pointer_pos()
                        .is_some_and(|pos| pos.x > x + w - gap - 48. && pos.y < r.top() + sh * 0.45)
                {
                    self.add_item(TYPES[*page][0]);
                } else {
                    self.page = *page;
                }
            }
        }
        ui.add_space(if compact { 0. } else { 8. });
        if header_line(ui, "Monthly plan", "+ Quick Spend") {
            self.quick_start();
        }
        if t.carried_in > 0 {
            caption(
                ui,
                format!(
                    "{} from {} funds this month.",
                    money(t.carried_in),
                    label(self.m - 1)
                ),
            );
        }
        if t.held_for_next > 0 {
            caption(
                ui,
                format!(
                    "{} of this month’s income is set aside for {}.",
                    money(t.held_for_next),
                    label(self.m + 1)
                ),
            );
        }
        ui.add_space(4.);
        let has_goals = self.b.rows.iter().any(|r| r.target() && r.active(self.m));
        for (i, title, amount, cta) in [
            (
                9,
                if free >= 0 {
                    "Available to spend"
                } else {
                    "Shortfall"
                },
                self.cash(free.abs()),
                if self.m >= now() {
                    let d = if self.m == now() {
                        days(self.m) - day() + 1
                    } else {
                        days(self.m)
                    };
                    format!("{} / day", self.cash(free.max(0) / d as i64))
                } else {
                    "Simulate".into()
                },
            ),
            (
                3,
                "Budget",
                if t.budget > 0 {
                    format!(
                        "{} {}",
                        self.cash((t.budget - t.spent).abs()),
                        if t.spent > t.budget { "over" } else { "left" }
                    )
                } else {
                    String::new()
                },
                if t.budget > 0 {
                    "View budget"
                } else {
                    "Set budget"
                }
                .into(),
            ),
            (
                4,
                "Savings goals",
                {
                    let n = self
                        .b
                        .rows
                        .iter()
                        .filter(|r| r.target() && r.active(self.m))
                        .map(|r| r.extra)
                        .sum::<i64>();
                    if n > 0 {
                        format!("{} allocated", self.cash(n))
                    } else {
                        String::new()
                    }
                },
                if has_goals { "View goals" } else { "Add goal" }.into(),
            ),
            (
                5,
                "Upcoming payments",
                if t.due > 0 {
                    self.cash(t.due)
                } else {
                    String::new()
                },
                if t.due > 0 { "View bills" } else { "Add bill" }.into(),
            ),
        ] {
            let (r, res) = ui.allocate_exact_size(
                vec2(ui.available_width(), (h * 0.091 - 20.).clamp(30., 56.)),
                Sense::click(),
            );
            let res = res.on_hover_cursor(CursorIcon::PointingHand);
            rule(ui, r.left_top(), r.right_top());
            let p = r.left_center() + vec2(0., 4.);
            glyph(
                ui,
                if i == 5 { 7 } else { i },
                p + vec2(13., 0.),
                tone(ui, 170),
            );
            fit(
                ui,
                p + vec2(42., 0.),
                Align2::LEFT_CENTER,
                title,
                r.width() * 0.39 - 48.,
                15.,
                if res.hovered() { gold } else { ink(ui) },
            );
            fit(
                ui,
                p + vec2(r.width() * 0.53, 0.),
                Align2::CENTER_CENTER,
                &amount,
                r.width() * 0.28,
                16.,
                ink(ui),
            );
            fit(
                ui,
                p + vec2(r.width() - 3., 0.),
                Align2::RIGHT_CENTER,
                &cta,
                r.width() * 0.30,
                14.,
                gold,
            );
            if res.clicked() {
                match i {
                    3 if t.budget == 0 => self.add_item("Budget"),
                    4 if !has_goals => self.add_item("Goal"),
                    5 if t.due == 0 => self.add_item("Bill"),
                    _ => self.page = i,
                }
            }
            if i == 9 {
                res.on_hover_text(format!("This month’s funds ({}) less expenses, unpaid bills ({}) and the savings reserve ({}).", self.cash(t.funds()),self.cash(t.due),self.cash(self.b.reserve_left(self.m))));
            }
        }
    }
}
