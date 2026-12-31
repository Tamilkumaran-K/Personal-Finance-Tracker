use super::*;
pub fn card(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let pad = if ui.available_width() < 430. { 16 } else { 22 };
    Frame::new()
        .fill(design::tone(ui, 26))
        .stroke(Stroke::new(1., design::tone(ui, 48)))
        .corner_radius(14.)
        .inner_margin(pad)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(12., 11.);
            content(ui);
        });
}
pub fn caption(ui: &mut Ui, t: impl Into<String>) {
    ui.label(RichText::new(t).size(14.).color(design::tone(ui, 172)));
}
pub fn title(ui: &mut Ui, t: &str) {
    ui.label(RichText::new(t).size(19.).color(design::ink(ui)));
}
pub fn action(ui: &mut Ui, t: &str) -> bool {
    let c = accent(ui);
    let fg = Color32::from_rgb(33, 26, 17);
    let btn = Button::new(RichText::new(t).size(14.).color(fg).strong())
        .min_size(vec2(90., 39.))
        .fill(c)
        .corner_radius(8.)
        .stroke(Stroke::NONE);
    ui.add(btn)
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
}
pub fn secondary(ui: &mut Ui, t: &str) -> bool {
    let btn = Button::new(RichText::new(t).color(design::ink(ui)))
        .min_size(vec2(66., 38.))
        .stroke(Stroke::new(1., design::tone(ui, 64)))
        .corner_radius(8.);
    ui.add(btn)
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
}
pub fn link(ui: &mut Ui, t: &str) -> bool {
    ui.add(Button::new(RichText::new(t).color(accent(ui))).frame(false))
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
}
pub fn input(ui: &mut Ui, label: &str, v: &mut String, hint: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.;
        caption(ui, label);
        let w = ui.available_width();
        ui.add(
            TextEdit::singleline(v)
                .margin(Margin::symmetric(13, 10))
                .desired_width((w - 26.).max(40.))
                .min_size(vec2(w, 43.))
                .vertical_align(Align::Center)
                .hint_text(hint)
                .background_color(design::tone(ui, 17))
                .password(label == "New PIN"),
        );
    });
}
pub fn track(ui: &mut Ui, n: i64, d: i64) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.), Sense::hover());
    ui.painter().rect_filled(r, 3., design::tone(ui, 56));
    if n > 0 && d > 0 {
        ui.painter().rect_filled(
            Rect::from_min_size(r.min, vec2(r.width() * (n as f32 / d as f32).min(1.), 6.)),
            3.,
            accent(ui),
        );
    }
}
pub fn stats(ui: &mut Ui, items: &[(&str, String)]) {
    ui.columns(items.len(), |cols| {
        for (i, (name, value)) in items.iter().enumerate() {
            let u = &mut cols[i];
            let w = u.available_width();
            let h = if w < 215. { 94. } else { 115. };
            let (r, res) = u.allocate_exact_size(vec2(w, h), Sense::hover());
            let base = design::tone(u, if i == 0 { 33 } else { 26 });
            u.painter().rect(
                r,
                14.,
                base,
                Stroke::new(
                    1.,
                    if i == 0 {
                        accent(u).gamma_multiply(0.32)
                    } else {
                        design::tone(u, 48)
                    },
                ),
                StrokeKind::Inside,
            );
            let pad = if w < 215. { 12. } else { 20. };
            let p = r.left_center() + vec2(pad, 0.);
            fit(
                u,
                p - vec2(0., h * 0.18),
                Align2::LEFT_CENTER,
                name,
                w - 2. * pad,
                14.,
                design::tone(u, 179),
            );
            fit(
                u,
                p + vec2(0., h * 0.14),
                Align2::LEFT_CENTER,
                value,
                w - 2. * pad,
                if w < 215. { 23. } else { 32. },
                if i == 0 { accent(u) } else { design::ink(u) },
            );
            res.on_hover_text(format!("{name}   {value}"));
        }
    });
}
pub fn fit(ui: &Ui, p: Pos2, anchor: Align2, s: &str, w: f32, max: f32, c: Color32) {
    let size = ui
        .painter()
        .layout_no_wrap(s.to_owned(), FontId::proportional(max), c)
        .size()
        .x;
    let n = (max * (w / size.max(1.)).min(1.)).max(9.);
    let mut display = s.to_owned();
    if size * n / max > w {
        while !display.is_empty()
            && ui
                .painter()
                .layout_no_wrap(format!("{display}…"), FontId::proportional(n), c)
                .size()
                .x
                > w
        {
            display.pop();
        }
        display.push('…');
    }
    ui.painter()
        .text(p, anchor, display, FontId::proportional(n), c);
}
pub fn header_line(ui: &mut Ui, name: &str, button: &str) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        title(ui, name);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            clicked = action(ui, button)
        });
    });
    clicked
}
pub fn empty(ui: &mut Ui, icon: usize, title: &str, help: &str) {
    ui.add_space(16.);
    ui.vertical_centered(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(46., 46.), Sense::hover());
        ui.painter()
            .circle_filled(r.center(), 22., accent(ui).gamma_multiply(0.12));
        design::glyph(ui, icon, r.center(), accent(ui));
        ui.label(RichText::new(title).size(17.));
        caption(ui, help);
    });
    ui.add_space(20.);
}
pub fn segments(ui: &mut Ui, options: &[(&str, i32)], selected: &mut i32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 43.), Sense::hover());
    ui.painter().rect(
        rect,
        8.,
        design::tone(ui, 17),
        Stroke::new(1., design::tone(ui, 52)),
        StrokeKind::Inside,
    );
    let w = rect.width() / options.len() as f32;
    for (i, (s, n)) in options.iter().enumerate() {
        let r = Rect::from_min_size(rect.min + vec2(w * i as f32, 0.), vec2(w, rect.height()))
            .shrink(4.);
        let res = ui
            .interact(r, ui.id().with(("segment", n)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if res.clicked() {
            *selected = *n
        }
        let active = *selected == *n;
        if active || res.hovered() {
            ui.painter().rect_filled(
                r,
                6.,
                if active {
                    accent(ui).gamma_multiply(0.18)
                } else {
                    design::tone(ui, 40)
                },
            );
        }
        fit(
            ui,
            r.center(),
            Align2::CENTER_CENTER,
            s,
            w - 14.,
            14.,
            if active {
                accent(ui)
            } else {
                design::tone(ui, 185)
            },
        );
    }
}
pub fn split(ui: &mut Ui, min: f32, mut content: impl FnMut(&mut Ui, usize)) {
    if ui.available_width() >= min {
        ui.columns(2, |cols| {
            content(&mut cols[0], 0);
            content(&mut cols[1], 1);
        });
    } else {
        content(ui, 0);
        content(ui, 1);
    }
}

pub fn switch(ui: &mut Ui, label: &str, on: bool) -> bool {
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 39.), Sense::click());
    let res = res.on_hover_cursor(CursorIcon::PointingHand);
    fit(
        ui,
        r.left_center(),
        Align2::LEFT_CENTER,
        label,
        r.width() - 58.,
        14.,
        design::ink(ui),
    );
    let toggle = Rect::from_center_size(r.right_center() - vec2(22., 0.), vec2(43., 24.));
    ui.painter().rect_filled(
        toggle,
        12.,
        if on { accent(ui) } else { design::tone(ui, 72) },
    );
    ui.painter().circle_filled(
        toggle.center() + vec2(if on { 9.5 } else { -9.5 }, 0.),
        if res.hovered() { 9.5 } else { 8.5 },
        if on {
            design::tone(ui, 19)
        } else {
            design::ink(ui)
        },
    );
    res.clicked()
}

pub fn month_field(ui: &mut Ui, title_text: &str, value: &mut String, optional: bool) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.;
        caption(ui, title_text);
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 43.), Sense::click());
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        let id = response.id.with("months");
        let year_key = id.with("year");
        let m = parse(value);
        if response.clicked() {
            ui.memory_mut(|mem| mem.toggle_popup(id));
            ui.data_mut(|data| data.insert_temp(year_key, m.unwrap_or_else(now) / 12));
        }
        let open = ui.memory(|mem| mem.is_popup_open(id));
        let border = if response.hovered() || open {
            accent(ui)
        } else {
            design::tone(ui, 55)
        };
        ui.painter().rect(
            rect,
            7.,
            design::tone(ui, 17),
            Stroke::new(1., border),
            StrokeKind::Inside,
        );
        fit(
            ui,
            rect.left_center() + vec2(13., 0.),
            Align2::LEFT_CENTER,
            &m.map(label).unwrap_or_else(|| "Select month".into()),
            rect.width() - 56.,
            15.,
            design::tone(ui, if m.is_some() { 225 } else { 147 }),
        );
        design::glyph(
            ui,
            7,
            rect.right_center() - vec2(23., 0.),
            if open {
                accent(ui)
            } else {
                design::tone(ui, 175)
            },
        );
        let where_to =
            if rect.bottom() + 235. > ui.ctx().screen_rect().bottom() && rect.top() > 230. {
                AboveOrBelow::Above
            } else {
                AboveOrBelow::Below
            };
        popup::popup_above_or_below_widget(
            ui,
            id,
            &response,
            where_to,
            popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.spacing_mut().item_spacing = vec2(4., 4.);
                ui.spacing_mut().button_padding = vec2(5., 4.);
                let mut year = ui
                    .data(|data| data.get_temp::<i32>(year_key))
                    .unwrap_or(now() / 12);
                let mut picked = None;
                ui.horizontal(|ui| {
                    let w = ui.available_width();
                    if ui
                        .add_sized([35., 32.], Button::new("‹").frame(false))
                        .clicked()
                    {
                        year = (year - 1).max(1900);
                    }
                    ui.add_sized([w - 78., 32.], DragValue::new(&mut year).range(1900..=2200));
                    if ui
                        .add_sized([35., 32.], Button::new("›").frame(false))
                        .clicked()
                    {
                        year = (year + 1).min(2200);
                    }
                });
                ui.data_mut(|data| data.insert_temp(year_key, year));
                for row in 0..3 {
                    ui.horizontal(|ui| {
                        let w = (ui.available_width() - 12.) / 4.;
                        for i in 0..4 {
                            let v = year * 12 + row * 4 + i;
                            let active = Some(v) == m;
                            let name = RichText::new(date(v).format("%b").to_string())
                                .color(if active { accent(ui) } else { design::ink(ui) });
                            let btn = Button::new(name)
                                .fill(if active {
                                    accent(ui).gamma_multiply(0.17)
                                } else {
                                    design::tone(ui, 31)
                                })
                                .stroke(Stroke::NONE);
                            if ui.add_sized([w, 34.], btn).clicked() {
                                picked = Some(v);
                            }
                        }
                    });
                }
                ui.horizontal(|ui| {
                    if link(ui, "This month") {
                        picked = Some(now());
                    }
                    if optional && link(ui, "Clear") {
                        picked = Some(0);
                    }
                });
                if let Some(v) = picked {
                    *value = if v == 0 {
                        String::new()
                    } else {
                        date(v).format("%Y-%m").to_string()
                    };
                    ui.memory_mut(|mem| mem.close_popup());
                }
            },
        );
    });
}
