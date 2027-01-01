# DEPLOYMENT · Yellow Rush Hour

## Backend -> Render (Docker)
1. Push this repository to GitHub (`https://github.com/himanshugoyal2582003/yellow.git`).
2. In Render, click **New + -> Blueprint** and connect the repo.
3. Render reads [`render.yaml`](./render.yaml) and builds [`backend/Dockerfile`](./backend/Dockerfile) (Linux Rust release binary).
4. Set environment variables in Render:
   - `PORT=3002`
   - `MONGODB_DB=yellow_rush_hour`
   - `MONGODB_URI=<your-mongodb-atlas-uri>`
   - `FRONTEND_URL=<your-vercel-or-netlify-url>`

## Frontend -> Vercel
1. Import the repo in Vercel and set **Root Directory** to `frontend`.
2. Vercel uses [`frontend/vercel.json`](./frontend/vercel.json) (`nextjs`).
3. Add Environment Variable: `NEXT_PUBLIC_API_URL=https://<your-render-service>.onrender.com`.

## Frontend -> Netlify
1. Connect the repo in Netlify with **Base directory** `frontend`.
2. Netlify uses [`frontend/netlify.toml`](./frontend/netlify.toml) (`@netlify/plugin-nextjs`).
3. Add Environment Variable: `NEXT_PUBLIC_API_URL=https://<your-render-service>.onrender.com`.
