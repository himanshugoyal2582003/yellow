# 08 · Testing & 90-Minute Gate — Yellow Rush Hour

## Smoke Test
```powershell
Invoke-RestMethod http://localhost:3002/api/health
Invoke-RestMethod http://localhost:3002/api/slots
```

## 90-Minute Gate Test
1. Book 5 orders in the `1:00 - 1:15 pm` (`13:00`) slot until `booked == 5/5` (`full`).
2. Attempt one more order in `1:00 - 1:15 pm`.
3. Expected: HTTP `409 Conflict` (`"Slot 1:00 - 1:15 pm is full!"`) and `suggestedSlot` offering `1:15 - 1:30 pm`.
