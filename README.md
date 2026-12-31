<h1 align="center">My Finance</h1>

<p align="center">
  Plan your month, track spending and see how much you can save.<br>
  A free, offline personal finance app for <strong>Windows x64</strong>. No account required.
</p>

<p align="center">
  <a href="https://github.com/Tamilkumaran-K/Personal-Finance-Tracker/releases/latest/download/My-Finance.exe"><img src="docs/download.svg" width="296" alt="Download My-Finance.exe for Windows x64"></a>
</p>

<p align="center">
  <a href="https://github.com/Tamilkumaran-K/Personal-Finance-Tracker/releases/latest">Latest release &amp; checksums</a> &nbsp; · &nbsp;
  <a href="docs/guide.md">User guide</a> &nbsp; · &nbsp;
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

![My Finance Overview with sample savings, income, expenses and a monthly plan in rupees](docs/overview.png)

## Get started

1. **[Download My-Finance.exe](https://github.com/Tamilkumaran-K/Personal-Finance-Tracker/releases/latest/download/My-Finance.exe)** and run it once. The app installs for your Windows user. Windows may show a warning because the executable is unsigned.
2. **Open Settings** and enter your opening savings and monthly savings target. If you already have records on this PC, the app loads them automatically.
3. **Add your first income and expense.** Choose Once, Monthly or Yearly. To track a spending limit, give the budget and expense the same category name.

After installation, open **My Finance** from the Start menu. You can delete the downloaded installer.

## Plan around payday

If December’s salary pays for January, select **Monthly → Use month-end** in Income. Leave **Use for next month’s budget** on. The app counts your salary on its scheduled date and offers to set up January’s budget. This reminder uses the schedule you entered. The app has no bank connection.

In **Savings & goals**, choose **Edit opening savings** for your starting balance or **Add savings** for money you’ve saved separately. Unspent category money moves into savings when the month closes. [See how the amounts are calculated](docs/guide.md#salary-and-savings).

## Find any entry

Choose **All entries** on Overview to search every board and month. On an individual board like Income or Budgets, the same button searches just that board. Select a month link to open the entry in context.

A one-time payment appears in its own month. A recurring budget starts in the month you choose. All entries shows each saved series once, so you can find it without changing your monthly totals.

<details>
<summary><strong>Preview the searchable list</strong></summary>

![All entries showing the search box, dates, entry types and edit controls](docs/all-entries.png)

</details>

*Both previews use fictional data.*

## What you can do

| Task | Where to go |
| --- | --- |
| Check what’s left to spend today after bills and planned savings | **Overview** |
| Log an unexpected purchase and see how it affects your plan | **Quick Spend** |
| Set category limits and track progress toward a goal | **Budgets** and **Savings & goals** |
| Review due dates, mark bills paid and track repayments | **Calendar**, **Bills & loans** and **Lent & borrowed** |
| Compare six months of spending or try a purchase before committing | **Analytics** and **Simulator & wishes** |
| Export your figures to Excel, CSV or PDF | **Reports** |

## Updates and backups

Starting with v1.6.0, the app checks GitHub at launch. Choose **Update and restart** when prompted, or use **Settings → Check for updates**. Older versions need a one-time manual download. Close the old app first. Updates keep your records and preferences on the same PC.

Your data lives in `%LOCALAPPDATA%\My Finance\Finance.json`. The app keeps up to 100 earlier revisions. Use **Settings → Export backup** and keep a copy on a separate drive.

> [!IMPORTANT]
> Your PIN and Windows Hello lock the app. The local data file, backups and reports are unencrypted. Keep them private.

[Read the guide](docs/guide.md) for calculations, restore instructions, startup settings and uninstall steps.

## Contribute

Built with Rust and egui. [Report a bug](https://github.com/Tamilkumaran-K/Personal-Finance-Tracker/issues/new) or follow the [Windows build and contribution guide](CONTRIBUTING.md) to open a pull request. Use fictional figures in public reports.

[MIT license](LICENSE) · [Inter font license](fonts/OFL.txt) · [Windows builds](https://github.com/Tamilkumaran-K/Personal-Finance-Tracker/actions/workflows/windows.yml)
