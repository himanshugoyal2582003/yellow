# 05 · Core Slot & Queue Algorithms — Yellow Rush Hour

1. **Atomic Slot Capacity (`POST /api/orders`):**
   - Uses MongoDB `find_one_and_update` with filter `{ slotId, booked: { $lt: capacity } }` and `$inc: { booked: 1 }`.
   - Prevents race conditions when multiple students book the last spot simultaneously.
2. **Smart Overflow Suggestion:**
   - If the slot is full (`None` returned), queries all slots and returns HTTP `409 Conflict` with `suggestedSlot` pointing to the next open slot (e.g., `1:15 - 1:30 pm`).
3. **Busyness Classification:**
   - `booked >= capacity` -> `full`
   - `>= 70%` -> `busy`, `>= 35%` -> `moderate`, `< 35%` -> `quiet`.
