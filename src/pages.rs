use super::*;
use chrono::Datelike;
impl App {
    #[cfg(windows)]
    pub(super) fn salary_notice(&mut self, ui: &mut Ui) {
        if self.page == 11 {
            return;
        }
        let Some((index, credit)) = self.b.payday(chrono::Local::now().date_naive()) else {
            return;
        };
        let item = &self.b.rows[index];
        let budget_month = credit + i32::from(item.for_next_month());
        let mut plan = false;
        let mut dismiss = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} credited on {} {}  ·  {}",
                    item.name,
                    item.day.clamp(1, days(credit)),
                    date(credit).format("%b %Y"),
                    money(item.amount)
                ))
                .color(accent(ui))
                .strong(),
            );
            caption(ui, "Scheduled entry. Check your bank to confirm.");
            plan = action(
                ui,
                &format!("Set up {} budget", date(budget_month).format("%b")),
            );
            dismiss = link(ui, "Dismiss");
        });
        if plan || dismiss {
            let mut book = self.b.clone();
            book.rows[index].acknowledged_payday = credit;
            if self.commit(book) {
                self.msg.clear();
                if plan {
                    self.page = 3;
                    self.m = budget_month;
                    self.add_item("Budget");
                }
            }
        }
    }

    fn income_timing(&self, ui: &mut Ui, t: &Totals) {
        if t.held_for_next == 0
            && t.carried_in == 0
            && !self
                .b
                .rows
                .iter()
                .any(|r| r.kind == "Income" && r.every == 1 && r.active(self.m))
        {
            return;
        }
        card(ui, |ui| {
            title(ui, "Pay schedule");
            if t.carried_in > 0 {
                row(
                    ui,
                    &format!("From {} for this month", label(self.m - 1)),
                    &money(t.carried_in),
                );
            }
            if t.held_for_next > 0 {
                row(
                    ui,
                    &format!("Set aside for {}", label(self.m + 1)),
                    &money(t.held_for_next),
                );
            }
            for r in self.b.rows.iter().filter(|r| {
                r.kind == "Income" && r.every == 1 && r.active(self.m) && !r.posted(self.m)
            }) {
                row(
                    ui,
                    &format!("{} · scheduled", r.name),
                    &format!(
                        "{} {}",
                        r.day.clamp(1, days(self.m)),
                        date(self.m).format("%b %Y")
                    ),
                );
            }
            caption(ui, "Monthly pay appears in received income on payday. Use All entries to change a schedule.");
        });
    }

    fn budget_funding(&self, ui: &mut Ui, t: &Totals) {
        card(ui, |ui| {
            title(ui, &format!("Funds for {}", label(self.m)));
            row(
                ui,
                &format!("Pay from {}", label(self.m - 1)),
                &money(t.carried_in),
            );
            row(
                ui,
                "Income for this month",
                &money(t.income - t.held_for_next),
            );
            let free = t.net() - t.due - self.b.reserve_left(self.m) - t.unused_limits;
            row(
                ui,
                if free < 0 {
                    "Shortfall after bills and savings"
                } else {
                    "Still available to budget"
                },
                &money(free.abs()),
            );
            row(
                ui,
                if self.m < now() {
                    "Unused budget added to savings"
                } else {
                    "To savings at month-end if unspent"
                },
                &money(t.funded_remainder()),
            );
            caption(
                ui,
                "Only money left after spending and outstanding bills can roll into savings.",
            );
        });
    }

    fn personal_savings(&mut self, ui: &mut Ui, t: &Totals) {
        card(ui, |ui| {
            if header_line(ui, "Personal savings", "Add savings") {
                self.add_item("Saving");
            }
            ui.horizontal_wrapped(|ui| {
                caption(ui, format!("Opening savings  ·  {}", money(self.b.opening)));
                if link(ui, "Edit opening savings") {
                    self.start_setup();
                }
            });
            for i in 0..self.b.rows.len() {
                let r = &self.b.rows[i];
                if r.kind != "Saving" || !r.active(self.m) {
                    continue;
                }
                let item = r.clone();
                let response = ui.push_id(("saving", i), |ui| {
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(&item.name);
                        caption(
                            ui,
                            format!("{}  ·  {}", money(item.amount), label(item.start)),
                        );
                        self.entry_actions(ui, i, &item);
                    });
                    if !item.note.is_empty() {
                        caption(ui, &item.note);
                    }
                });
                self.reveal_saved(i, &response.response);
            }
            ui.separator();
            if self.m == now() {
                let previous = self.b.totals(now() - 1);
                row(
                    ui,
                    &format!("{} budget saved", label(now() - 1)),
                    &money(previous.funded_remainder()),
                );
            }
            row(
                ui,
                if self.m < now() {
                    "Unused budget included in savings"
                } else {
                    "Pending at month-end"
                },
                &money(t.funded_remainder()),
            );
            caption(ui, "Personal savings count once. Goals earmark part of your total. Unspent budget money joins savings after the month closes.");
        });
    }

    pub fn add_item(&mut self, k: &str) {
        let mut e = Edit::new(
            Item {
                kind: k.into(),
                start: self.m,
                day: if self.m == now() { day() } else { 1 },
                every: if matches!(k, "Budget" | "Bill" | "Subscription" | "Loan") {
                    1
                } else {
                    0
                },
                name: if k == "Emergency" {
                    "Emergency fund".into()
                } else {
                    String::new()
                },
                ..Default::default()
            },
            None,
        );
        e.fields[0].clear();
        self.draft = Some(e);
        self.msg.clear()
    }
    pub fn form(&mut self, ui: &mut Ui) {
        let e = self.draft.as_mut().unwrap();
        let r = &mut e.item;
        let f = &mut e.fields;
        let (name, hint) = match r.kind.as_str() {
            "Income" => ("Source", "Salary, freelance work…"),
            "Saving" => ("Savings name", "Cash at home, fixed deposit…"),
            "Expense" => ("Category", "Food, rent, transport…"),
            "Budget" => ("Expense category", "Match an expense name"),
            "Goal" | "Emergency" => ("Goal name", "New laptop"),
            "Loan" => ("Loan name", "Bike loan"),
            "Lent" | "Borrowed" => ("Person", "Name"),
            "Wish" => ("Item", "Item name"),
            _ => ("Name", "Payment name"),
        };
        ui.columns(2, |cols| {
            input(&mut cols[0], name, &mut r.name, hint);
            input(
                &mut cols[1],
                match r.kind.as_str() {
                    "Loan" => "Monthly EMI (₹)",
                    "Budget" => "Monthly limit (₹)",
                    "Goal" | "Emergency" => "Target amount (₹)",
                    _ => "Amount (₹)",
                },
                &mut f[0],
                "0.00",
            );
        });
        if r.kind == "Saving" {
            month_field(ui, "Saved since", &mut f[4], false);
            input(ui, "Notes (optional)", &mut r.note, "Add a note");
            caption(ui, "Add money you already had outside this tracker. Leave out amounts already included in opening savings or income.");
            return;
        }
        if r.target() || r.kind == "Loan" {
            ui.columns(2, |cols| {
                input(
                    &mut cols[0],
                    if r.target() {
                        "Already saved (₹)"
                    } else {
                        "Outstanding principal (₹)"
                    },
                    &mut f[1],
                    "0.00",
                );
                if r.target() {
                    input(&mut cols[1], "Monthly contribution (₹)", &mut f[2], "0.00")
                } else {
                    input(&mut cols[1], "Annual interest (%)", &mut f[3], "0.00")
                }
            });
        }
        let scheduled = !r.target() && !r.debt() && r.kind != "Wish";
        ui.columns(2, |cols| {
            month_field(&mut cols[0], "Start month", &mut f[4], false);
            if scheduled {
                cols[1].spacing_mut().item_spacing.y = 6.;
                caption(&mut cols[1], "Frequency");
                segments(
                    &mut cols[1],
                    &[("Once", 0), ("Monthly", 1), ("Yearly", 12)],
                    &mut r.every,
                )
            } else {
                month_field(&mut cols[1], "Target month (optional)", &mut f[5], true)
            }
        });
        if r.debt() {
            input(ui, "Total repaid (₹)", &mut f[1], "0.00")
        }
        if scheduled {
            if r.kind != "Budget" {
                ui.columns(2, |cols| {
                    let c = &mut cols[0];
                    c.spacing_mut().item_spacing.y = 6.;
                    caption(
                        c,
                        if r.kind == "Income" {
                            "Credit day"
                        } else {
                            "Day of month"
                        },
                    );
                    let limit = parse(&f[4]).map(days).unwrap_or(31);
                    let max = if r.every == 0 { limit } else { 31 };
                    r.day = r.day.min(max);
                    c.horizontal(|u| {
                        u.spacing_mut().item_spacing.x = 6.;
                        u.spacing_mut().interact_size = vec2(42., 43.);
                        if u.add_sized(
                            [43., 43.],
                            Button::new(RichText::new("−").size(18.).color(accent(u))),
                        )
                        .clicked()
                        {
                            r.day = r.day.saturating_sub(1).max(1)
                        }
                        let field_width = (u.available_width() - 49.).max(40.);
                        u.add_sized(
                            [field_width, 43.],
                            DragValue::new(&mut r.day).range(1..=max).speed(0.15),
                        );
                        if u.add_sized(
                            [43., 43.],
                            Button::new(RichText::new("+").size(18.).color(accent(u))),
                        )
                        .clicked()
                        {
                            r.day = (r.day + 1).min(max);
                        }
                    });
                    input(
                        &mut cols[1],
                        "Payment method (optional)",
                        &mut r.method,
                        "Bank transfer, cash, UPI…",
                    );
                });
            }
        }
        if r.kind == "Income" {
            let next = r.for_next_month();
            if switch(ui, "Use for next month’s budget", next) {
                r.spend_next = Some(!next);
            }
            if r.every == 1 {
                ui.horizontal_wrapped(|ui| {
                    if link(ui, "Use month-end") {
                        r.day = 31;
                    }
                    caption(ui, "Day 31 always uses the last day of the month.");
                });
            }
        }
        if scheduled && r.every != 0 {
            ui.columns(2, |c| {
                month_field(&mut c[0], "Last month (optional)", &mut f[5], true);
                input(&mut c[1], "Notes (optional)", &mut r.note, "Add a note");
            });
            if e.index.is_some() {
                caption(ui, "Saving changes updates the full series.");
            }
        } else {
            input(ui, "Notes (optional)", &mut r.note, "Add a note");
        }
    }
    fn entry_actions(&mut self, ui: &mut Ui, index: usize, item: &Item) {
        let remove = ui
            .add(
                Button::new(
                    RichText::new("Remove")
                        .size(13.)
                        .color(design::tone(ui, 165)),
                )
                .frame(false),
            )
            .clicked();
        let edit = link(ui, "Edit");
        if remove || edit {
            let mut draft = Edit::new(item.clone(), Some(index));
            draft.remove = remove;
            self.draft = Some(draft);
            self.msg.clear();
        }
    }

    fn reveal_saved(&mut self, index: usize, response: &Response) {
        if self.reveal_entry == Some(index) {
            response.scroll_to_me(None);
            self.reveal_entry = None;
        }
    }

    pub(super) fn entry_list(&mut self, ui: &mut Ui) {
        let mut jump = None;
        card(ui, |ui| {
            title(
                ui,
                if self.page == 0 {
                    "All entries across every board"
                } else {
                    "Entries from all months"
                },
            );
            ui.add(
                TextEdit::singleline(&mut self.entry_search)
                    .hint_text("Search names, types or notes")
                    .desired_width(f32::INFINITY)
                    .margin(Margin::symmetric(12, 10)),
            );
            let query = self.entry_search.trim().to_lowercase();
            let mut items: Vec<_> = self
                .b
                .rows
                .iter()
                .enumerate()
                .filter(|(_, r)| self.page == 0 || TYPES[self.page].contains(&r.kind.as_str()))
                .filter(|(_, r)| {
                    query.is_empty()
                        || [&r.name, &r.kind, &r.note]
                            .iter()
                            .any(|value| value.to_lowercase().contains(&query))
                        || (r.quick.is_some() && "quick spend".contains(&query))
                })
                .map(|(i, r)| (i, r.clone()))
                .collect();
            items.sort_by_key(|(i, r)| (r.start, *i));
            if items.is_empty() {
                caption(
                    ui,
                    if query.is_empty() {
                        "No saved entries yet."
                    } else {
                        "No matching entries."
                    },
                );
            } else {
                caption(
                    ui,
                    format!(
                        "{} saved  ·  Newest start month first  ·  Each series appears once",
                        items.len()
                    ),
                );
            }
            for (index, item) in items.iter().rev() {
                let row = ui.push_id(*index, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.;
                    ui.separator();
                    ui.horizontal(|ui| {
                        let width = ui.available_width();
                        ui.allocate_ui_with_layout(
                            vec2(width * 0.58, 23.),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.add(
                                    Label::new(RichText::new(&item.name).strong().size(17.))
                                        .truncate(),
                                )
                                .on_hover_text(&item.name);
                            },
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add(Label::new(money(item.amount)).truncate())
                                .on_hover_text(money(item.amount));
                        });
                    });
                    let schedule = match item.every {
                        1 => "Monthly",
                        12 => "Yearly",
                        _ if item.target() || item.debt() || item.kind == "Wish" => "From",
                        _ => "One-time",
                    };
                    let kind = if item.quick.is_some() {
                        "Quick Spend"
                    } else {
                        &item.kind
                    };
                    let mut info = format!(
                        "{kind}  ·  {}  ·  {}",
                        schedule,
                        date(item.start).format("%b %Y")
                    );
                    if item.end > 0 {
                        info.push_str(&format!(" – {}", date(item.end).format("%b %Y")));
                    }
                    if item.for_next_month() {
                        info.push_str("  ·  Funds next month");
                    }
                    if item.kind == "Loan" && item.extra == 0 {
                        info.push_str("  ·  No outstanding principal");
                    }
                    if !item.note.is_empty() {
                        info.push_str(&format!("  ·  {}", item.note));
                    }
                    let line = |ui: &mut Ui| {
                        ui.add(
                            Label::new(RichText::new(&info).size(14.).color(design::tone(ui, 177)))
                                .truncate(),
                        )
                        .on_hover_text(&info);
                    };
                    let stacked = ui.available_width() < 620.;
                    if stacked {
                        line(ui);
                    }
                    ui.horizontal(|ui| {
                        if !stacked {
                            ui.allocate_ui_with_layout(
                                vec2(ui.available_width() - 280., 24.),
                                Layout::left_to_right(Align::Center),
                                line,
                            );
                        }
                        if let (Some(page), Some(month)) =
                            (board_for(&item.kind), item.first_active_month())
                        {
                            if link(ui, &format!("View {}", date(month).format("%b %Y"))) {
                                jump = Some((*index, page, month));
                            }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            self.entry_actions(ui, *index, item);
                        });
                    });
                });
                self.reveal_saved(*index, &row.response);
            }
        });
        if let Some((index, page, month)) = jump {
            self.reveal_entry = Some(index);
            self.page = page;
            self.m = month;
            self.all_entries = false;
            self.entry_search.clear();
            ui.ctx().request_repaint();
        }
    }

    pub fn records(&mut self, ui: &mut Ui) {
        let t = self.b.totals(self.m);
        let total = self.b.balance(self.m);
        let rows: Vec<_> = self
            .b
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                TYPES[self.page].contains(&r.kind.as_str())
                    && r.kind != "Saving"
                    && r.posted(self.m)
            })
            .map(|(i, r)| (i, r.clone()))
            .collect();
        let sum = |k: &str| {
            rows.iter()
                .filter(|(_, r)| r.kind == k)
                .map(|(_, r)| r.remaining())
                .sum::<i64>()
        };
        let allocated = self
            .b
            .rows
            .iter()
            .filter(|r| r.target() && r.active(self.m))
            .map(|r| r.extra)
            .sum::<i64>();
        let recurring = rows
            .iter()
            .filter(|(_, r)| r.every > 0)
            .map(|(_, r)| r.amount)
            .sum::<i64>();
        let metrics = match self.page {
            1 => [
                ("Income received", money(t.income)),
                ("Recurring", money(recurring)),
                ("One-time", money(t.income - recurring)),
            ],
            2 => [
                ("Total expenses", money(t.spent)),
                ("Monthly budget", money(t.budget)),
                (
                    "Paid bills & EMIs",
                    money(t.spent - rows.iter().map(|(_, r)| r.amount).sum::<i64>()),
                ),
            ],
            3 => [
                (
                    if t.spent > t.budget {
                        "Over budget"
                    } else {
                        "Budget remaining"
                    },
                    money((t.budget - t.spent).abs()),
                ),
                ("Total budget", money(t.budget)),
                ("Spent", money(t.spent)),
            ],
            4 => [
                ("Total savings", money(total)),
                ("Assigned to goals", money(allocated)),
                ("Unallocated", money(total - allocated)),
            ],
            5 => [
                ("Unpaid this month", money(t.due)),
                (
                    "Paid this month",
                    money(rows.iter().map(|(_, r)| r.out(self.m)).sum()),
                ),
                ("Monthly EMI", money(t.emi)),
            ],
            6 => [
                ("Owed to you", money(sum("Lent"))),
                ("You owe", money(sum("Borrowed"))),
                ("Net balance", money(sum("Lent") - sum("Borrowed"))),
            ],
            _ => [
                ("", String::new()),
                ("", String::new()),
                ("", String::new()),
            ],
        };
        if self.page != 9 {
            stats(ui, &metrics);
        }
        match self.page {
            1 => self.income_timing(ui, &t),
            3 => self.budget_funding(ui, &t),
            4 => self.personal_savings(ui, &t),
            _ => {}
        }
        let (name, cta, help) = match self.page {
            1 => (
                "Income sources",
                "Add income",
                "Add a salary, commission or another source of income.",
            ),
            2 => (
                "Expenses",
                "Add expense",
                "Add your first expense to see spending by category.",
            ),
            3 => (
                "Category budgets",
                "Set budget",
                "Create a spending limit with the same name as an expense category.",
            ),
            4 => (
                "Your savings goals",
                "Add goal",
                "Choose a target amount and a date to track your progress.",
            ),
            5 => (
                "Payment schedule",
                "Add bill",
                "Add a bill, recurring subscription or loan payment.",
            ),
            6 => (
                "Personal lending",
                "Money lent",
                "Record a loan and track the amount still outstanding.",
            ),
            _ => (
                "Wishlist",
                "Add item",
                "Save a purchase to compare it with your savings.",
            ),
        };
        let mut toggle = None;
        card(ui, |ui| {
            let stacked = ui.available_width() < 550. && matches!(self.page, 4 | 5 | 6);
            if stacked {
                title(ui, name);
            }
            ui.horizontal(|ui| {
                if !stacked {
                    title(ui, name);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if action(ui, cta) {
                        self.add_item(TYPES[self.page][0]);
                    }
                    for &k in TYPES[self.page]
                        .iter()
                        .skip(1)
                        .filter(|&&kind| kind != "Saving")
                    {
                        if secondary(
                            ui,
                            match k {
                                "Emergency" => "Emergency fund",
                                "Loan" => "Add loan",
                                "Subscription" => "Subscription",
                                "Borrowed" => "Money borrowed",
                                _ => k,
                            },
                        ) {
                            self.add_item(k)
                        }
                    }
                });
            });
            if rows.is_empty() && !(self.page == 2 && t.spent > 0) {
                if self
                    .b
                    .rows
                    .iter()
                    .any(|r| r.kind != "Saving" && TYPES[self.page].contains(&r.kind.as_str()))
                {
                    caption(
                        ui,
                        if self.page == 1 {
                            format!("No income received in {}. Choose All entries for scheduled income.",label(self.m))
                        } else {
                            format!(
                                "No entries for {}. Choose All entries to see other months.",
                                label(self.m)
                            )
                        },
                    );
                } else {
                    empty(
                        ui,
                        self.page,
                        match self.page {
                            1 => "No income recorded",
                            2 => "No direct expenses",
                            3 => "No budget set",
                            4 => "No goals yet",
                            5 => "No payments scheduled",
                            6 => "No personal loans",
                            _ => "Your wishlist is empty",
                        },
                        help,
                    );
                }
            }
            for (i, r) in &rows {
                let entry = ui.push_id(*i, |ui| {
                    ui.separator();
                    ui.horizontal(|ui| {
                        let w = ui.available_width();
                        ui.allocate_ui_with_layout(
                            vec2((w * 0.44).min(w - 292.), 34.),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.add(
                                    Label::new(RichText::new(&r.name).size(17.).strong())
                                        .truncate(),
                                )
                                .on_hover_text(&r.name);
                            },
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            self.entry_actions(ui, *i, r);
                            ui.add(
                                Label::new(RichText::new(money(r.amount)).size(if w < 580. {
                                    15.
                                } else {
                                    18.
                                }))
                                .truncate(),
                            )
                            .on_hover_text(money(r.amount));
                        });
                    });
                    let mut details = Vec::new();
                    if let Some(f) = &r.quick {
                        details.push("Unexpected".to_owned());
                        for (label, n) in f.lines() {
                            if n > 0 {
                                details.push(format!("{} {}", label, money(n)))
                            }
                        }
                    }
                    if r.target() || r.kind == "Budget" || r.debt() {
                        let used = if r.kind == "Budget" {
                            self.b.budget_used(self.m, *i)
                        } else {
                            r.extra
                        };
                        track(ui, used, r.amount);
                        let verb = if r.target() {
                            "saved"
                        } else if r.debt() {
                            "repaid"
                        } else {
                            "spent"
                        };
                        row(
                            ui,
                            &format!("{} {}   ·   {}", money(used), verb, percent(used, r.amount)),
                            &format!(
                                "{} {}",
                                money((r.amount - used).abs()),
                                if used > r.amount { "over" } else { "remaining" }
                            ),
                        );
                    }
                    if r.every > 0 {
                        details.push(if r.every == 1 {
                            "Monthly".to_string()
                        } else {
                            "Yearly".to_string()
                        })
                    } else if !r.target() && !r.debt() && r.kind != "Wish" {
                        details.push("One-time".to_string());
                    }
                    if r.for_next_month() {
                        details.push(format!("Funds {}", label(self.m + 1)));
                    }
                    if r.due() || r.debt() {
                        details.push(r.kind.clone());
                    }
                    if r.day > 0 && (r.due() || r.kind == "Income" || r.kind == "Expense") {
                        details.push(format!(
                            "{} {}",
                            r.day.min(days(self.m)),
                            date(self.m).format("%b")
                        ))
                    }
                    if r.end > 0 {
                        details.push(format!(
                            "{} {}",
                            if r.target() || r.debt() {
                                "Due"
                            } else {
                                "Until"
                            },
                            label(r.end)
                        ));
                        if r.end < now() && r.remaining() > 0 && (r.target() || r.debt()) {
                            details.push("Overdue".into())
                        }
                    }
                    if r.target() {
                        let left = (r.end - self.m).max(1) as i64;
                        if r.end > 0 {
                            details.push(format!(
                                "{} per month needed",
                                money((r.remaining() + left - 1) / left)
                            ))
                        }
                        if r.monthly > 0 {
                            let n = (r.remaining() + r.monthly - 1) / r.monthly;
                            if n < 10000 {
                                details.push(format!("Projected {}", label(self.m + n as i32)));
                                if r.end > 0 && self.m + n as i32 > r.end {
                                    details.push("Behind plan".into())
                                }
                            }
                        }
                    }
                    if r.kind == "Loan" {
                        let rate = r.rate as f64 / 120000.;
                        let ratio = r.extra as f64 / r.amount.max(1) as f64;
                        let n = if rate == 0. {
                            ratio
                        } else {
                            -(1. - rate * ratio).ln() / (1. + rate).ln()
                        };
                        details.push(format!(
                            "{} outstanding · {}",
                            money(r.extra),
                            if n.is_finite() {
                                format!("about {} EMIs", n.ceil())
                            } else {
                                "EMI below interest".into()
                            }
                        ));
                    }
                    if r.due() && !r.paid.contains(&self.m) && self.m == now() {
                        let n = r.day.min(days(self.m)) as i32 - day() as i32;
                        if n <= 7 {
                            details.push(if n < 0 {
                                "Overdue".into()
                            } else if n == 0 {
                                "Due today".into()
                            } else {
                                format!("Due in {n} days")
                            });
                        }
                    }
                    if !r.method.is_empty() {
                        details.push(r.method.clone())
                    }
                    if !r.note.is_empty() {
                        details.push(r.note.clone())
                    }
                    if r.due() || r.kind == "Wish" || !details.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            if !details.is_empty() {
                                caption(ui, details.join("   ·   "));
                            }
                            if r.due()
                                && secondary(
                                    ui,
                                    if r.paid.contains(&self.m) {
                                        "Paid · Undo"
                                    } else {
                                        "Mark paid"
                                    },
                                )
                            {
                                toggle = Some(*i)
                            }
                            if r.kind == "Wish" && secondary(ui, "Simulate purchase") {
                                self.sim[0] = dec(r.amount)
                            }
                        });
                    }
                });
                self.reveal_saved(*i, &entry.response);
            }
            if self.page == 2 {
                for r in self
                    .b
                    .rows
                    .iter()
                    .filter(|r| r.due() && r.active(self.m) && r.paid.contains(&self.m))
                {
                    row(ui, &format!("{}   ·   Paid", r.name), &money(r.amount))
                }
            }
        });
        if let Some(i) = toggle {
            let mut b = self.b.clone();
            let paid = &mut b.rows[i].paid;
            if !paid.remove(&self.m) {
                paid.insert(self.m);
            }
            self.commit(b);
        }
        match self.page {
            1 | 2 if !rows.is_empty() || self.page == 2 && t.spent > 0 => card(ui, |ui| {
                title(
                    ui,
                    if self.page == 1 {
                        "Income by source"
                    } else {
                        "Spending by category"
                    },
                );
                self.ring(ui, self.page == 1);
            }),
            3 if t.budget > 0 => card(ui, |ui| {
                row(ui, "Total budget used", &percent(t.spent, t.budget));
                track(ui, t.spent, t.budget);
                caption(ui, "Includes expenses outside your category limits.");
            }),
            4 => card(ui, |ui| {
                if self.b.target > 0 {
                    row(ui, "Overall target estimate", &self.b.target_date(self.m));
                }
                if self.b.reserve > 0 {
                    row(
                        ui,
                        "Monthly contribution after unexpected spending",
                        &money(self.b.reserve_left(self.m)),
                    );
                }
                if header_line(
                    ui,
                    "Emergency coverage",
                    if self.b.essential > 0 {
                        "Edit essentials"
                    } else {
                        "Set essentials"
                    },
                ) {
                    self.start_setup()
                }
                row(ui, "Emergency savings", &money(self.b.fund(self.m)));
                row(
                    ui,
                    "Time covered",
                    &cover(self.b.fund(self.m), self.b.essential),
                );
            }),
            5 if !rows.is_empty() => caption(
                ui,
                "Marking a payment paid includes it in expenses. Update loan principal separately.",
            ),
            6 if !rows.is_empty() => caption(
                ui,
                "Use Edit to update total repayments. Personal loans are separate from cash flow.",
            ),
            _ => (),
        }
    }
}
impl App {
    pub fn calendar(&mut self, ui: &mut Ui) {
        let m = self.m;
        let mut entries = Vec::new();
        let mut spending = [0i64; 32];
        for r in self.b.rows.iter().filter(|r| r.active(m)) {
            let d = r.day.min(days(m));
            spending[d as usize] += r.out(m);
            if r.due()
                || r.kind == "Income"
                || r.kind == "Expense"
                || r.debt() && r.end == m && r.remaining() > 0
            {
                let paid = r.paid.contains(&m);
                let status = if r.kind == "Income" && r.every == 1 {
                    if r.posted(m) {
                        "Credited"
                    } else {
                        "Scheduled"
                    }
                } else if paid {
                    "Paid"
                } else if r.due() && m == now() && d < day() {
                    "Overdue"
                } else {
                    ""
                };
                entries.push((
                    if r.debt() { days(m) } else { d },
                    r.name.clone(),
                    r.kind.clone(),
                    if r.debt() { r.remaining() } else { r.amount },
                    status,
                ));
            }
        }
        entries.sort();
        let offset = date(m).weekday().num_days_from_sunday();
        let weeks = (days(m) + offset).div_ceil(7);
        let max = spending[1..].iter().max().copied().unwrap_or(0).max(1);
        card(ui, |ui| {
            title(ui, &label(m));
            caption(ui, "Income, expenses, bills and EMIs");
            let w = (ui.available_width() - 36.) / 7.;
            let h = ((ui.ctx().screen_rect().height() - 342.) / weeks as f32).clamp(58., 105.);
            let (grid, _) = ui.allocate_exact_size(
                vec2(ui.available_width(), 38. + weeks as f32 * (h + 6.)),
                Sense::hover(),
            );
            for (j, s) in ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
                .iter()
                .enumerate()
            {
                fit(
                    ui,
                    grid.min + vec2((w + 6.) * j as f32 + w / 2., 17.),
                    Align2::CENTER_CENTER,
                    s,
                    w,
                    14.,
                    design::tone(ui, 175),
                );
            }
            for d in 1..=days(m) {
                let index = d - 1 + offset;
                let p = grid.min
                    + vec2(
                        (index % 7) as f32 * (w + 6.),
                        38. + (index / 7) as f32 * (h + 6.),
                    );
                let r = Rect::from_min_size(p, vec2(w, h));
                let n = spending[d as usize];
                let current = d == day() && m == now();
                let items: Vec<_> = entries.iter().filter(|e| e.0 == d).collect();
                let hover = ui.interact(r, ui.id().with(d), Sense::hover());
                let bg = if n > 0 {
                    accent(ui).gamma_multiply(0.045 + 0.14 * n as f32 / max as f32)
                } else if hover.hovered() {
                    design::tone(ui, 34)
                } else {
                    design::tone(ui, 26)
                };
                ui.painter().rect(
                    r,
                    8.,
                    bg,
                    Stroke::new(
                        1.,
                        if current {
                            accent(ui)
                        } else {
                            design::tone(ui, 49)
                        },
                    ),
                    StrokeKind::Inside,
                );
                fit(
                    ui,
                    p + vec2(10., 18.),
                    Align2::LEFT_CENTER,
                    &d.to_string(),
                    w - 18.,
                    15.,
                    if current { accent(ui) } else { design::ink(ui) },
                );
                if !items.is_empty() {
                    let limit = if h >= 78. { 2 } else { 1 };
                    for (j, e) in items.iter().take(limit).enumerate() {
                        let mut t = e.1.clone();
                        if j == limit - 1 && items.len() > limit {
                            t += &format!(" +{}", items.len() - limit)
                        }
                        fit(
                            ui,
                            p + vec2(9., 40. + j as f32 * 19.),
                            Align2::LEFT_CENTER,
                            &t,
                            w - 17.,
                            13.,
                            if e.2 == "Income" {
                                charts::color(ui, 2)
                            } else {
                                accent(ui)
                            },
                        );
                    }
                    hover.on_hover_text(
                        items
                            .iter()
                            .map(|e| format!("{}  ·  {}   {}", e.1, money(e.3), e.4))
                            .collect::<Vec<_>>()
                            .join("\n"),
                    );
                }
            }
            if spending[0] > 0 {
                row(ui, "Undated expenses", &money(spending[0]))
            }
        });
        card(ui, |ui| {
            if header_line(ui, "Payment schedule", "Add a bill") {
                self.add_item("Bill")
            }
            let mut any = false;
            for (d, name, k, v, status) in &entries {
                if k == "Expense" {
                    continue;
                }
                any = true;
                let when = if *d == 0 {
                    "Undated".into()
                } else {
                    format!("{d:02} {}", date(m).format("%b"))
                };
                row(
                    ui,
                    &format!("{when}     {name}   ·   {k}   {status}"),
                    &money(*v),
                );
            }
            if !any {
                caption(ui, "No payments scheduled this month.")
            }
        });
    }
    pub fn reports(&mut self, ui: &mut Ui) {
        let y = self.m / 12 * 12;
        let mut a = 0;
        let mut e = 0;
        let mut saved = 0;
        let mut subs = 0;
        let totals: Vec<_> = (y..y + 12)
            .map(|m| {
                let t = self.b.totals(m);
                a += t.income;
                e += t.spent;
                saved += t.saved();
                subs += t.subs;
                t
            })
            .collect();
        stats(
            ui,
            &[
                ("Annual income", money(a)),
                ("Annual expenses", money(e)),
                ("Annual savings", money(saved)),
            ],
        );
        card(ui, |ui| {
            let heading = format!("{} annual statement", y / 12);
            let stacked = ui.available_width() < 500.;
            if stacked {
                title(ui, &heading);
            }
            ui.horizontal(|ui| {
                if !stacked {
                    title(ui, &heading);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    for (year, name) in [(true, "Export year"), (false, "Export month")] {
                        if if year {
                            action(ui, name)
                        } else {
                            secondary(ui, name)
                        } {
                            let dir = self.dir.join("Reports");
                            match crate::report::export(&self.b, self.m, year, &dir) {
                                Ok(()) => {
                                    open_dir(&dir);
                                    self.msg = "Excel, PDF and CSV saved".into()
                                }
                                Err(err) => self.msg = err.to_string(),
                            }
                        }
                    }
                });
            });
            let h = ((ui.ctx().screen_rect().height() - 390.) / 14.).clamp(29., 43.);
            ui.spacing_mut().item_spacing.y = 0.;
            ui.add_space(12.);
            for i in 0..14 {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
                let (m, inc, exp, net) = match i {
                    0 => (
                        "Month".into(),
                        "Income".into(),
                        "Expenses".into(),
                        "Savings".into(),
                    ),
                    13 => ("Total".into(), money(a), money(e), money(saved)),
                    _ => {
                        let t = &totals[i - 1];
                        let k = y + i as i32 - 1;
                        if k == self.m {
                            ui.painter()
                                .rect_filled(r, 5., accent(ui).gamma_multiply(0.09));
                        }
                        (
                            date(k)
                                .format(if r.width() < 660. { "%b" } else { "%B" })
                                .to_string(),
                            money(t.income),
                            money(t.spent),
                            money(t.saved()),
                        )
                    }
                };
                for (j, s) in [m, inc, exp, net].iter().enumerate() {
                    let w = r.width() / 4.;
                    let x = if j == 0 {
                        r.left() + 8.
                    } else {
                        r.left() + w * (j + 1) as f32 - 8.
                    };
                    fit(
                        ui,
                        pos2(x, r.center().y),
                        if j == 0 {
                            Align2::LEFT_CENTER
                        } else {
                            Align2::RIGHT_CENTER
                        },
                        s,
                        w - 15.,
                        14.,
                        if i == 0 {
                            design::tone(ui, 168)
                        } else if j == 3 || i == 13 {
                            accent(ui)
                        } else {
                            design::ink(ui)
                        },
                    );
                }
                ui.painter().line_segment(
                    [r.left_bottom(), r.right_bottom()],
                    Stroke::new(1., design::tone(ui, 46)),
                );
            }
            ui.add_space(14.);
            caption(
                ui,
                format!(
                    "{} paid in subscriptions. Income follows payday. Savings use the spending month and include personal deposits. Future expenses are projections.",
                    money(subs)
                ),
            );
        });
    }
}
