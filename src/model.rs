use chrono::{Datelike, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, path::Path};
pub fn now() -> i32 {
    let d = Local::now();
    d.year() * 12 + d.month0() as i32
}
pub fn day() -> u32 {
    Local::now().day()
}
pub fn date(m: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt((m / 12).clamp(1, 9999), m.rem_euclid(12) as u32 + 1, 1).unwrap()
}
pub fn days(m: i32) -> u32 {
    date(m + 1).pred_opt().unwrap().day()
}
pub fn label(m: i32) -> String {
    date(m).format("%B %Y").to_string()
}
pub fn parse(s: &str) -> Option<i32> {
    let (y, m) = s.split_once('-')?;
    let y: i32 = y.parse().ok()?;
    let m: i32 = m.parse().ok()?;
    if (1900..=2200).contains(&y) && (1..=12).contains(&m) {
        Some(y * 12 + m - 1)
    } else {
        None
    }
}
pub fn amt(s: &str) -> Option<i64> {
    let v = s.trim().replace(',', "");
    let a = v.parse::<f64>().ok()?;
    if (0.0..=1e11).contains(&a) {
        Some((a * 100.).round() as i64)
    } else {
        None
    }
}
pub fn dec(a: i64) -> String {
    if a % 100 == 0 {
        (a / 100).to_string()
    } else {
        format!("{:.2}", a as f64 / 100.)
    }
}
pub fn money(a: i64) -> String {
    let n = a.unsigned_abs();
    let s = (n / 100).to_string();
    let mut t = String::new();
    for (i, c) in s.chars().enumerate() {
        let r = s.len() - i;
        if i > 0 && r >= 3 && r % 2 == 1 {
            t.push(',')
        }
        t.push(c)
    }
    if n % 100 != 0 {
        t += &format!(".{:02}", n % 100)
    }
    format!("{}₹{}", if a < 0 { "−" } else { "" }, t)
}
#[derive(Default, Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Item {
    pub kind: String,
    pub name: String,
    pub amount: i64,
    pub extra: i64,
    pub monthly: i64,
    pub rate: i64,
    pub start: i32,
    pub end: i32,
    pub day: u32,
    pub every: i32,
    pub note: String,
    pub method: String,
    pub paid: BTreeSet<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quick: Option<crate::spending::Funding>,
    pub fund_id: u64,
    pub skip: BTreeSet<i32>,
}
impl Item {
    pub fn active(&self, m: i32) -> bool {
        if self.skip.contains(&m) || m < self.start {
            return false;
        }
        match self.kind.as_str() {
            "Goal" | "Emergency" | "Wish" | "Lent" | "Borrowed" => true,
            "Loan" if self.extra == 0 && !self.paid.contains(&m) => false,
            _ => {
                (self.end == 0 || m <= self.end)
                    && (m == self.start || self.every > 0 && (m - self.start) % self.every == 0)
            }
        }
    }
    pub fn first_active_month(&self) -> Option<i32> {
        if self.kind == "Loan" && self.extra == 0 {
            return self.paid.iter().copied().find(|&m| self.active(m));
        }
        // Only skipped occurrences can delay the first scheduled month.
        let step = self.every.max(1);
        (self.start..=26411)
            .step_by(step as usize)
            .take(self.skip.len() + 1)
            .find(|&m| self.active(m))
    }
    pub fn due(&self) -> bool {
        matches!(self.kind.as_str(), "Loan" | "Bill" | "Subscription")
    }
    pub fn remaining(&self) -> i64 {
        (self.amount - self.extra).max(0)
    }
    pub fn target(&self) -> bool {
        matches!(self.kind.as_str(), "Goal" | "Emergency")
    }
    pub fn debt(&self) -> bool {
        matches!(self.kind.as_str(), "Lent" | "Borrowed")
    }
    pub fn out(&self, m: i32) -> i64 {
        if self.kind == "Expense" || (self.due() && self.paid.contains(&m)) {
            self.amount
        } else {
            0
        }
    }
}
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    pub rows: Vec<Item>,
    pub opening: i64,
    pub target: i64,
    pub reserve: i64,
    pub essential: i64,
    pub pin: String,
    pub hello: bool,
}
#[derive(Default)]
pub struct Totals {
    pub income: i64,
    pub spent: i64,
    pub due: i64,
    pub budget: i64,
    pub emi: i64,
    pub subs: i64,
}
impl Totals {
    pub fn net(&self) -> i64 {
        self.income - self.spent
    }
}
impl Book {
    pub fn totals(&self, m: i32) -> Totals {
        let mut t = Totals::default();
        for r in self.rows.iter().filter(|r| r.active(m)) {
            if r.kind == "Income" {
                t.income += r.amount
            }
            if r.kind == "Budget" {
                t.budget += r.amount
            }
            if r.kind == "Loan" {
                t.emi += r.amount
            }
            if r.kind == "Subscription" && r.paid.contains(&m) {
                t.subs += r.amount
            }
            if r.due() && !r.paid.contains(&m) {
                t.due += r.amount
            }
            t.spent += r.out(m);
        }
        t
    }
    pub fn balance(&self, m: i32) -> i64 {
        let start = self
            .rows
            .iter()
            .map(|x| x.start)
            .filter(|&x| x >= 22800)
            .min()
            .unwrap_or(m);
        self.opening + (start..=m).map(|k| self.totals(k).net()).sum::<i64>()
    }
    pub fn available(&self, m: i32) -> i64 {
        let t = self.totals(m);
        let future: i64 = self
            .rows
            .iter()
            .filter(|x| x.kind == "Income" && x.active(m) && x.day > day() && m == now())
            .map(|x| x.amount)
            .sum();
        t.net() - future - t.due - self.reserve_left(m)
    }
    pub fn fund(&self, m: i32) -> i64 {
        self.rows
            .iter()
            .filter(|r| r.kind == "Emergency" && r.active(m))
            .map(|r| r.extra)
            .sum()
    }
    pub fn import(raw: &str) -> Result<Self, String> {
        let v: serde_json::Value = serde_json::from_str(raw).map_err(|_| "Invalid JSON")?;
        if v["rows"].is_array() {
            let b: Self = serde_json::from_value(v).map_err(|_| "Invalid backup")?;
            if b.rows
                .iter()
                .any(|r| !(22800..=26411).contains(&r.start) || r.day > 31 || r.amount < 0)
            {
                return Err("Invalid values".into());
            }
            return Ok(b);
        }
        let months = v["months"].as_object().ok_or("Unrecognised backup")?;
        let val = |x: &serde_json::Value| (x.as_f64().unwrap_or(0.) * 100.).round() as i64;
        let txt = |x: &serde_json::Value| x.as_str().unwrap_or("").to_owned();
        let mut b = Book {
            opening: val(&v["opening"]),
            target: val(&v["target"]),
            ..Default::default()
        };
        let first = parse(&txt(&v["start"])).unwrap_or(now());
        for (key, row) in months {
            let start = parse(key).ok_or("Invalid month")?;
            for (k, kind) in [
                ("income", "Income"),
                ("expenses", "Expense"),
                ("budget", "Budget"),
            ] {
                if let Some(map) = row[k].as_object() {
                    for (name, x) in map {
                        let amount = val(x);
                        if amount == 0 {
                            continue;
                        }
                        if start < first {
                            match k {
                                "income" => b.opening -= amount,
                                "expenses" => b.opening += amount,
                                _ => (),
                            }
                        }
                        let d = &row["details"][name];
                        b.rows.push(Item {
                            kind: kind.into(),
                            name: name.clone(),
                            amount,
                            start,
                            day: if k == "income" {
                                txt(&d["date"])
                                    .get(8..)
                                    .and_then(|x| x.parse().ok())
                                    .unwrap_or(0)
                            } else {
                                0
                            },
                            method: if k == "income" {
                                txt(&d["method"])
                            } else {
                                String::new()
                            },
                            note: if k == "income" {
                                txt(&d["note"])
                            } else {
                                String::new()
                            },
                            ..Default::default()
                        });
                    }
                }
            }
        }
        for k in ["goals", "bills", "loans"] {
            for x in v[k].as_array().into_iter().flatten() {
                let name = txt(&x["name"]);
                let mut r = Item {
                    name,
                    start: parse(&txt(&x["start"])).unwrap_or(now()),
                    day: x["day"].as_u64().unwrap_or(1).clamp(1, 31) as u32,
                    ..Default::default()
                };
                match k {
                    "goals" => {
                        r.kind = if r.name.to_lowercase().contains("emergency") {
                            "Emergency"
                        } else {
                            "Goal"
                        }
                        .into();
                        r.amount = val(&x["target"]);
                        r.extra = val(&x["saved"]);
                        r.monthly = val(&x["monthly"]);
                        r.end = parse(txt(&x["date"]).get(..7).unwrap_or("")).unwrap_or(0)
                    }
                    "loans" => {
                        r.kind = "Loan".into();
                        r.extra = val(&x["balance"]);
                        r.amount = val(&x["emi"]);
                        r.rate = val(&x["rate"]);
                        r.every = 1
                    }
                    _ => {
                        r.kind = if x["type"] == "Subscription" {
                            "Subscription"
                        } else {
                            "Bill"
                        }
                        .into();
                        r.amount = val(&x["amount"]);
                        r.every = match txt(&x["frequency"]).as_str() {
                            "Yearly" => 12,
                            "One-time" => 0,
                            _ => 1,
                        }
                    }
                }
                if let Some(paid) = x["paid"].as_object() {
                    for (key, value) in paid {
                        if value == true {
                            if let Some(m) = parse(key) {
                                r.paid.insert(m);
                                r.skip.insert(m);
                            }
                        }
                    }
                }
                b.rows.push(r);
            }
        }
        Ok(b)
    }
}
pub fn save(dir: &Path, b: &Book) -> Result<(), String> {
    let run = || -> std::io::Result<()> {
        fs::create_dir_all(dir.join("History"))?;
        let path = dir.join("Finance.json");
        let tmp = dir.join("Finance.new");
        let bytes = serde_json::to_vec_pretty(b)?;
        {
            use std::io::Write;
            let mut file = fs::File::create(&tmp)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
        }
        if path.exists() {
            fs::copy(
                &path,
                dir.join("History")
                    .join(format!("{}.json", Local::now().format("%Y%m%d-%H%M%S-%f"))),
            )?;
        }
        fs::rename(tmp, path)?;
        let mut history: Vec<_> = fs::read_dir(dir.join("History"))?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|s| s == "json"))
            .collect();
        history.sort();
        for p in history.iter().rev().skip(100) {
            let _ = fs::remove_file(p);
        }
        Ok(())
    };
    run().map_err(|e| e.to_string())
}
