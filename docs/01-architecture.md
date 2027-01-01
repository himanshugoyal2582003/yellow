# 01 · Architecture — Yellow Rush Hour

```
[Next.js 15 App]  <--REST/JSON-->  [Rust Axum 0.7 API (:3002)]  <-->  [MongoDB: yellow_rush_hour]
   (Port 3000)                       (main.rs / models.rs / seed.rs)      (menu, slots, orders, historical_orders)
```

- **Frontend (`frontend/src/app/page.tsx`):** Next.js 15 App Router UI with 3 tabs: Student (3-Tap Order), Kitchen Screen, and 30-Day Insights.
- **Backend (`backend/src/main.rs`):** Async Rust + Axum + Tokio server with atomic MongoDB slot-capacity enforcement.
- **Database:** MongoDB Atlas database `yellow_rush_hour`.
