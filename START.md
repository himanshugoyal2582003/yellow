# START · Yellow Rush Hour

## Prerequisites
- Rust (stable) & Cargo (on Windows: MSVC Build Tools or `x86_64-pc-windows-gnu` with matching MinGW)
- Node.js 20+
- MongoDB Atlas URI (configured in `backend/.env`)

## 1. Configure Environment
Copy `backend/.env.example` to `backend/.env` and set `MONGODB_URI`, `MONGODB_DB=yellow_rush_hour`, `PORT=3002`, and `FRONTEND_URL=http://localhost:3000`.

## 2. Run Backend (Rust Axum)
```powershell
cd backend
cargo run
```
On first boot, the server connects to `yellow_rush_hour` and seeds the menu, 15-minute pickup slots, and **30 days of historical orders**.
Health check: `http://localhost:3002/api/health`

## 3. Run Frontend (Next.js 15)
```powershell
cd frontend
npm install
npm run dev
```
Open `http://localhost:3000`.

## 4. 90-Minute Gate Verification
1. Select items and book the `1:00 - 1:15 pm` slot (`5/5` capacity).
2. Try placing one more order in `1:00 - 1:15 pm`.
3. Verify the API refuses it (`409 Conflict`) and the UI offers **Book Next Available: 1:15 - 1:30 pm**.
