# 03 · Database Schema — Yellow Rush Hour

Database: `yellow_rush_hour`

- **`menu`:** `{ code, name, category, price, prepMinutes, emoji }`
- **`slots`:** `{ slotId, label, capacity, booked }` (e.g. `slotId: "13:00"`, `label: "1:00 - 1:15 pm"`, `capacity: 5`)
- **`orders`:** `{ _id, studentName, slotId, slotLabel, items[], total, status, createdAt }`
- **`historical_orders`:** `{ item, slot, dayOfWeek, quantity, price, date }` (~600 orders across 30 days)
