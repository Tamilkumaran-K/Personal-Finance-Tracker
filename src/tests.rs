use crate::model::*;
fn item(k: &str, v: i64) -> Item {
    Item {
        start: now(),
        kind: k.into(),
        name: "Art".into(),
        amount: v * 100,
        every: 1,
        day: 1,
        ..Default::default()
    }
}
#[test]
fn cash_flow() {
    let mut b = Book {
        reserve: 1000000,
        rows: vec![
            item("Income", 35000),
            item("Expense", 12000),
            item("Bill", 5000),
        ],
        ..Default::default()
    };
    assert_eq!(b.available(now()), 800000);
    b.rows[2].paid.insert(now());
    assert_eq!(b.available(now()), 800000);
    assert_eq!(b.balance(now()), 1800000);
    b.rows[1].skip.insert(now() + 1);
    assert_eq!(b.balance(now() + 1), 5300000);
    b.rows[0].end = now() + 1;
    assert_eq!(b.totals(now() + 2).income, 0);
}
#[test]
fn import() {
    let b=Book::import(r#"{"start":"2026-11","opening":500,"months":{"2026-11":{"income":{"Art":900},"expenses":{"Food":200},"budget":{"Food":300}}},"goals":[{"name":"Emergency fund","saved":500,"target":3000}]}"#).unwrap();
    assert_eq!(b.balance(parse("2026-12").unwrap()), 120000);
    assert_eq!(b.fund(now()), 50000);
    assert!(Book::import("{}").is_err());
}
#[test]
fn reports_and_backups() {
    let dir = std::env::temp_dir().join(format!("finance-test-{}", std::process::id()));
    let mut b = Book::default();
    save(&dir, &b).unwrap();
    b.rows.push(item("Income", 1200));
    save(&dir, &b).unwrap();
    assert_eq!(std::fs::read_dir(dir.join("History")).unwrap().count(), 1);
    assert_eq!(
        Book::import(&std::fs::read_to_string(dir.join("Finance.json")).unwrap())
            .unwrap()
            .totals(now())
            .income,
        120000
    );
    crate::report::export(&b, now(), true, &dir).unwrap();
    crate::report::export(&b, now(), false, &dir).unwrap();
    if std::env::var_os("KEEP_EXAMPLE").is_none() {
        std::fs::remove_dir_all(dir).unwrap();
    }
}
#[test]
fn rupees() {
    assert_eq!(money(123456789), "₹12,34,567.89");
    assert_eq!(amt("1,234.25"), Some(123425));
}
#[test]
fn payment_and_forecast() {
    let mut b = Book::default();
    let mut annual = item("Subscription", 400);
    annual.every = 12;
    b.rows.push(annual);
    assert_eq!(b.totals(now() + 1).due, 0);
    assert_eq!(b.totals(now() + 12).due, 40000);
    b.rows[0].paid.insert(now());
    assert_eq!(b.totals(now()).subs, 40000);
    assert_eq!(b.totals(now()).due, 0);
    let mut loan = item("Loan", 300);
    loan.extra = 500000;
    loan.end = now() + 2;
    b.rows.push(loan);
    assert_eq!(b.totals(now() + 3).emi, 0);
    assert_eq!(b.totals(now()).emi, 30000);
}

#[test]
fn quick_spend_example() {
    let m = now();
    let mut b = Book {
        opening: 7200000,
        reserve: 300000,
        target: 10000000,
        rows: vec![
            item("Income", 35000),
            item("Expense", 25000),
            item("Budget", 3000),
        ],
        ..Default::default()
    };
    b.rows[2].name = "Clothing".into();
    let txt = "Spent 10k on dresses";
    let n = crate::spending::in_sentence(txt).unwrap();
    assert_eq!(n, 1000000);
    let cat = b.suggest(m, txt);
    assert_eq!(cat, "Clothing");
    assert_eq!(b.suggest(m, "Taxi"), "Transport");
    assert_eq!(b.suggest(m, "xyz"), "Other");
    let split = b.plan(m, &cat, n, false);
    assert_eq!(
        (split.category, split.flexible, split.contribution),
        (300000, 400000, 300000)
    );
    let original = b.target_date(m);
    assert_eq!(b.available(m), 700000);
    assert_eq!(
        b.post_quick(
            Item {
                name: cat,
                start: m,
                amount: n,
                ..Default::default()
            },
            false
        ),
        split
    );
    assert_ne!(original, b.target_date(m));
    assert_eq!(b.balance(m), 7200000);
    assert_eq!(b.totals(m).spent, 3500000);
    assert_eq!(b.reserve_left(m), 0);
    assert_eq!(b.reserve_left(m + 1), 300000);
    assert_eq!(b.available(m), 0);
    assert_eq!(b.unexpected(m + 1), 0);
    assert_eq!(b.budget_left(m)["clothing"], -700000);
    assert_eq!(b.plan(m, "Clothing", 1000000, false).savings, 1000000);
    b.undo_quick(3);
    assert_eq!(b.balance(m), 8200000);
    assert_eq!(b.reserve_left(m), 300000);
}
#[test]
fn emergency_requires_consent_and_refunds() {
    let mut b = Book {
        opening: 2700000,
        rows: vec![
            item("Goal", 25000),
            item("Emergency", 20000),
            item("Emergency", 10000),
        ],
        ..Default::default()
    };
    b.rows[0].extra = 1000000;
    b.rows[1].extra = 600000;
    b.rows[2].extra = 700000;
    let m = now();
    let f = b.plan(m, "Health", 1300000, false);
    assert_eq!(
        (f.savings, f.emergency_total(), f.uncovered),
        (400000, 0, 900000)
    );
    let before = b.balance(m);
    let f = b.post_quick(item("Expense", 13000), true);
    assert_eq!(
        (f.savings, f.emergency_total(), f.uncovered),
        (400000, 900000, 0)
    );
    assert_eq!(b.fund(m), 400000);
    assert_eq!(b.rows[0].extra, 1000000);
    assert_eq!(b.balance(m), before - 1300000);
    let mut copy = Book::import(&serde_json::to_string(&b).unwrap()).unwrap();
    copy.rows.swap(0, 1);
    copy.undo_quick(3);
    assert_eq!(copy.fund(m), 1300000);
    assert_eq!(copy.balance(m), before);
    let f = copy.post_quick(item("Expense", 21000), true);
    assert_eq!(f.uncovered, 400000);
    assert_eq!(copy.fund(m), 0);
}
#[test]
fn protected_budget_and_bills() {
    let mut b = Book {
        opening: 300000,
        rows: vec![
            item("Income", 13000),
            item("Bill", 3000),
            item("Budget", 7000),
        ],
        ..Default::default()
    };
    let m = now();
    let mut e = item("Expense", 6000);
    e.name = "Clothing".into();
    let f = b.post_quick(e, true);
    assert_eq!((f.flexible, f.savings), (300000, 300000));
    assert_eq!(b.plan(m, "Misc", 100000, false).uncovered, 100000);
    b.rows.push(item("Budget", 2000));
    let f = b.post_quick(item("Expense", 8000), false);
    assert_eq!(f.lines().iter().map(|x| x.1).sum::<i64>(), 800000);
    assert_eq!(b.budget_used(m, 2), 700000);
    assert_eq!(b.budget_used(m, 4), 100000);
    assert_eq!(b.totals(m).due, 300000);
}
