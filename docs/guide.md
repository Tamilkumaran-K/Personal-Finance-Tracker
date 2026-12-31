# My Finance user guide

Track income, expenses, budgets, bills and savings goals on your PC. My Finance runs on **64-bit Windows only** and stores your records locally. No account is required. You can manage your finances offline.

**[Download My-Finance.exe for Windows x64](https://github.com/Tamilkumaran-K/Personal-Finance-Tracker/releases/latest/download/My-Finance.exe)** · [All releases and checksums](https://github.com/Tamilkumaran-K/Personal-Finance-Tracker/releases) · [Contribute](../CONTRIBUTING.md)

1. Close any running copy of My Finance. If you already use the app, export a backup from Settings first.
2. Download and run **My-Finance.exe**. It installs for your Windows user and opens the app. Windows may warn you because the executable is unsigned.
3. Use **My Finance** in the Start menu from now on. You can delete the downloaded file. Running a saved older installer can replace a newer version.

## Updates

If you use version 1.5 or earlier, run the new download once. Your existing records load from the same Windows profile. There is no need to uninstall, import or set up a new account.

Starting with **v1.6.0**, My Finance checks this repository's latest stable release at launch. Choose **Update and restart** to download it or **Later** to keep working. You can also use **Settings → Check for updates**. Finish saving open edits before restarting.

The app checks the file size and SHA-256 digest reported by GitHub before replacing the installed program. If Windows cannot start the replacement, the app tries to restore the old executable. Updates leave your data, history, backups, PIN and startup preference in place. Update checks contact GitHub with the app version and standard network information. They never send your financial records. If GitHub is unavailable, you can keep working offline and retry in Settings.

## Viewing saved entries

Use **All entries** on Overview to see records across every month and board. On Income, Expenses, Budgets, Savings & goals, Bills & loans, Lent & borrowed or Simulator & wishes, the list includes only that board’s entries. Search by name, type or note. Entries are sorted by start month, newest first.

Choose **This month** to return to your selected month. A **View** link takes you to the first active month of an entry. A fully skipped schedule or a loan with no outstanding principal may have no active month. You can still edit it in All entries.

For a recurring entry, use the monthly view to skip an occurrence or end the series. Removing an entry from All entries removes the whole series after confirmation. A paid bill also contributes to Expenses, but the original record stays in Bills & loans.

When you save an entry, the confirmation identifies the board and month. The displayed month changes if the saved entry belongs to another month. Earlier income can still affect total savings after its month has passed.

## Salary and savings

In **Income**, select **Monthly** and set the credit day. **Use month-end** chooses day 31, which moves to the last day in shorter months. The schedule appears in All entries and the calendar. Monthly income enters totals and reports only when the local credit date arrives.

**Use for next month’s budget** defaults to on for monthly income, including existing monthly entries. Turn it off for income you spend in the same month. One-time and yearly income default to the month received. Editing the switch changes the whole series, including earlier months.

| Date | What happens with a month-end salary |
| --- | --- |
| December 30 | The upcoming payment is scheduled. It adds nothing to income or spending funds. |
| December 31 | The credit appears in December income. The app sets it aside for January and offers to open a January budget. |
| January 1 | January’s spending funds include December pay. The next salary is still pending. |
| January 31 | The January credit funds February. It does not increase January’s spending allowance. |

The reminder is based on your schedule. Check your bank before spending. It appears in the unlocked app when due, including on the next launch if the app was closed. **Dismiss** or **Set up budget** acknowledges that occurrence. If a payment does not arrive, skip it in the Income board. Use a one-time entry to record the actual date and choose its budget month.

### Add money you already saved

* Use **Savings & goals → Edit opening savings** for the amount you held before your first tracked month.
* Use **Add savings** for a named balance or separate deposit, with the month it became available. It counts once from that month onward. Exclude any amount already in opening savings or recorded income.
* Use **Add goal** or **Emergency fund** to earmark part of your total. Assigning money to a goal does not add it to savings again.

### At month-end

The app matches expenses with category names. A ₹5,000 travel limit with ₹3,000 spent leaves ₹2,000. If enough cash remains after other expenses and outstanding bills, the app holds that ₹2,000 out of savings until the first day of the next month. It then includes the money in savings once. A budget limit alone cannot create savings.

Monthly savings equal the funds for that month, less expenses, outstanding bills and pending budget money, plus separate savings deposits. Actual income and money available for spending can differ. Excel and CSV reports break out prior pay, funds held for next month, deposits, unpaid bills and budget amounts. Closed months recalculate if you correct old entries. Nothing is transferred between bank accounts.

## Quick Spend

On Overview, select the purchase month and click + Quick Spend. Enter a description and amount, or try “Spent 10k on dresses”. A single number in a sentence can fill the amount. Check it before saving, especially if the description includes quantities. Choose the day and verify the suggested category. You can type your own or select an active budget. Suggestions use offline keyword matching and existing names. They can miss uncommon descriptions.

The preview shows how much fits the matching budget, then unallocated income, the planned savings contribution for that month, and prior unallocated savings. Category budgets are limits on the same cash. Unused limits for other categories are excluded from flexible income. Unpaid bills and later income this month are kept out of the calculation. The monthly savings target in Settings stays unchanged. Each confirmed reduction applies only to the selected month.

If needed, the app offers an emergency withdrawal. It starts off. Enabling it and saving reduces emergency allocations in list order, up to the amount shown. A remaining uncovered amount can still be logged because the purchase may have already happened. Savings can become negative or fall below goal allocations. Other goals are never debited automatically. No money is moved between bank accounts.

Saving creates one expense for the full purchase. The category can show an overrun even when another source covers it. The daily allowance uses monthly cash flow and stays at zero during a shortfall. The overall target date uses closing savings and the configured monthly savings target. Without a monthly target it uses average net income after bills across recorded months in the last six, excluding Quick Spend from the recurring pace. Individual goals keep their own contribution schedules.

Analytics shows six months of unexpected spending. Expenses shows the saved split. Editing a Quick Spend entry recalculates its split using current information, so approve any emergency use again. Deleting the entry releases the monthly reduction and restores any emergency withdrawals to funds that still exist. Editing unrelated budgets later does not rewrite historical splits. Export a backup before updating. Use 1.5 or newer for future saves to keep the new information.

## First use

1. In Settings, enter opening savings as of the beginning of your earliest recorded month. Set the total savings target, monthly amount to reserve and monthly essentials. If migrating, import your existing records first.
2. In Income and Expenses, add your own named entries. Use one-time, monthly or annual frequency. Name multiple expenses alike to group them in Analytics. A same-named budget sets the spending limit for that group.
3. Select a month with the chevrons. Click the month name to return to today. Scheduled entries are computed for each month even when the app is closed. Editing changes a whole series. To change only one occurrence, skip that month and add a one-time amount.
4. For unpaid commitments use Bills & loans. Marking one paid posts it to expenses. Do not also enter it as an expense. Keep loan principal current manually. A 31st due date moves to the last day of shorter months. Calendar and overdue reminders appear inside the app.
5. Available to spend starts with this month’s funds and subtracts expenses, unpaid scheduled bills and the monthly savings reserve. It includes amounts you can spend inside your category budgets. The per-day estimate includes today. Future expenses are projections. Monthly pay that has not reached its credit date is excluded.
6. Goal allocations and personal lending balances are separate from cash flow. Update the saved amount, outstanding principal and cumulative repayments as they change. These are current values, not historical snapshots. Set up an Emergency goal to measure its coverage against monthly essentials.
7. The simulator compares a purchase and signed changes in monthly income and expenses against a constant monthly surplus. Estimates assume no growth or interest on savings. Reports exports Excel, CSV and PDF into Reports. Re-exporting the same period replaces its reports.

## Data and recovery

The data file lives at %LOCALAPPDATA%\My Finance\Finance.json. Each save keeps the previous file in History, retaining up to 100 revisions. The app checks for changes from other windows before writing. Use one window at a time.

Use Settings > Export backup, then copy the backup elsewhere, ideally to a separate drive. Clearing browser history has no effect on the app. Deleting local files, Windows profile loss, disk failure and malware can still cause data loss. The PIN and optional Windows Hello are screen locks only. Local JSON, backups and exported reports are not encrypted. Windows Hello availability depends on Windows configuration. Keep your PIN private.

To migrate from the web app, use its Settings > Export backup. In desktop Settings, drop the JSON or paste the full file path, then Review backup and Restore and replace. Import replaces records. Back up first. It does not sync. Import only files you trust. Old monthly amounts are imported as individual monthly totals to avoid duplicating income. Configure new recurring entries from the next month. Prior paid bill occurrences are excluded from the schedule to avoid double counting. Undated expenses appear separately. Check balances and outstanding bills after import. Empty category names without amounts are not carried over.

## Source and verification

The app uses Rust and egui with native OpenGL rendering. See [CONTRIBUTING.md](../CONTRIBUTING.md) for Windows build instructions, tests and the release process. Contributions are welcome under the [MIT license](../LICENSE). Inter is distributed under the [SIL Open Font License](../fonts/OFL.txt).

To verify a download, run `Get-FileHash .\My-Finance.exe -Algorithm SHA256` in PowerShell in the download folder. Compare the result with the matching release's `My-Finance.exe.sha256` file.

## Desktop controls

Add, Edit and Remove open over the current page. Use the two Add shortcuts on Overview for income or expenses, or select the figure to open its list. You can also open savings setup without leaving Overview. Confirm a form with Save entry or Save amounts. Cancel, ×, Escape or a click on the dimmed page discards unsaved changes. If a month picker is open, Escape dismisses it first. Short windows scroll inside the form while actions stay in view.

The app uses the dark theme only. It ignores the old appearance preference and continues to use the same data file. The popup fades in and lifts over 160 milliseconds.

## Other features

The savings banner stays on Overview. Each section now has its own summary or workspace. Choose a date from the month grid in a form. Use the arrows to change years and Clear to remove an optional date. The calendar starts on Sunday. Hover over a date for the complete list. Scroll to reach more entries or controls in short windows.

Use the eye icon to hide figures and the pencil beside Total savings to change your targets.

## Windows installation and sign-in

The app installs in `%LOCALAPPDATA%\Programs\My Finance` and adds shortcuts in your Start menu and Startup folders. The first launch after Windows sign-in hides figures until you click the eye icon, or asks for your PIN if enabled. Windows startup policies can delay or block automatic launch. Check Settings > Apps > Startup in Windows if needed.

Turn off automatic opening in My Finance > Settings. To uninstall, disable automatic opening, close the app, remove the My Finance shortcut from the Start menu Programs folder (shell:programs), then remove the installed Programs\My Finance folder. Your data is stored separately. Never remove %LOCALAPPDATA%\My Finance unless you intend to delete your financial records.

Analytics displays the last six months including the selected month. Hover over bars, slices and points for details. Narrow windows stack the charts and use a compact sidebar. Hover over a navigation icon for its name. Scroll for longer forms, category lists and settings.
