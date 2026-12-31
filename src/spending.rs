use crate::model::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The split describes a single Expense. It never posts additional cash-flow rows.
#[derive(Default, Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Funding {
    pub category: i64,
    pub flexible: i64,
    pub contribution: i64,
    pub savings: i64,
    pub emergency: Vec<(u64, i64)>,
    pub uncovered: i64,
}
impl Funding {
    pub fn emergency_total(&self) -> i64 {
        self.emergency.iter().map(|v| v.1).sum()
    }
    pub fn lines(&self) -> [(&'static str, i64); 6] {
        [
            ("Category budget", self.category),
            ("Unallocated this month", self.flexible),
            ("Monthly savings contribution", self.contribution),
            ("Unallocated savings", self.savings),
            ("Emergency fund", self.emergency_total()),
            ("Uncovered", self.uncovered),
        ]
    }
}
pub fn amount(text: &str) -> Option<i64> {
    let s = text.trim().trim_start_matches('₹').trim().to_lowercase();
    let (v, mult) = if let Some(n) = s.strip_suffix('k') {
        (n, 1000.)
    } else {
        (s.as_str(), 1.)
    };
    let n = v.replace(',', "").parse::<f64>().ok()? * mult;
    if !n.is_finite() || n <= 0. || n > 1e11 {
        return None;
    }
    let result = (n * 100.).round() as i64;
    (result > 0).then_some(result)
}
pub fn in_sentence(text: &str) -> Option<i64> {
    let mut matches = text
        .split_whitespace()
        .filter_map(|w| amount(w.trim_matches(|c| matches!(c, ',' | '.' | '!' | '?' | ';'))));
    let result = matches.next()?;
    matches.next().is_none().then_some(result)
}
const GROUPS:&[(&str,&str)]=&[
 ("Clothing","clothing clothes dress dresses shirt shirts tshirt trousers jeans shoes saree kurta apparel footwear fashion outfits outfit"),
 ("Groceries","grocery groceries milk vegetables fruit rice supermarket"),
 ("Dining","dining restaurant lunch breakfast dinner swiggy zomato cafe coffee takeaway"),
 ("Transport","transport travel uber auto ola cab taxi bus petrol diesel fuel train metro"),
 ("Health","medical medicine medicines health healthcare pharmacy hospital doctor dentist"),
 ("Electronics","electronics computer phone laptop headphones charger"),
 ("Entertainment","entertainment movies movie cinema concert games"),
 ("Home","home furniture appliance appliances household"),
 ("Repairs","repair repairs service plumbing maintenance"),
 ("Education","education books tuition course courses college"),
 ("Gifts","gift gifts birthday"),
 ("Food","food snacks"),
 ("Shopping","shopping amazon flipkart"),
];
fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
}
fn group(s: &str) -> Option<&'static str> {
    GROUPS
        .iter()
        .find(|(_, list)| words(s).any(|word| list.split_whitespace().any(|k| word == k)))
        .map(|g| g.0)
}
fn key(s: &str) -> String {
    s.trim().to_lowercase()
}
impl Book {
    pub fn suggest(&self, m: i32, text: &str) -> String {
        let s = key(text);
        if s.is_empty() {
            return String::new();
        }
        let g = group(&s);
        let mut best = (0, String::new());
        for r in self
            .rows
            .iter()
            .filter(|r| r.active(m) && matches!(r.kind.as_str(), "Budget" | "Expense"))
        {
            let name = key(&r.name);
            if name.is_empty() {
                continue;
            }
            let score = if name == s {
                6
            } else if words(&name).any(|k| k.len() >= 3 && words(&s).any(|w| k == w)) {
                5
            } else if g.is_some() && group(&name) == g {
                4
            } else if matches!(
                (g, group(&name)),
                (Some("Clothing" | "Electronics"), Some("Shopping"))
                    | (Some("Dining" | "Groceries"), Some("Food"))
            ) {
                2
            } else {
                continue;
            };
            let rank = score + if r.kind == "Budget" { 8 } else { 0 };
            if rank > best.0 {
                best = (rank, r.name.clone())
            }
        }
        if best.0 > 0 {
            best.1
        } else {
            g.unwrap_or("Other").to_string()
        }
    }
    pub fn unexpected(&self, m: i32) -> i64 {
        self.rows
            .iter()
            .filter(|r| r.quick.is_some() && r.active(m))
            .map(|r| r.out(m))
            .sum()
    }
    pub fn reserve_left(&self, m: i32) -> i64 {
        let used: i64 = self
            .rows
            .iter()
            .filter(|r| r.active(m))
            .filter_map(|r| r.quick.as_ref())
            .map(|f| f.contribution)
            .sum();
        (self.reserve - used).max(0)
    }
    pub fn budget_used(&self, m: i32, index: usize) -> i64 {
        let r = &self.rows[index];
        let name = key(&r.name);
        let mut used = 0;
        let mut previous = 0;
        let mut more = false;
        for (i, x) in self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, x)| x.active(m) && key(&x.name) == name)
        {
            used += x.out(m);
            if x.kind == "Budget" {
                if i < index {
                    previous += x.amount;
                }
                if i > index {
                    more = true;
                }
            }
        }
        let share = (used - previous).max(0);
        if more {
            share.min(r.amount)
        } else {
            share
        }
    }
    pub fn budget_left(&self, m: i32) -> BTreeMap<String, i64> {
        let mut left = BTreeMap::new();
        for r in self.rows.iter().filter(|r| r.active(m)) {
            let delta = if r.kind == "Budget" {
                r.amount
            } else {
                -r.out(m)
            };
            if delta != 0 {
                *left.entry(key(&r.name)).or_default() += delta;
            }
        }
        left
    }
    // A stable fund key lets edits and removals reverse an approved withdrawal
    // even after other entries are renamed, removed or reordered.
    fn assign_keys(&mut self) {
        let mut next = self
            .rows
            .iter()
            .map(|r| r.fund_id)
            .chain(
                self.rows
                    .iter()
                    .filter_map(|r| r.quick.as_ref())
                    .flat_map(|f| f.emergency.iter().map(|x| x.0)),
            )
            .max()
            .unwrap_or(0);
        for r in &mut self.rows {
            if r.kind == "Emergency" && r.fund_id == 0 {
                next += 1;
                r.fund_id = next;
            }
        }
    }
    pub fn undo_quick(&mut self, index: usize) {
        if let Some(split) = self.rows.remove(index).quick {
            for (id, value) in split.emergency {
                if let Some(r) = self
                    .rows
                    .iter_mut()
                    .find(|r| r.kind == "Emergency" && r.fund_id == id)
                {
                    r.extra += value;
                }
            }
        }
    }
    pub fn plan(&self, m: i32, name: &str, amount: i64, allow: bool) -> Funding {
        let mut budgets = self.budget_left(m);
        let cap = budgets.remove(&key(name)).unwrap_or(0).max(0);
        let other: i64 = budgets.values().map(|x| (*x).max(0)).sum();
        let reserve = self.reserve_left(m);
        let cash = self.available(m) + reserve;
        let liquid = (self.balance(m - 1) + self.totals(m).deposits + cash).max(0);
        let goals: i64 = self
            .rows
            .iter()
            .filter(|r| r.active(m) && r.target())
            .map(|r| r.extra)
            .sum();
        let free = (liquid - goals).max(0);
        // Money already drawn from prior savings must not be offered a second time
        // when there are still funds earmarked for other categories this month.
        let drawn: i64 = self
            .rows
            .iter()
            .filter(|r| r.active(m))
            .filter_map(|r| r.quick.as_ref())
            .map(|f| f.savings + f.emergency_total())
            .sum();
        let monthly = (cash + drawn).clamp(0, free);
        let mut left = amount;
        let mut take = |limit: i64| {
            let v = left.min(limit.max(0));
            left -= v;
            v
        };
        let mut f = Funding::default();
        // A category limit is a slice of monthly cash, not another asset.
        f.category = take(cap.min((monthly - reserve).max(0)));
        f.flexible = take(monthly - reserve - cap - other);
        f.contribution = take((monthly - f.category - f.flexible - other).min(reserve));
        f.savings = take(free - monthly);
        let mut accessible = (liquid - (goals - self.fund(m))).max(0);
        if allow {
            for r in self
                .rows
                .iter()
                .filter(|r| r.kind == "Emergency" && r.active(m))
            {
                let used = take(r.extra.min(accessible));
                if used > 0 {
                    f.emergency.push((r.fund_id, used));
                    accessible -= used;
                }
            }
        }
        f.uncovered = left;
        f
    }
    pub fn preview_base(&self, index: Option<usize>) -> Self {
        let mut b = self.clone();
        if let Some(i) = index {
            b.undo_quick(i);
        }
        b.assign_keys();
        b
    }
    pub fn post_quick(&mut self, mut entry: Item, allow: bool) -> Funding {
        self.assign_keys();
        let split = self.plan(entry.start, &entry.name, entry.amount, allow);
        for &(id, n) in &split.emergency {
            if let Some(row) = self
                .rows
                .iter_mut()
                .find(|r| r.kind == "Emergency" && r.fund_id == id)
            {
                row.extra -= n;
            }
        }
        entry.kind = "Expense".into();
        entry.quick = Some(split.clone());
        entry.every = 0;
        self.rows.push(entry);
        split
    }
    pub fn target_date(&self, m: i32) -> String {
        if self.target <= 0 {
            return "No target set".into();
        }
        let gap = self.target - self.balance(m);
        if gap <= 0 {
            return "Reached".into();
        }
        // Keep the one-off purchase in the balance without repeating it each month.
        let (mut sum, mut count) = (0, 0);
        for k in m - 5..=m {
            let t = self.totals(k);
            let one = self.unexpected(k);
            if t.funds() + t.spent - one + t.due > 0 {
                sum += t.net() + one - t.due;
                count += 1;
            }
        }
        let pace = if self.reserve > 0 {
            self.reserve
        } else {
            sum / count.max(1)
        };
        if pace <= 0 {
            return "No positive pace".into();
        }
        let months = (gap - 1) / pace + 1;
        if months > 1200 {
            return "Over 100 years".into();
        }
        date(m + months as i32).format("%b %Y").to_string()
    }
}
