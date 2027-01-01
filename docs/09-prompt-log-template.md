# 09 · Prompt Log Template — Yellow Rush Hour

| # | Role | Prompt Summary | What AI Got Wrong / Fixed |
|---|---|---|---|
| 1 | Backend | Rust Axum atomic slot booking | Switched from read-then-write to atomic `find_one_and_update` with `$lt` |
| 2 | Data | Seed 30 days of canteen orders | Added weekday grouping & peak slot skew around 1:00–1:30 pm |
| 3 | UI | Next.js 3-tap order + kitchen screen | Added one-click "Book Next Available" on `409` slot refusal |
