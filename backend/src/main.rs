mod models;
mod seed;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, patch, post},
    Json, Router,
};
use bson::{doc, oid::ObjectId};
use chrono::Utc;
use futures::stream::TryStreamExt;
use mongodb::{options::FindOptions, Client, Collection, Database};
use serde_json::json;
use std::{collections::HashMap, env, net::SocketAddr};
use tower_http::cors::{Any, CorsLayer};

use models::{
    CookAheadSuggestion, CreateOrderRequest, DayTopItems, HistoricalOrder, InsightsResponse,
    ItemCount, MenuItem, Order, OrderItem, PickupSlot, SlotStat, SlotView, UpdateStatusRequest,
};

#[derive(Clone)]
struct AppState {
    db: Database,
}

impl AppState {
    fn menu_col(&self) -> Collection<MenuItem> {
        self.db.collection("menu")
    }
    fn slots_col(&self) -> Collection<PickupSlot> {
        self.db.collection("slots")
    }
    fn orders_col(&self) -> Collection<Order> {
        self.db.collection("orders")
    }
    fn history_col(&self) -> Collection<HistoricalOrder> {
        self.db.collection("historical_orders")
    }
}

async fn seed_if_empty(state: &AppState) -> Result<(), mongodb::error::Error> {
    if state.menu_col().count_documents(doc! {}).await? == 0 {
        state.menu_col().insert_many(seed::default_menu()).await?;
    }
    if state.slots_col().count_documents(doc! {}).await? == 0 {
        state.slots_col().insert_many(seed::default_slots()).await?;
    }
    if state.history_col().count_documents(doc! {}).await? == 0 {
        state
            .history_col()
            .insert_many(seed::generate_30_days_orders())
            .await?;
    }
    Ok(())
}

fn to_slot_view(s: &PickupSlot) -> SlotView {
    let ratio = (s.booked as f64) / (s.capacity.max(1) as f64);
    let busyness = if s.booked >= s.capacity {
        "full"
    } else if ratio >= 0.7 {
        "busy"
    } else if ratio >= 0.35 {
        "moderate"
    } else {
        "quiet"
    };

    SlotView {
        slot_id: s.slot_id.clone(),
        label: s.label.clone(),
        capacity: s.capacity,
        booked: s.booked,
        is_full: s.booked >= s.capacity,
        busyness: busyness.to_string(),
    }
}

async fn health() -> impl IntoResponse {
    Json(json!({ "ok": true, "app": "yellow-rush-hour" }))
}

async fn get_menu(State(state): State<AppState>) -> impl IntoResponse {
    let mut cursor = match state.menu_col().find(doc! {}).await {
        Ok(c) => c,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))).into_response(),
    };
    let mut items = Vec::new();
    while let Ok(Some(item)) = cursor.try_next().await {
        items.push(item);
    }
    Json(items).into_response()
}

async fn get_slots(State(state): State<AppState>) -> impl IntoResponse {
    let mut cursor = match state.slots_col().find(doc! {}).await {
        Ok(c) => c,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))).into_response(),
    };
    let mut slots = Vec::new();
    while let Ok(Some(s)) = cursor.try_next().await {
        slots.push(to_slot_view(&s));
    }
    slots.sort_by(|a, b| a.slot_id.cmp(&b.slot_id));
    Json(slots).into_response()
}

async fn create_order(
    State(state): State<AppState>,
    Json(req): Json<CreateOrderRequest>,
) -> impl IntoResponse {
    if req.items.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "Select at least one menu item" })),
        )
            .into_response();
    }

    let slot = match state
        .slots_col()
        .find_one(doc! { "slotId": &req.slot_id })
        .await
    {
        Ok(Some(s)) => s,
        Ok(None) => {
            return (StatusCode::NOT_FOUND, Json(json!({ "error": "Pickup slot not found" })))
                .into_response()
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": e.to_string() })),
            )
                .into_response()
        }
    };

    // Atomic check & increment so a full slot is always refused cleanly
    let updated_slot = state
        .slots_col()
        .find_one_and_update(
            doc! { "slotId": &req.slot_id, "booked": { "$lt": slot.capacity } },
            doc! { "$inc": { "booked": 1 } },
        )
        .await;

    match updated_slot {
        Ok(Some(_)) => {}
        Ok(None) => {
            // Find next available slot after this one
            let mut cursor = state.slots_col().find(doc! {}).await.unwrap();
            let mut all_slots = Vec::new();
            while let Ok(Some(s)) = cursor.try_next().await {
                all_slots.push(s);
            }
            all_slots.sort_by(|a, b| a.slot_id.cmp(&b.slot_id));

            let next_slot = all_slots
                .iter()
                .find(|s| s.slot_id > req.slot_id && s.booked < s.capacity)
                .or_else(|| all_slots.iter().find(|s| s.booked < s.capacity))
                .map(to_slot_view);

            return (
                StatusCode::CONFLICT,
                Json(json!({
                    "error": format!("Slot {} is full!", slot.label),
                    "suggestedSlot": next_slot
                })),
            )
                .into_response();
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": e.to_string() })),
            )
                .into_response()
        }
    }

    // Build order items from menu
    let mut menu_cursor = state.menu_col().find(doc! {}).await.unwrap();
    let mut menu_map: HashMap<String, MenuItem> = HashMap::new();
    while let Ok(Some(m)) = menu_cursor.try_next().await {
        menu_map.insert(m.code.clone(), m);
    }

    let mut order_items = Vec::new();
    let mut total = 0.0;
    for inp in &req.items {
        if let Some(m) = menu_map.get(&inp.code) {
            let qty = inp.quantity.max(1);
            total += m.price * (qty as f64);
            order_items.push(OrderItem {
                code: m.code.clone(),
                name: m.name.clone(),
                quantity: qty,
                price: m.price,
            });
        }
    }

    let student = if req.student_name.trim().is_empty() {
        "Student".to_string()
    } else {
        req.student_name.trim().to_string()
    };

    let order = Order {
        id: Some(ObjectId::new()),
        student_name: student,
        slot_id: slot.slot_id.clone(),
        slot_label: slot.label.clone(),
        items: order_items,
        total,
        status: "queued".to_string(),
        created_at: Utc::now().to_rfc3339(),
    };

    if let Err(e) = state.orders_col().insert_one(&order).await {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response();
    }

    (StatusCode::CREATED, Json(order)).into_response()
}

async fn get_kitchen_orders(State(state): State<AppState>) -> impl IntoResponse {
    let opts = FindOptions::builder()
        .sort(doc! { "slotId": 1, "createdAt": 1 })
        .build();
    let mut cursor = match state.orders_col().find(doc! {}).with_options(opts).await {
        Ok(c) => c,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))).into_response(),
    };

    let mut orders = Vec::new();
    let mut cook_queue: HashMap<String, i32> = HashMap::new();
    while let Ok(Some(o)) = cursor.try_next().await {
        if o.status != "picked_up" {
            for it in &o.items {
                *cook_queue.entry(it.name.clone()).or_insert(0) += it.quantity;
            }
        }
        orders.push(o);
    }

    let mut cook_next: Vec<ItemCount> = cook_queue
        .into_iter()
        .map(|(item, quantity)| ItemCount { item, quantity })
        .collect();
    cook_next.sort_by(|a, b| b.quantity.cmp(&a.quantity));

    Json(json!({ "orders": orders, "cookNext": cook_next })).into_response()
}

async fn update_order_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateStatusRequest>,
) -> impl IntoResponse {
    let oid = match ObjectId::parse_str(&id) {
        Ok(o) => o,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({ "error": "Invalid order ID" }))).into_response(),
    };

    match state
        .orders_col()
        .find_one_and_update(
            doc! { "_id": oid },
            doc! { "$set": { "status": req.status } },
        )
        .await
    {
        Ok(Some(o)) => Json(o).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(json!({ "error": "Order not found" }))).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))).into_response(),
    }
}

async fn reset_slots(State(state): State<AppState>) -> impl IntoResponse {
    let _ = state.slots_col().update_many(doc! {}, doc! { "$set": { "booked": 0 } }).await;
    Json(json!({ "ok": true }))
}

async fn get_insights(State(state): State<AppState>) -> impl IntoResponse {
    let mut cursor = match state.history_col().find(doc! {}).await {
        Ok(c) => c,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))).into_response(),
    };

    let mut history = Vec::new();
    while let Ok(Some(h)) = cursor.try_next().await {
        history.push(h);
    }

    let mut slot_counts: HashMap<String, i32> = HashMap::new();
    let mut day_items: HashMap<String, HashMap<String, i32>> = HashMap::new();
    let mut overall_items: HashMap<String, i32> = HashMap::new();

    for h in &history {
        *slot_counts.entry(h.slot.clone()).or_insert(0) += 1;
        *overall_items.entry(h.item.clone()).or_insert(0) += h.quantity;
        let d_map = day_items.entry(h.day_of_week.clone()).or_default();
        *d_map.entry(h.item.clone()).or_insert(0) += h.quantity;
    }

    let mut peak_slots: Vec<SlotStat> = slot_counts
        .into_iter()
        .map(|(slot, orders)| SlotStat { slot, orders })
        .collect();
    peak_slots.sort_by(|a, b| b.orders.cmp(&a.orders));

    let day_order = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
    let mut top_items_by_day = Vec::new();
    for d in day_order {
        if let Some(m) = day_items.get(d) {
            let mut items: Vec<ItemCount> = m
                .iter()
                .map(|(item, quantity)| ItemCount { item: item.clone(), quantity: *quantity })
                .collect();
            items.sort_by(|a, b| b.quantity.cmp(&a.quantity));
            items.truncate(5);
            top_items_by_day.push(DayTopItems { day: d.to_string(), top_items: items });
        }
    }

    let mut overall_vec: Vec<(String, i32)> = overall_items.into_iter().collect();
    overall_vec.sort_by(|a, b| b.1.cmp(&a.1));

    let cook_ahead: Vec<CookAheadSuggestion> = overall_vec
        .iter()
        .take(3)
        .map(|(item, qty)| CookAheadSuggestion {
            item: item.clone(),
            recommended_qty: (*qty / 30).max(12),
            reason: "Top 30-day rush-hour seller for 1:00–1:30 pm".to_string(),
        })
        .collect();

    let live_queue_count = state
        .orders_col()
        .count_documents(doc! { "status": { "$ne": "picked_up" } })
        .await
        .unwrap_or(0) as usize;

    Json(InsightsResponse {
        historical_order_count: history.len(),
        peak_slots,
        top_items_by_day,
        cook_ahead,
        combo_of_the_day: "Crispy Samosa + Iced Cold Coffee (₹75 Combo)".to_string(),
        live_queue_count,
    })
    .into_response()
}

#[derive(serde::Deserialize)]
struct ChatRequest {
    message: String,
}

async fn chat_gemini(Json(req): Json<ChatRequest>) -> impl IntoResponse {
    if req.message.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": "message is required" }))).into_response();
    }
    let api_key = match env::var("GEMINI_API_KEY") {
        Ok(k) if !k.trim().is_empty() => k,
        _ => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "GEMINI_API_KEY not configured" }))).into_response(),
    };
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}",
        api_key
    );
    let payload = json!({
        "system_instruction": {
            "parts": [{ "text": "You are the YELLOW Rush Hour Canteen AI Assistant. Help students pick quiet 15-minute lunch pickup slots, suggest combos (like Crispy Samosa + Iced Cold Coffee), and help kitchen staff plan cook-ahead quantities." }]
        },
        "contents": [{ "role": "user", "parts": [{ "text": req.message }] }]
    });
    match reqwest::Client::new().post(&url).json(&payload).send().await {
        Ok(resp) => {
            let val: serde_json::Value = resp.json().await.unwrap_or_else(|_| json!({}));
            if let Some(err_msg) = val.get("error").and_then(|e| e.get("message")).and_then(|m| m.as_str()) {
                return (StatusCode::BAD_GATEWAY, Json(json!({ "error": err_msg }))).into_response();
            }
            let reply = val["candidates"][0]["content"]["parts"][0]["text"]
                .as_str()
                .unwrap_or("Sorry, I could not generate a response.")
                .to_string();
            Json(json!({ "reply": reply })).into_response()
        }
        Err(e) => (StatusCode::BAD_GATEWAY, Json(json!({ "error": e.to_string() }))).into_response(),
    }
}

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();

    let uri = env::var("MONGODB_URI").expect("MONGODB_URI must be set");
    let db_name = env::var("MONGODB_DB").unwrap_or_else(|_| "yellow_rush_hour".to_string());
    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "3002".to_string())
        .parse()
        .unwrap_or(3002);

    let client = Client::with_uri_str(&uri)
        .await
        .expect("Failed to connect to MongoDB");
    let db = client.database(&db_name);
    let state = AppState { db };

    seed_if_empty(&state).await.expect("Failed to seed MongoDB");
    println!("Connected to MongoDB database: {}", db_name);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/menu", get(get_menu))
        .route("/api/slots", get(get_slots))
        .route("/api/slots/reset", post(reset_slots))
        .route("/api/orders", post(create_order))
        .route("/api/orders/kitchen", get(get_kitchen_orders))
        .route("/api/orders/:id/status", patch(update_order_status))
        .route("/api/insights", get(get_insights))
        .route("/api/chat", post(chat_gemini))
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("Yellow Rush Hour API listening on http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
