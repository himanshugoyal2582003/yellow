# 04 · Data & Insights — Yellow Rush Hour

`backend/src/seed.rs` seeds:
- **8 Menu Items** (Crispy Samosa, Chole Bhature, Masala Dosa, Iced Cold Coffee, Paneer Tikka Roll, Veg Biryani Bowl, Masala Chai, Cheese Masala Maggi).
- **6 Pickup Slots** (`12:30 - 12:45 pm` through `1:45 - 2:00 pm`, each with `capacity: 5`).
- **30 Days of Historical Orders** (~600 orders) skewed toward the `1:00 - 1:15 pm` and `1:15 - 1:30 pm` rush.
- `GET /api/insights` computes **Peak 15-Min Slots**, **Top 5 Items by Day of Week**, **Cook-Ahead Suggestions**, and **Combo of the Day**.
