use super::*;
use crate::spending::{amount, in_sentence, Funding};

fn pair(ui: &mut Ui, name: &str, value: &str, highlight: bool) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.), Sense::hover());
    fit(
        ui,
        r.left_center(),
        Align2::LEFT_CENTER,
        name,
        r.width() * 0.47,
        14.,
        design::tone(ui, 187),
    );
    fit(
        ui,
        r.right_center(),
        Align2::RIGHT_CENTER,
        value,
        r.width() * 0.51,
        15.,
        if highlight {
            accent(ui)
        } else {
            design::ink(ui)
        },
    );
}
fn daily(b: &Book, m: i32) -> i64 {
    let n = if m == now() {
        days(m) - day() + 1
    } else {
        days(m)
    };
    b.available(m).max(0) / n as i64
}
impl App {
    pub(super) fn quick_start(&mut self) {
        self.add_item("Expense");
        self.draft.as_mut().unwrap().item.quick = Some(Funding::default());
    }
    pub(super) fn quick_form(&mut self, ui: &mut Ui) {
        let e = self.draft.as_mut().unwrap();
        let m = e.item.start;
        let before = self.b.preview_base(e.index);
        let was = (
            e.item.note.clone(),
            e.item.name.clone(),
            e.fields[0].clone(),
        );
        let prior = before.suggest(m, &was.0);
        ui.spacing_mut().item_spacing.y = 11.;
        input(
            ui,
            "What did you spend on?",
            &mut e.item.note,
            "Dresses, or type “Spent 10k on dresses”",
        );
        if was.0 != e.item.note {
            if e.item.name.is_empty() || e.item.name == prior {
                e.item.name = before.suggest(m, &e.item.note);
            }
            if was.2.is_empty() || in_sentence(&was.0).is_some_and(|n| Some(n) == amount(&was.2)) {
                e.fields[0] = in_sentence(&e.item.note).map(dec).unwrap_or_default();
            }
        }
        ui.columns(2, |c| {
            input(&mut c[0], "Amount (₹)", &mut e.fields[0], "10,000 or 10k");
            input(
                &mut c[1],
                "Category",
                &mut e.item.name,
                "Choose or type a category",
            );
        });
        ui.horizontal_wrapped(|ui| {
            caption(ui, "Day");
            ui.add(
                DragValue::new(&mut e.item.day)
                    .range(1..=days(m))
                    .speed(0.15),
            );
            caption(ui, date(m).format("%b %Y").to_string());
            let suggested = before.suggest(m, &e.item.note);
            if !suggested.is_empty() && suggested != e.item.name && link(ui, "Use suggestion") {
                e.item.name = suggested;
            }
            if before
                .rows
                .iter()
                .any(|r| r.active(m) && r.kind == "Budget")
            {
                ui.menu_button("Choose budget", |ui| {
                    for r in before
                        .rows
                        .iter()
                        .filter(|r| r.active(m) && r.kind == "Budget")
                    {
                        if ui
                            .selectable_label(r.name.eq_ignore_ascii_case(&e.item.name), &r.name)
                            .clicked()
                        {
                            e.item.name = r.name.clone();
                            ui.close_menu();
                        }
                    }
                });
            }
        });
        if (
            e.item.note.clone(),
            e.item.name.clone(),
            e.fields[0].clone(),
        ) != was
        {
            e.approved = false;
            self.msg.clear();
        }
        let Some(n) = amount(&e.fields[0]) else {
            ui.separator();
            title(ui, "Before this purchase");
            pair(
                ui,
                "Available this month",
                &money(before.available(m)),
                true,
            );
            pair(ui, "Total savings", &money(before.balance(m)), false);
            pair(ui, "Daily allowance", &money(daily(&before, m)), false);
            if before.reserve > 0 {
                pair(
                    ui,
                    "Monthly contribution",
                    &money(before.reserve_left(m)),
                    false,
                );
            }
            caption(ui, "Enter an amount to see how it would be covered.");
            return;
        };
        let mut entry = e.item.clone();
        entry.name = entry.name.trim().to_string();
        entry.amount = n;
        let category_label = format!("{} budget", entry.name);
        let possible = before.plan(m, &entry.name, n, true).emergency_total();
        let original = entry.quick.as_ref().unwrap().emergency_total();
        if original > 0 {
            caption(ui,format!("Editing reverses the previous {} emergency withdrawal before applying this split.",money(original)));
        }
        if possible > 0
            && switch(
                ui,
                &format!("Use {} from the emergency fund", money(possible)),
                e.approved,
            )
        {
            e.approved = !e.approved;
        }
        let mut after = before.clone();
        let split = after.post_quick(entry, e.approved);
        let compact = ui.available_width() < 570.;
        Frame::new()
            .fill(design::tone(ui, 20))
            .corner_radius(10.)
            .inner_margin(14)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 6.;
                pair(ui, "Funding breakdown", &money(n), true);
                let (bar, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 6.), Sense::hover());
                let mut x = bar.left();
                for (i, (label, v)) in split.lines().into_iter().enumerate() {
                    if v <= 0 {
                        continue;
                    }
                    let width = bar.width() * (v as f32 / n as f32);
                    let c = charts::color(ui, i);
                    ui.painter().rect_filled(
                        Rect::from_min_size(pos2(x, bar.top()), vec2(width, 6.)),
                        1.,
                        c,
                    );
                    x += width;
                    let (r, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 21.), Sense::hover());
                    ui.painter()
                        .circle_filled(r.left_center() + vec2(4., 0.), 3.7, c);
                    fit(
                        ui,
                        r.left_center() + vec2(17., 0.),
                        Align2::LEFT_CENTER,
                        if i == 0 { &category_label } else { label },
                        r.width() * 0.6,
                        14.,
                        design::tone(ui, 201),
                    );
                    fit(
                        ui,
                        r.right_center(),
                        Align2::RIGHT_CENTER,
                        &money(v),
                        r.width() * 0.35,
                        14.,
                        design::ink(ui),
                    );
                }
            });
        if split.uncovered > 0 {
            caption(ui,"Saving still records the full cost. Uncovered spending reduces your available balance.");
        }
        ui.spacing_mut().item_spacing.y = 5.;
        let change = |a: i64, b: i64| format!("{}   →   {}", money(a), money(b));
        pair(
            ui,
            "Monthly expenses",
            &change(before.totals(m).spent, after.totals(m).spent),
            false,
        );
        pair(
            ui,
            "Total savings",
            &change(before.balance(m), after.balance(m)),
            false,
        );
        pair(
            ui,
            "Daily allowance",
            &change(daily(&before, m), daily(&after, m)),
            false,
        );
        if before.reserve > 0 {
            pair(
                ui,
                "Monthly contribution",
                &change(before.reserve_left(m), after.reserve_left(m)),
                false,
            );
        }
        if before.target > 0 {
            pair(
                ui,
                "Estimated target date",
                &format!("{}   →   {}", before.target_date(m), after.target_date(m)),
                true,
            );
        }
        if !compact && before.target == 0 {
            caption(
                ui,
                "Set a savings target on Overview to see its estimated date.",
            );
        }
    }
    pub(super) fn save_quick(&mut self) {
        let e = self.draft.as_ref().unwrap();
        let Some(n) = amount(&e.fields[0]) else {
            self.msg = "Enter a valid positive amount".into();
            return;
        };
        let mut entry = e.item.clone();
        entry.name = entry.name.trim().into();
        entry.note = entry.note.trim().into();
        if entry.note.is_empty() || entry.name.is_empty() {
            self.msg = "Enter the purchase and category".into();
            return;
        }
        entry.amount = n;
        let mut b = self.b.preview_base(e.index);
        b.post_quick(entry, e.approved);
        let index = b.rows.len() - 1;
        self.commit_entry(b, index);
    }
    pub(super) fn unexpected_panel(&self, ui: &mut Ui) {
        let b = &self.b;
        let m = self.m;
        let sum = b.unexpected(m);
        card(ui, |ui| {
            title(ui, "Unexpected spending");
            split(ui, 740., |ui, i| {
                if i == 1 {
                    let t = b.totals(m);
                    pair(ui, "This month", &money(sum), true);
                    pair(ui, "Share of expenses", &percent(sum, t.spent), false);
                    pair(
                        ui,
                        "Savings without these costs",
                        &money(t.net() + sum),
                        false,
                    );
                    pair(ui, "Actual monthly savings", &money(t.net()), false);
                    if b.target > 0 {
                        pair(ui, "Estimated target date", &b.target_date(m), true);
                    }
                    return;
                }
                let values: Vec<_> = (m - 5..=m).map(|k| b.unexpected(k)).collect();
                let peak = values.iter().copied().max().unwrap_or(0).max(1);
                let (r, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 142.), Sense::hover());
                let step = r.width() / 6.;
                let base = r.bottom() - 25.;
                ui.painter().line_segment(
                    [pos2(r.left(), base), pos2(r.right(), base)],
                    Stroke::new(1., design::tone(ui, 68)),
                );
                for (j, v) in values.into_iter().enumerate() {
                    let x = r.left() + step * (j as f32 + 0.5);
                    let h = 90. * v as f32 / peak as f32;
                    let c = if j == 5 {
                        accent(ui)
                    } else {
                        design::tone(ui, 140)
                    };
                    ui.painter().rect_filled(
                        Rect::from_center_size(
                            pos2(x, base - h / 2.),
                            vec2((step * 0.46).min(40.), h),
                        ),
                        3.,
                        c,
                    );
                    fit(
                        ui,
                        pos2(x, base + 15.),
                        Align2::CENTER_CENTER,
                        &date(m - 5 + j as i32).format("%b").to_string(),
                        step - 4.,
                        13.,
                        design::tone(ui, 183),
                    );
                    if v > 0 {
                        fit(
                            ui,
                            pos2(x, base - h - 11.),
                            Align2::CENTER_CENTER,
                            &money(v),
                            step - 3.,
                            13.,
                            c,
                        );
                    }
                }
            });
            if sum == 0 {
                caption(ui, "Purchases added with Quick Spend appear here.")
            }
            for r in b.rows.iter().filter(|r| r.active(m) && r.quick.is_some()) {
                pair(
                    ui,
                    &format!("{}  ·  {}", r.note, r.name),
                    &money(r.amount),
                    false,
                );
            }
        });
    }
}
