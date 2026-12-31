use crate::model::*;
use std::{fs, path::Path};
pub fn export(b: &Book, m: i32, year: bool, dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let months = if year {
        m / 12 * 12..m / 12 * 12 + 12
    } else {
        m..m + 1
    };
    let name = if year {
        (m / 12).to_string()
    } else {
        date(m).format("%Y-%m").to_string()
    };
    let mut wb = rust_xlsxwriter::Workbook::new();
    let sheet = wb.add_worksheet();
    sheet.set_name("Summary")?;
    let headers = [
        "Month",
        "Income",
        "Expenses",
        "Savings",
        "Closing savings",
        "From prior pay",
        "For next month",
        "Personal deposits",
        "Unpaid bills",
        "Budget pending",
        "Budget saved",
    ];
    let mut csv = headers.join(",") + "\r\n";
    let mut lines = vec![
        format!("My Finance    /    {name}    /    INR"),
        String::new(),
        format!(
            "{:<16}{:>14}{:>14}{:>14}{:>14}",
            "Month", "Income", "Expenses", "Savings", "Closing"
        ),
    ];
    for (i, h) in headers.iter().enumerate() {
        sheet
            .write_string(0, i as u16, *h)?
            .set_column_width(i as u16, 20)?;
    }
    let mut a = 0;
    let mut e = 0;
    let mut saved = 0;
    for (i, k) in months.clone().enumerate() {
        let t = b.totals(k);
        a += t.income;
        e += t.spent;
        saved += t.saved();
        sheet.write_string(i as u32 + 1, 0, label(k))?;
        csv += &label(k);
        let mut line = format!("{:<16}", label(k));
        for (j, v) in [
            t.income,
            t.spent,
            t.saved(),
            b.balance(k),
            t.carried_in,
            t.held_for_next,
            t.deposits,
            t.due,
            t.pending_budget,
            t.funded_remainder() - t.pending_budget,
        ]
        .into_iter()
        .enumerate()
        {
            sheet.write_number(i as u32 + 1, j as u16 + 1, v as f64 / 100.)?;
            csv += &format!(",{}", dec(v));
            if j < 4 {
                line += &format!("{:>14}", dec(v));
            }
        }
        csv += "\r\n";
        lines.push(line);
    }
    lines.push(String::new());
    lines.push(format!(
        "Income {}    Expenses {}    Savings {}",
        dec(a),
        dec(e),
        dec(saved)
    ));
    lines.push("Income follows payday. Savings follow the spending month.".into());
    lines.push("Savings include deposits and exclude unpaid bills and open budgets.".into());
    let sheet = wb.add_worksheet();
    sheet.set_name("Breakdown")?;
    for (i, h) in ["Month", "Type", "Name", "Amount (INR)"].iter().enumerate() {
        sheet
            .write_string(0, i as u16, *h)?
            .set_column_width(i as u16, 28)?;
    }
    let mut i = 1;
    for k in months {
        for r in b.rows.iter().filter(|r| {
            r.posted(k)
                && (r.kind == "Income"
                    || r.out(k) > 0
                    || r.kind == "Budget"
                    || r.kind == "Saving" && r.start == k)
        }) {
            sheet
                .write_string(i, 0, label(k))?
                .write_string(i, 1, &r.kind)?
                .write_string(i, 2, &r.name)?
                .write_number(i, 3, r.amount as f64 / 100.)?;
            i += 1;
        }
    }
    fs::create_dir_all(dir)?;
    wb.save(dir.join(format!("{name}.xlsx")))?;
    fs::write(dir.join(format!("{name}.csv")), csv)?;
    let mut stream = "BT /F1 10 Tf 48 770 Td 22 TL ".to_string();
    for l in lines {
        stream += &format!("({l}) Tj T* ")
    }
    stream += "ET";
    let mut pdf = "%PDF-1.4\n".to_string();
    let mut offsets = vec![];
    for obj in ["<< /Type /Catalog /Pages 2 0 R >>".into(),"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),"<< /Type /Page /Parent 2 0 R /Resources << /Font << /F1 4 0 R >> >> /MediaBox [0 0 612 792] /Contents 5 0 R >>".into(),"<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>".into(),format!("<< /Length {} >>\nstream\n{stream}\nendstream",stream.len())]{offsets.push(pdf.len());pdf+=&format!("{} 0 obj\n{obj}\nendobj\n",offsets.len());}
    let pos = pdf.len();
    pdf += "xref\n0 6\n0000000000 65535 f \n";
    for o in offsets {
        pdf += &format!("{o:010} 00000 n \n")
    }
    pdf += &format!("trailer\n<< /Root 1 0 R /Size 6 >>\nstartxref\n{pos}\n%%EOF\n");
    fs::write(dir.join(format!("{name}.pdf")), pdf)?;
    Ok(())
}
