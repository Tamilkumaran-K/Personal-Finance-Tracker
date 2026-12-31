use super::*;
const PALETTE: [[u8; 3]; 7] = [
    [218, 190, 144],
    [137, 165, 190],
    [153, 193, 173],
    [184, 152, 180],
    [203, 153, 132],
    [155, 155, 175],
    [162, 163, 145],
];
pub fn color(_: &Ui, i: usize) -> Color32 {
    let [r, g, b] = PALETTE[i % 7];
    Color32::from_rgb(r, g, b)
}
fn txt(ui: &Ui, p: Pos2, a: Align2, s: impl ToString, n: f32) {
    ui.painter()
        .text(p, a, s, FontId::proportional(n), ui.visuals().text_color());
}
fn short(v: i64) -> String {
    let a = v as f64 / 100.;
    if a.abs() >= 1e7 {
        format!("{:.1}Cr", a / 1e7)
    } else if a.abs() >= 1e5 {
        format!("{:.1}L", a / 1e5)
    } else if a.abs() >= 1000. {
        format!("{:.1}k", a / 1e3)
    } else {
        format!("{:.0}", a)
    }
}
fn panel(ui: &mut Ui, title_text: &str, h: f32, body: impl FnOnce(&mut Ui)) {
    card(ui, |ui| {
        ui.set_min_height(h);
        title(ui, title_text);
        body(ui);
    });
}
impl App {
    fn plot(&self, ui: &mut Ui, line: bool, height: f32) {
        let values: Vec<_> = (self.m - 5..=self.m)
            .map(|m| {
                let t = self.b.totals(m);
                [t.income, t.spent, t.saved(), self.b.balance(m)]
            })
            .collect();
        let mut hi = 0i64;
        let mut lo = if line { i64::MAX } else { 0 };
        for v in &values {
            for &x in if line { &v[3..] } else { &v[..3] } {
                hi = hi.max(x);
                lo = lo.min(x);
            }
        }
        if hi == lo {
            lo = 0.min(lo);
            hi = hi.max(400)
        }
        let (r, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let p = ui.painter();
        let area = Rect::from_min_max(r.min + vec2(56., 12.), r.max - vec2(3., 27.));
        let step = area.width() / 6.;
        let y = |n: i64| area.bottom() - area.height() * (n - lo) as f32 / (hi - lo) as f32;
        let grid = ui.visuals().widgets.noninteractive.bg_stroke;
        for j in 0..=4 {
            let v = lo + (hi - lo) * j / 4;
            let yy = y(v);
            p.line_segment([pos2(area.left(), yy), pos2(area.right(), yy)], grid);
            txt(
                ui,
                pos2(area.left() - 6., yy),
                Align2::RIGHT_CENTER,
                short(v),
                12.,
            );
        }
        if lo < 0 {
            p.line_segment(
                [pos2(area.left(), y(0)), pos2(area.right(), y(0))],
                Stroke::new(1., Color32::GRAY),
            );
        }
        let mut prev = None;
        for (i, v) in values.iter().enumerate() {
            let x = area.left() + step * (i as f32 + 0.5);
            let m = self.m - 5 + i as i32;
            txt(
                ui,
                pos2(x, r.bottom() - 10.),
                Align2::CENTER_CENTER,
                date(m).format("%b"),
                12.,
            );
            let active = response
                .hover_pos()
                .is_some_and(|pos| (pos.x - x).abs() < step / 2.);
            if active {
                p.rect_filled(
                    Rect::from_center_size(pos2(x, area.center().y), vec2(step, area.height())),
                    5.,
                    accent(ui).gamma_multiply(0.1),
                );
                response.clone().on_hover_text(if line {
                    format!("{}   {}", label(m), self.cash(v[3]))
                } else {
                    format!(
                        "{}\nIncome   {}\nExpenses   {}\nSavings   {}",
                        label(m),
                        self.cash(v[0]),
                        self.cash(v[1]),
                        self.cash(v[2])
                    )
                });
            }
            if line {
                let pt = pos2(x, y(v[3]));
                if let Some(last) = prev {
                    p.line_segment([last, pt], Stroke::new(2.5, accent(ui)));
                }
                p.circle_filled(pt, if active { 5.5 } else { 3.8 }, accent(ui));
                prev = Some(pt);
            } else {
                let w = (step * 0.22).min(20.);
                for j in 0..3 {
                    let xx = x + (j as f32 - 1.) * (w + 2.);
                    if v[j] != 0 {
                        p.rect_filled(
                            Rect::from_two_pos(pos2(xx - w / 2., y(0)), pos2(xx + w / 2., y(v[j]))),
                            2.,
                            color(ui, j),
                        );
                    }
                }
            }
        }
        ui.spacing_mut().interact_size.y = 20.;
        if line {
            muted(
                ui,
                format!("Closing balance    {}", self.cash(values[5][3])),
            )
        } else {
            ui.horizontal_wrapped(|ui| {
                for (i, k) in ["Income", "Expenses", "Savings"].iter().enumerate() {
                    ui.label(
                        RichText::new(format!("●  {k}"))
                            .size(13.)
                            .color(color(ui, i)),
                    );
                }
            });
        }
    }
    pub fn ring(&self, ui: &mut Ui, income: bool) {
        let mut map = std::collections::BTreeMap::new();
        for r in self.b.rows.iter().filter(|r| {
            r.posted(self.m)
                && if income {
                    r.kind == "Income"
                } else {
                    r.out(self.m) > 0
                }
        }) {
            *map.entry(r.name.clone()).or_insert(0i64) +=
                if income { r.amount } else { r.out(self.m) }
        }
        let mut cats: Vec<_> = map.into_iter().filter(|(_, amount)| *amount > 0).collect();
        cats.sort_by_key(|x| -x.1);
        let total: i64 = cats.iter().map(|x| x.1).sum();
        let height = chart_height(ui) + 32.;
        let (full, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let r = Rect::from_center_size(
            pos2(full.left() + full.width() * 0.23, full.center().y),
            Vec2::splat((full.width() * 0.44).min(height)),
        );
        let res = ui.interact(r, ui.id().with("donut"), Sense::hover());
        let center = r.center();
        let radius = r.height() * 0.41;
        let mut angle = -std::f32::consts::FRAC_PI_2;
        if cats.is_empty() {
            ui.painter().circle_stroke(
                center,
                radius,
                Stroke::new(16., ui.visuals().widgets.inactive.bg_fill),
            );
        }
        for (i, (name, n)) in cats.iter().enumerate() {
            let len = std::f32::consts::TAU * (*n as f32 / total as f32);
            let gap = if cats.len() > 1 {
                0.028f32.min(len * 0.12)
            } else {
                0.
            };
            let active = res.hover_pos().is_some_and(|pos| {
                let d = pos - center;
                (d.length() - radius).abs() < 14.
                    && (d.angle() - angle).rem_euclid(std::f32::consts::TAU) < len
            });
            if active {
                res.clone().on_hover_text(format!(
                    "{name}   {}   {}",
                    self.cash(*n),
                    percent(*n, total)
                ));
            }
            let steps = (len * 28.).ceil().max(2.) as usize;
            let pts = (0..=steps)
                .map(|j| {
                    center
                        + Vec2::angled(angle + gap / 2. + (len - gap) * j as f32 / steps as f32)
                            * radius
                })
                .collect();
            ui.painter().add(Shape::line(
                pts,
                Stroke::new(if active { 22. } else { 17. }, color(ui, i)),
            ));
            angle += len;
        }
        txt(
            ui,
            center - vec2(0., 11.),
            Align2::CENTER_CENTER,
            if income { "Income" } else { "Spent" },
            13.,
        );
        let value = self.cash(total);
        txt(
            ui,
            center + vec2(0., 12.),
            Align2::CENTER_CENTER,
            &value,
            (radius * 2.4 / value.chars().count() as f32).min(20.),
        );
        let list = Rect::from_min_max(
            pos2(full.left() + full.width() * 0.49, full.top()),
            full.max,
        );
        if cats.is_empty() {
            fit(
                ui,
                list.left_center(),
                Align2::LEFT_CENTER,
                "No expenses this month",
                list.width(),
                14.,
                design::tone(ui, 172),
            );
            return;
        }
        let item_h = if list.width() < 220. { 53. } else { 48. };
        let h = (cats.len() as f32 * item_h).min(height);
        let list = Rect::from_center_size(list.center(), vec2(list.width(), h));
        let mut inner = ui.new_child(
            UiBuilder::new()
                .max_rect(list)
                .layout(Layout::top_down(Align::Min)),
        );
        inner.spacing_mut().item_spacing.y = 0.;
        ScrollArea::vertical()
            .id_salt("legend")
            .max_height(h)
            .show(&mut inner, |ui| {
                for (i, (name, n)) in cats.iter().enumerate() {
                    let (item, response) = ui.allocate_exact_size(
                        vec2(ui.available_width() - 8., item_h),
                        Sense::hover(),
                    );
                    ui.painter().circle_filled(
                        item.left_center() + vec2(6., -10.),
                        4.,
                        color(ui, i),
                    );
                    let p = item.left_center() + vec2(19., -10.);
                    let pc = percent(*n, total);
                    fit(
                        ui,
                        p,
                        Align2::LEFT_CENTER,
                        name,
                        item.width() - 22.,
                        14.,
                        design::ink(ui),
                    );
                    fit(
                        ui,
                        p + vec2(0., 20.),
                        Align2::LEFT_CENTER,
                        &format!("{}   ·   {pc}", self.cash(*n)),
                        item.width() - 22.,
                        13.,
                        design::tone(ui, 174),
                    );
                    response.on_hover_text(format!("{name}   {}   {pc}", money(*n)));
                }
            });
    }
    pub fn analytics(&self, ui: &mut Ui) {
        let t = self.b.totals(self.m);
        let prev = self.b.totals(self.m - 1);
        let h = chart_height(ui);
        split(ui, 740., |ui, i| {
            if i == 0 {
                panel(ui, "Monthly cash flow", h + 66., |ui| {
                    self.plot(ui, false, h)
                })
            } else {
                panel(ui, "Spending by category", h + 66., |ui| {
                    self.ring(ui, false)
                })
            }
        });
        split(ui, 740., |ui, i| {
            if i == 0 {
                panel(ui, "Savings growth", h + 66., |ui| self.plot(ui, true, h))
            } else {
                panel(ui, "Monthly summary", h + 66., |ui| {
                    ui.spacing_mut().item_spacing.y = 5.;
                    let n = (h + 32.) / 4.;
                    for (k, v) in [
                        ("Savings rate", percent(t.saved() - t.deposits, t.funds())),
                        ("EMI share", percent(t.emi, t.funds())),
                        (
                            "Emergency coverage",
                            cover(self.b.fund(self.m), self.b.essential),
                        ),
                        ("Unpaid bills & EMIs", money(t.due)),
                    ] {
                        let (r, _) = ui.allocate_exact_size(
                            vec2(ui.available_width(), n - 5.),
                            Sense::hover(),
                        );
                        fit(
                            ui,
                            r.left_center(),
                            Align2::LEFT_CENTER,
                            k,
                            r.width() * 0.45,
                            14.,
                            design::tone(ui, 183),
                        );
                        fit(
                            ui,
                            r.right_center(),
                            Align2::RIGHT_CENTER,
                            &v,
                            r.width() * 0.51,
                            15.,
                            design::ink(ui),
                        );
                        ui.painter().line_segment(
                            [r.left_bottom(), r.right_bottom()],
                            ui.visuals().widgets.noninteractive.bg_stroke,
                        );
                    }
                })
            }
        });
        self.unexpected_panel(ui);
        card(ui, |ui| {
            title(ui, "Monthly comparisons and forecast");
            ui.spacing_mut().item_spacing.x = 42.;
            split(ui, 740., |ui, i| {
                if i == 0 {
                    for (s, v) in [
                        ("Income change", t.income - prev.income),
                        ("Expense change", t.spent - prev.spent),
                        ("Savings change", t.saved() - prev.saved()),
                    ] {
                        row(ui, s, &self.cash(v));
                    }

                    return;
                }
                let mut sum = 0;
                let mut count = 0;
                let mut peak = (0, self.m);
                for k in self.m - 5..=self.m {
                    let x = self.b.totals(k);
                    if x.funds() + x.spent + x.deposits > 0 {
                        count += 1;
                        sum += x.saved();
                        peak = peak.max((x.spent, k));
                    }
                }
                if count > 0 {
                    row(
                        ui,
                        "Average savings per recorded month",
                        &self.cash(sum / count),
                    );
                    if self.b.target > 0 {
                        row(ui, "Estimated target date", &self.b.target_date(self.m));
                    }
                }
                if peak.0 > 0 {
                    row(ui, "Highest spending", &label(peak.1));
                }
                if count == 0 {
                    caption(ui, "Add income or expenses for a forecast.")
                }
            });
        });
    }
}
fn chart_height(ui: &Ui) -> f32 {
    ((ui.ctx().screen_rect().height() - 480.) * 0.49).clamp(137., 241.)
}
