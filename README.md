# YELLOW · Rush Hour

Canteen pre-order & pickup-slot platform built with **Rust (Axum 0.7)**, **Next.js 15**, **MongoDB Atlas** (`yellow_rush_hour`), and **Gemini 2.5 Flash**.

## Live Deployment
- **Frontend (Netlify):** https://gla-yellow-rush-hour.netlify.app
- **Backend (Render):** https://yellow-c176.onrender.com (Health: `/api/health`)
- **Database:** MongoDB Atlas (`yellow_rush_hour`)
- **Walkthrough Video:** [docs/video/yellow-demo.webm](./docs/video/yellow-demo.webm)

## Screenshots

| Student 3-Tap Order | Pickup Ticket Confirmed | Kitchen Screen | 30-Day Insights |
|---|---|---|---|
| ![Student Order](./docs/img/01-student-order.png) | ![Ticket Confirmed](./docs/img/02-ticket-confirmed.png) | ![Kitchen Screen](./docs/img/03-kitchen-screen.png) | ![30-Day Insights](./docs/img/04-insights.png) |

## Features
- **3-Tap Student Ordering:** Tap food items (or the Combo of the Day), pick a 15-minute pickup slot, and get an instant pickup ticket.
- **Atomic Slot Capacity & Refusal (Level 2):** Slots display `quiet` / `moderate` / `busy` / `full` status. Full slots return HTTP `409 Conflict` with a one-click **Book Next Available** suggestion.
- **Kitchen Screen:** Live aggregated **Cook Next** counts, **Cook-Ahead Suggestions** from 30 days of historical orders, and order status progression (`queued` -> `preparing` -> `ready` -> `picked_up`).
- **30-Day Analytics:** Auto-seeds 30 days of canteen orders (~600 orders) and computes peak 15-minute slots and top 5 items by day of the week.
- **Gemini AI Chat Assistant:** Floating **✨ Ask Gemini** widget (`POST /api/chat`) powered by `gemini-2.5-flash`.

## Tech Stack
- **Backend:** Rust, Axum 0.7, Tokio, MongoDB Rust Driver
- **Frontend:** Next.js 15 (App Router, TypeScript)
- **AI:** Google Gemini 2.5 Flash REST API
- **Database:** MongoDB (`yellow_rush_hour`)

## Documentation
- [START.md](./START.md) — Local setup & 90-minute gate verification
- [DEPLOYMENT.md](./DEPLOYMENT.md) — Render, Vercel & Netlify deployment guide
- [CONTRIBUTING.md](./CONTRIBUTING.md) · [LICENSE](./LICENSE) (MIT)
- [`docs/`](./docs):
  - [01-architecture.md](./docs/01-architecture.md) · [02-api-contract.md](./docs/02-api-contract.md) · [03-database-schema.md](./docs/03-database-schema.md) · [04-data-and-insights.md](./docs/04-data-and-insights.md) · [05-core-algorithms.md](./docs/05-core-algorithms.md)
  - [06-frontend-guide.md](./docs/06-frontend-guide.md) · [07-environment-config.md](./docs/07-environment-config.md) · [08-testing-and-gate.md](./docs/08-testing-and-gate.md) · [09-prompt-log-template.md](./docs/09-prompt-log-template.md) · [10-pitch-and-demo-script.md](./docs/10-pitch-and-demo-script.md)
