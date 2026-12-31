use super::*;

fn add(app: &mut App, kind: &str, name: &str, start: &str) {
    app.add_item(kind);
    let e = app.draft.as_mut().unwrap();
    e.item.name = name.into();
    e.fields[0] = "500".into();
    if kind == "Loan" {
        e.fields[1] = "2000".into();
    }
    e.fields[4] = start.into();
    app.apply_edit(1);
    assert!(app.draft.is_none(), "{}", app.msg);
}

fn render(app: &mut App, ctx: &Context, events: Vec<Event>) -> FullOutput {
    ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1080., 860.))),
            events,
            ..Default::default()
        },
        |ctx| app.view(ctx),
    )
}

fn position(frame: &FullOutput, name: &str) -> Pos2 {
    frame
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            Shape::Text(t) if t.galley.text() == name => Some(t.pos + t.galley.size() / 2.),
            _ => None,
        })
        .unwrap_or_else(|| panic!("Missing on screen: {name}"))
}

#[test]
fn salary_and_travel_are_visible_across_the_year_boundary() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::new(dir.path().into());
    let dec = parse("2031-12").unwrap();
    app.m = dec;
    add(&mut app, "Income", "Salary", "2031-11");
    assert_eq!(app.m, dec - 1);
    assert!(app.msg.contains("Income") && app.msg.contains("Nov 2031"));
    app.m = dec;
    add(&mut app, "Budget", "Travel", "2032-01");
    assert_eq!(app.m, dec + 1);
    assert!(app.msg.contains("Budgets") && app.msg.contains("Jan 2032"));

    let mut app = App::new(dir.path().into());
    assert_eq!(app.b.rows.len(), 2);
    assert_eq!(app.b.totals(dec - 1).income, 50000);
    assert_eq!(app.b.balance(dec), 50000);
    assert_eq!(app.b.totals(dec).income, 0);
    assert_eq!(app.b.totals(dec).budget, 0);
    assert_eq!(app.b.totals(dec + 1).budget, 50000);
    let ctx = Context::default();
    design::fonts(&ctx);
    click(&mut app, &ctx, "All entries");
    let all = render(&mut app, &ctx, vec![]);
    position(&all, "Salary");
    position(&all, "Travel");
    app.entry_search = "TRAV".into();
    let filtered = render(&mut app, &ctx, vec![]);
    position(&filtered, "Travel");
    assert!(!filtered
        .shapes
        .iter()
        .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == "Salary")));
    click(&mut app, &ctx, "This month");
    assert!(!app.all_entries && app.entry_search.is_empty());
    for (page, name, link, month) in [
        (1, "Salary", "View Nov 2031", dec - 1),
        (3, "Travel", "View Jan 2032", dec + 1),
    ] {
        app.page = page;
        app.m = dec;
        click(&mut app, &ctx, "All entries");
        render(&mut app, &ctx, vec![]);
        let frame = render(&mut app, &ctx, vec![]);
        position(&frame, name);
        let pos = position(&frame, link);
        render(&mut app, &ctx, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            render(
                &mut app,
                &ctx,
                vec![Event::PointerButton {
                    pos,
                    pressed,
                    button: PointerButton::Primary,
                    modifiers: Modifiers::default(),
                }],
            );
        }
        assert_eq!(app.m, month);
        assert!(!app.all_entries);
        position(&render(&mut app, &ctx, vec![]), name);
    }
}

fn click(app: &mut App, ctx: &Context, name: &str) {
    render(app, ctx, vec![]);
    let pos = position(&render(app, ctx, vec![]), name);
    render(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        render(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::default(),
            }],
        );
    }
}

#[test]
fn savings_buttons_and_payday_budget_link_work_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = Context::default();
    design::fonts(&ctx);
    let mut app = App::new(dir.path().into());
    app.page = 4;
    click(&mut app, &ctx, "Edit opening savings");
    app.setup.as_mut().unwrap()[0] = "1000".into();
    click(&mut app, &ctx, "Save amounts");
    click(&mut app, &ctx, "Add savings");
    let e = app.draft.as_mut().unwrap();
    assert_eq!(e.item.kind, "Saving");
    e.item.name = "Existing cash".into();
    e.fields[0] = "250".into();
    click(&mut app, &ctx, "Save entry");
    let mut app = App::new(dir.path().into());
    assert_eq!(app.b.balance(now()), 125000);
    assert_eq!(app.b.totals(now()).income, 0);
    app.page = 1;
    click(&mut app, &ctx, "Add income");
    let e = app.draft.as_mut().unwrap();
    e.item.name = "Test salary".into();
    e.fields[0] = "50000".into();
    click(&mut app, &ctx, "Monthly");
    assert!(app.draft.as_ref().unwrap().item.for_next_month());
    click(&mut app, &ctx, "Use month-end");
    assert_eq!(app.draft.as_ref().unwrap().item.day, 31);
    app.draft.as_mut().unwrap().item.day = day();
    click(&mut app, &ctx, "Save entry");
    let mut app = App::new(dir.path().into());
    assert_eq!(app.b.available(now()), 0);
    assert_eq!(app.b.available(now() + 1), 5000000);
    let next = date(now() + 1).format("%b");
    click(&mut app, &ctx, &format!("Set up {next} budget"));
    assert_eq!((app.page, app.m), (3, now() + 1));
    let draft = app.draft.as_ref().unwrap();
    assert_eq!(draft.item.kind, "Budget");
    assert_eq!(draft.item.start, now() + 1);
    let app = App::new(dir.path().into());
    assert_eq!(app.b.payday(chrono::Local::now().date_naive()), None);
}

#[test]
fn every_entry_survives_restart_and_appears_on_its_board() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::new(dir.path().into());
    let month = parse("2032-01").unwrap();
    let cases = [
        (1, "Income"),
        (2, "Expense"),
        (3, "Budget"),
        (4, "Goal"),
        (4, "Emergency"),
        (4, "Saving"),
        (5, "Bill"),
        (5, "Subscription"),
        (5, "Loan"),
        (6, "Lent"),
        (6, "Borrowed"),
        (9, "Wish"),
    ];
    for (page, kind) in cases {
        app.m = month - 1;
        add(&mut app, kind, &format!("Test {kind}"), "2032-01");
        assert_eq!(app.m, month);
        assert!(app.msg.contains(NAV[page]));
    }
    app.quick_start();
    let draft = app.draft.as_mut().unwrap();
    draft.item.name = "Test Quick Spend".into();
    draft.item.note = "Test purchase".into();
    draft.fields[0] = "30".into();
    app.apply_edit(1);
    assert!(app.msg.contains("Expenses"));
    let mut app = App::new(dir.path().into());
    assert_eq!(app.b.rows.len(), cases.len() + 1);
    let ctx = Context::default();
    design::fonts(&ctx);
    for m in [month, month - 1] {
        app.m = m;
        app.all_entries = m != month;
        for (page, kind) in cases.into_iter().chain([(2, "Quick Spend")]) {
            app.page = page;
            render(&mut app, &ctx, vec![]);
            position(&render(&mut app, &ctx, vec![]), &format!("Test {kind}"));
        }
    }
}

#[test]
fn failed_write_does_not_move_the_month_or_claim_success() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::new(dir.path().into());
    let month = app.m;
    app.add_item("Budget");
    let e = app.draft.as_mut().unwrap();
    e.item.name = "Travel".into();
    e.fields[0] = "100".into();
    e.fields[4] = "2032-01".into();
    fs::write(dir.path().join("Finance.json"), b"{}").unwrap();
    app.apply_edit(1);
    assert_eq!(app.m, month);
    assert!(app.msg.contains("changed outside"));
    assert!(app.draft.is_some() && app.b.rows.is_empty());
    assert_eq!(fs::read(dir.path().join("Finance.json")).unwrap(), b"{}");
}

#[test]
fn skipped_and_settled_items_do_not_create_phantom_occurrences() {
    let m = parse("2031-11").unwrap();
    let mut item = Item {
        start: m,
        every: 12,
        kind: "Income".into(),
        ..Default::default()
    };
    item.skip.insert(m);
    assert_eq!(item.first_active_month(), Some(m + 12));
    item.end = m + 11;
    assert_eq!(item.first_active_month(), None);
    item.kind = "Loan".into();
    item.every = 1;
    assert_eq!(item.first_active_month(), None);
    item.paid.insert(m + 2);
    assert_eq!(item.first_active_month(), Some(m + 2));
}
