use super::*;

pub(super) const AMOUNTS: [&str; 4] = [
    "Opening savings (₹)",
    "Overall savings target (₹)",
    "Monthly savings target (₹)",
    "Monthly essentials (₹)",
];

impl App {
    pub(super) fn dialog_open(&self) -> bool {
        self.draft.is_some() || self.setup.is_some()
    }
    pub(super) fn start_setup(&mut self) {
        self.setup = Some(
            [
                self.b.opening,
                self.b.target,
                self.b.reserve,
                self.b.essential,
            ]
            .map(dec),
        );
        self.msg.clear();
    }
    pub(super) fn save_amounts(&mut self, fields: [String; 4]) {
        if let [Some(opening), Some(target), Some(reserve), Some(essential)] =
            fields.each_ref().map(|v| amt(v))
        {
            self.commit(Book {
                opening,
                target,
                reserve,
                essential,
                ..self.b.clone()
            });
        } else {
            self.msg = "Check the four amounts".into()
        }
    }
    fn dialog_title(&self) -> (usize, String) {
        let Some(e) = &self.draft else {
            return (4, "Savings setup".into());
        };
        let kind = e.item.kind.as_str();
        let icon = TYPES
            .iter()
            .position(|items| items.contains(&kind))
            .unwrap_or(self.page);
        if e.remove {
            return (icon, "Remove entry".into());
        }
        if e.item.quick.is_some() {
            return (
                2,
                if e.index.is_some() {
                    "Edit unexpected spending"
                } else {
                    "Quick Spend"
                }
                .into(),
            );
        }
        let name = match kind {
            "Goal" => "savings goal",
            "Saving" => "personal savings",
            "Lent" => "money lent",
            "Borrowed" => "money borrowed",
            "Emergency" => "emergency fund",
            "Wish" => "wishlist item",
            "Income" => "income source",
            x => x,
        };
        (
            icon,
            format!(
                "{} {}",
                if e.index.is_some() { "Edit" } else { "Add" },
                name.to_lowercase()
            ),
        )
    }
    pub(super) fn show_dialog(&mut self, ctx: &Context) {
        if !self.dialog_open() {
            self.opened_at = None;
            return;
        }
        self.saved_notice = None;
        let (icon, heading) = self.dialog_title();
        let removing = self.draft.as_ref().is_some_and(|e| e.remove);
        let setup = self.setup.is_some();
        let quick = self.draft.as_ref().is_some_and(|e| e.item.quick.is_some());
        let screen = ctx.screen_rect();
        let short = screen.height() < 650.;
        let pad = if short { 16 } else { 24 };
        let w = (screen.width() - 2. * pad as f32 - 44.).min(if removing {
            440.
        } else if setup {
            560.
        } else {
            636.
        });
        let id = Id::new(("finance-editor", icon, removing, setup, quick));
        let first = self.opened_at.is_none();
        let time = ctx.input(|i| i.time);
        let elapsed = (time - *self.opened_at.get_or_insert(time)) as f32;
        let progress = (elapsed / 0.16).clamp(0., 1.);
        let offset = 9. * (1. - progress).powi(3);
        if progress < 1. {
            ctx.request_repaint();
        }
        let area = Modal::default_area(id)
            .anchor(Align2::CENTER_CENTER, vec2(0., offset))
            .default_width(w + 2. * pad as f32 + 2.);
        let frame = Frame::new()
            .inner_margin(pad)
            .corner_radius(17.)
            .fill(Color32::from_rgb(27, 27, 30))
            .stroke(Stroke::new(1., Color32::from_rgb(63, 62, 62)))
            .shadow(Shadow {
                offset: [0, 12],
                blur: 40,
                spread: 1,
                color: Color32::from_black_alpha(104),
            });
        let mut cancel = false;
        let mut submit = 0;
        let out = Modal::new(id)
            .area(area)
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha(155))
            .show(ctx, |ui| {
                ui.set_width(w);
                ui.spacing_mut().item_spacing = vec2(14., if short { 8. } else { 13. });
                ui.horizontal(|ui| {
                    let (badge, _) = ui.allocate_exact_size(
                        Vec2::splat(if short { 34. } else { 40. }),
                        Sense::hover(),
                    );
                    ui.painter()
                        .rect_filled(badge, 10., accent(ui).gamma_multiply(0.11));
                    design::glyph(ui, icon, badge.center(), accent(ui));
                    ui.label(
                        RichText::new(&heading)
                            .size(if short { 19. } else { 21. })
                            .color(design::ink(ui)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        cancel = ui
                            .add(
                                Button::new(
                                    RichText::new("×").size(24.).color(design::tone(ui, 188)),
                                )
                                .frame(false)
                                .min_size(Vec2::splat(34.)),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text("Close (Esc)")
                            .clicked();
                    });
                });
                ui.separator();
                // Only the fields scroll. Leave the heading and form actions in place.
                let room = (screen.height() - if short { 178. } else { 238. }).max(112.);
                let max_height = if short && room < 301. { 224. } else { room };
                let mut scroll = ScrollArea::vertical()
                    .id_salt("fields")
                    .auto_shrink([false, true])
                    .max_height(max_height);
                if first {
                    scroll = scroll.vertical_scroll_offset(0.);
                }
                let fields_view = scroll.show(ui, |ui| {
                    ui.set_width(w);
                    ui.spacing_mut().item_spacing = vec2(18., if short { 10. } else { 15. });
                    if let Some(fields) = self.setup.as_mut() {
                        for i in [0, 2] {
                            ui.columns(2, |c| {
                                for j in 0..2 {
                                    field(&mut c[j], AMOUNTS[i + j], &mut fields[i + j]);
                                }
                            });
                        }
                    } else if removing {
                        let e = self.draft.as_ref().unwrap();
                        ui.add(Label::new(RichText::new(&e.item.name).size(18.)).truncate())
                            .on_hover_text(&e.item.name);
                        if !self.all_entries && e.item.every > 0 && e.item.active(self.m) {
                            if secondary(ui, "Skip this month only") {
                                submit = 2;
                            }
                            if secondary(ui, "End from this month onward") {
                                submit = 3;
                            }
                        }
                        if secondary(ui, "Remove entire entry including past months") {
                            submit = 4;
                        }
                    } else {
                        if quick {
                            self.quick_form(ui);
                        } else {
                            self.form(ui);
                        }
                    }
                });
                #[cfg(test)]
                if !ui.is_sizing_pass() {
                    assert!(
                        fields_view.content_size.x <= w + 1.,
                        "{} too wide: {:?} / {}",
                        heading,
                        fields_view.content_size,
                        w
                    );
                }
                ui.separator();
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !removing
                            && action(
                                ui,
                                if setup {
                                    "Save amounts"
                                } else if quick {
                                    "Save expense"
                                } else {
                                    "Save entry"
                                },
                            )
                        {
                            submit = 1;
                        }
                        cancel |= secondary(ui, "Cancel");
                        if !self.msg.is_empty() {
                            ui.add(
                                Label::new(RichText::new(&self.msg).size(13.).color(accent(ui)))
                                    .truncate(),
                            )
                            .on_hover_text(&self.msg);
                        } else if fields_view.state.offset.y + fields_view.inner_rect.height() + 1.
                            < fields_view.content_size.y
                        {
                            caption(ui, "Scroll for more ↓");
                        }
                    });
                });
            });
        #[cfg(test)]
        assert!(
            out.response.rect.height() <= screen.height() + 1.,
            "{} too tall: {:?} for {:?}",
            heading,
            out.response.rect,
            screen
        );
        if cancel || (!out.any_popup_open && out.should_close()) {
            self.draft = None;
            self.setup = None;
            self.msg.clear();
        } else if submit != 0 {
            if let Some(amounts) = self.setup.clone() {
                self.save_amounts(amounts);
            } else {
                self.apply_edit(submit);
            }
        }
        if !self.dialog_open() {
            if submit != 0 && !cancel && !self.msg.is_empty() {
                self.saved_notice = Some((time, std::mem::take(&mut self.msg)));
            }
            self.opened_at = None;
            ctx.memory_mut(|mem| {
                mem.close_popup();
                mem.stop_text_input();
            });
            ctx.request_repaint();
        }
    }

    // Keep feedback out of the layout so it cannot move the list after saving.
    pub(super) fn save_notice(&mut self, ctx: &Context) {
        let Some((start, message)) = &self.saved_notice else {
            return;
        };
        let age = (ctx.input(|i| i.time) - *start) as f32;
        if age >= 3.0 {
            self.saved_notice = None;
            return;
        }
        let opacity = (age / 0.13).min((3.0 - age) / 0.25).clamp(0., 1.);
        if age < 0.13 || age > 2.74 {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(std::time::Duration::from_secs_f32(2.75 - age));
        }
        let mut paint = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("save-notice")));
        paint.set_opacity(opacity);
        let font = FontId::proportional(14.);
        let text_width = paint
            .layout_no_wrap(message.clone(), font.clone(), Color32::WHITE)
            .size()
            .x;
        let rect = Rect::from_center_size(
            ctx.screen_rect().center_bottom() - vec2(0., 37. + opacity * 5.),
            vec2(text_width + 64., 42.),
        );
        paint.rect(
            rect,
            12.,
            Color32::from_rgb(36, 36, 38),
            Stroke::new(1., Color32::from_gray(66)),
            StrokeKind::Inside,
        );
        let gold = Color32::from_rgb(222, 199, 161);
        let check = rect.left_center() + vec2(23., 0.);
        paint.add(Shape::line(
            vec![
                check + vec2(-6., 0.),
                check + vec2(-2., 4.),
                check + vec2(6., -5.),
            ],
            Stroke::new(1.7, gold),
        ));
        paint.text(
            rect.center() + vec2(10., 0.),
            Align2::CENTER_CENTER,
            message,
            font,
            Color32::from_gray(237),
        );
    }
}
