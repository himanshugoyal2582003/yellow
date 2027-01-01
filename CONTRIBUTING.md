# Contributing to YELLOW · Rush Hour

1. Fork the repository and create a feature branch (`git checkout -b feat/your-feature`).
2. Keep backend changes in `backend/` (Rust Axum) and UI changes in `frontend/` (Next.js).
3. Never commit `.env` files or real credentials—use `backend/.env.example`.
4. Verify `cargo check` / `cargo build` in `backend/` and `npm run build` in `frontend/` before submitting a PR.
