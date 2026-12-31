use crate::model::*;
fn item(k: &str, v: i64) -> Item {
    Item {
        start: now(),
        kind: k.into(),
        name: "Art".into(),
        amount: v * 100,
        every: 1,
        // Same-month income for cash-flow and purchase allocation fixtures.
        spend_next: (k == "Income").then_some(false),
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
    assert_eq!(b.totals(now() + 1).income, 0);
    // Next month's unpaid 5,000 bill is reserved before the next salary arrives.
    assert_eq!(b.balance(now() + 1), 1300000);
    b.rows[0].end = now() + 1;
    assert_eq!(b.totals(now() + 2).income, 0);
}

fn monthly_pay(start: i32) -> Item {
    Item {
        kind: "Income".into(),
        name: "Salary".into(),
        start,
        every: 1,
        day: 31,
        amount: 5000000,
        ..Default::default()
    }
}

#[test]
fn december_pay_funds_january_only_after_payday() {
    let dec = parse("2026-12").unwrap();
    let before = date(dec + 1).pred_opt().unwrap().pred_opt().unwrap();
    let payday = date(dec + 1).pred_opt().unwrap();
    let mut b = Book {
        rows: vec![monthly_pay(dec)],
        ..Default::default()
    };
    assert_eq!(b.totals_at(dec, before).income, 0);
    assert_eq!(b.totals_at(dec + 1, before).funds(), 0);
    assert_eq!(b.payday(before), None);
    let credit = b.totals_at(dec, payday);
    assert_eq!(
        (
            credit.income,
            credit.held_for_next,
            credit.funds(),
            credit.saved()
        ),
        (5000000, 5000000, 0, 0)
    );
    assert_eq!(b.payday(payday), Some((0, dec)));
    assert_eq!(b.payday(date(dec + 1)), Some((0, dec)));
    b.rows[0].acknowledged_payday = dec;
    let b = Book::import(&serde_json::to_string(&b).unwrap()).unwrap();
    assert_eq!(b.payday(date(dec + 1)), None);
    let jan = b.totals_at(dec + 1, date(dec + 1));
    assert_eq!(
        (jan.income, jan.funds(), jan.held_for_next),
        (0, 5000000, 0)
    );
    assert_eq!(b.totals_at(dec + 2, date(dec + 1)).funds(), 0);
    let jan31 = date(dec + 2).pred_opt().unwrap();
    assert_eq!(b.payday(jan31), Some((0, dec + 1)));
    let jan = b.totals_at(dec + 1, jan31);
    assert_eq!(
        (jan.income, jan.funds(), jan.held_for_next),
        (5000000, 5000000, 5000000)
    );
    assert_eq!(b.totals_at(dec + 2, jan31).funds(), 5000000);
    assert_eq!(b.balance_at(dec + 1, jan31), 5000000);
}

#[test]
fn payday_handles_short_months_skips_and_last_credit() {
    for feb in [parse("2027-02").unwrap(), parse("2028-02").unwrap()] {
        let last = date(feb + 1).pred_opt().unwrap();
        let mut b = Book {
            rows: vec![monthly_pay(feb)],
            ..Default::default()
        };
        assert_eq!(b.totals_at(feb, last.pred_opt().unwrap()).income, 0);
        assert_eq!(b.totals_at(feb, last).income, 5000000);
        b.rows[0].end = feb;
        assert_eq!(b.totals_at(feb + 1, last).funds(), 5000000);
        assert_eq!(b.totals_at(feb + 2, date(feb + 3)).funds(), 0);
        b.rows[0].skip.insert(feb);
        assert_eq!(b.totals_at(feb + 1, last).funds(), 0);
        assert_eq!(b.payday(last), None);
        b.rows[0].skip.clear();
        b.rows[0].spend_next = Some(false);
        assert_eq!(b.totals_at(feb, last).funds(), 5000000);
        assert_eq!(b.totals_at(feb + 1, last).funds(), 0);
    }
}

#[test]
fn unspent_budget_moves_to_savings_once_even_after_reopening() {
    let jan = parse("2027-01").unwrap();
    let mut b = Book {
        opening: 700000,
        rows: vec![monthly_pay(jan - 1)],
        ..Default::default()
    };
    for (kind, value) in [
        ("Saving", 3000),
        ("Budget", 30000),
        ("Expense", 22000),
        ("Bill", 2000),
    ] {
        b.rows.push(Item {
            kind: kind.into(),
            start: jan,
            amount: value * 100,
            ..Default::default()
        });
    }
    let t = b.totals_at(jan, date(jan));
    assert_eq!(
        (t.deposits, t.funds(), t.pending_budget),
        (300000, 5000000, 800000)
    );
    assert_eq!(b.balance_at(jan, date(jan)), 2800000);
    let closed = date(jan + 1);
    assert_eq!(b.balance_at(jan, closed), 3600000);
    assert_eq!(b.totals_at(jan, closed).pending_budget, 0);
    assert_eq!(b.totals_at(jan + 1, closed).deposits, 0);
    assert_eq!(b.rows.len(), 5);
    let mut copy = Book::import(&serde_json::to_string(&b).unwrap()).unwrap();
    assert_eq!(copy.balance_at(jan, closed), 3600000);
    copy.rows[3].amount += 10000;
    assert_eq!(copy.balance_at(jan, closed), 3590000);
    copy.rows[2].amount = 100000000;
    assert_eq!(copy.totals_at(jan, date(jan)).pending_budget, 2590000);
    assert_eq!(copy.balance_at(jan, closed), 3590000);
    copy.rows.remove(0);
    assert_eq!(copy.totals_at(jan, closed).funded_remainder(), 0);
}

#[test]
fn existing_data_and_manual_savings_are_not_counted_as_salary() {
    let m = now();
    let mut b=Book::import(&format!(r#"{{"opening":300000,"rows":[{{"kind":"Income","start":{m},"amount":80000,"day":1,"every":1}}]}}"#)).unwrap();
    assert_eq!(b.totals(m).income, 80000);
    assert_eq!(b.available(m), 0);
    assert_eq!(b.available(m + 1), 80000);
    b.rows.push(Item {
        start: m,
        kind: "Saving".into(),
        amount: 250000,
        ..Default::default()
    });
    assert_eq!(b.balance(m), 550000);
    assert_eq!(b.available(m), 0);
    assert_eq!(b.plan(m, "Example", 600000, false).savings, 550000);
    assert_eq!(b.balance(m + 1), 630000);
}

#[test]
fn category_remainder_excludes_unrelated_spending_and_never_creates_cash() {
    let m = now();
    let mut b = Book {
        rows: vec![
            item("Income", 20000),
            item("Budget", 5000),
            item("Expense", 2000),
            item("Expense", 6000),
        ],
        ..Default::default()
    };
    b.rows[3].name = "Other".into();
    let t = b.totals_at(m, date(m));
    assert_eq!(t.pending_budget, 300000);
    assert_eq!(t.saved(), 900000);
    assert_eq!(b.balance_at(m, date(m + 1)), 1200000);
    b.rows[3].amount = 1800000;
    assert_eq!(b.totals_at(m, date(m)).funded_remainder(), 0);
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
    // Undo reopens the 3,000 category limit until the month closes.
    assert_eq!(b.balance(m), 7900000);
    assert_eq!(b.balance_at(m, date(m + 1)), 8200000);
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
