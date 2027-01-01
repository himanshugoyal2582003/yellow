# YELLOW · Rush Hour

Canteen pre-order & pickup-slot platform built with **Rust (Axum 0.7)**, **Next.js 15**, and **MongoDB** (`yellow_rush_hour`).

## Features
- **3-Tap Student Ordering:** Tap food items (or the Combo of the Day), pick a 15-minute pickup slot, and get an instant pickup ticket.
- **Atomic Slot Capacity & Refusal (Level 2):** Slots display `quiet` / `moderate` / `busy` / `full` status. Full slots return HTTP `409 Conflict` with a one-click **Book Next Available** suggestion.
- **Kitchen Screen:** Live aggregated **Cook Next** counts, **Cook-Ahead Suggestions** from 30 days of historical orders, and order status progression (`queued` -> `preparing` -> `ready` -> `picked_up`).
- **30-Day Analytics:** Auto-seeds 30 days of canteen orders (~600 orders) and computes peak 15-minute slots and top 5 items by day of the week.

## Tech Stack
- **Backend:** Rust, Axum 0.7, Tokio, MongoDB Rust Driver
- **Frontend:** Next.js 15 (App Router, TypeScript)
- **Database:** MongoDB (`yellow_rush_hour`)

## Documentation
See [`docs/`](./docs) for all 10 technical documents, [`START.md`](./START.md) for local setup, and [`DEPLOYMENT.md`](./DEPLOYMENT.md) for Render / Vercel / Netlify deployment.
