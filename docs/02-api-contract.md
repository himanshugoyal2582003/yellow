# 02 · API Contract — Yellow Rush Hour

Base URL: `http://localhost:3002/api`

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/health` | Health check (`yellow-rush-hour`) |
| `GET` | `/menu` | Serve canteen menu items |
| `GET` | `/slots` | List 15-min pickup slots with `booked`, `capacity`, `isFull`, `busyness` |
| `POST` | `/orders` | Place order in a slot; returns `201` or `409 Conflict` with `suggestedSlot` |
| `GET` | `/orders/kitchen` | List active kitchen orders + aggregated `cookNext` quantities |
| `PATCH` | `/orders/:id/status` | Update order status (`queued` -> `preparing` -> `ready` -> `picked_up`) |
| `GET` | `/insights` | Peak 15-min slots, top 5 items by day of week, cook-ahead suggestions |
| `POST` | `/slots/reset` | Reset all slot `booked` counts to `0` for demo/testing |
