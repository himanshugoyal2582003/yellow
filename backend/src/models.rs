use bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuItem {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub code: String,
    pub name: String,
    pub category: String,
    pub price: f64,
    #[serde(rename = "prepMinutes")]
    pub prep_minutes: i32,
    pub emoji: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PickupSlot {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    #[serde(rename = "slotId")]
    pub slot_id: String,
    pub label: String,
    pub capacity: i32,
    pub booked: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlotView {
    #[serde(rename = "slotId")]
    pub slot_id: String,
    pub label: String,
    pub capacity: i32,
    pub booked: i32,
    #[serde(rename = "isFull")]
    pub is_full: bool,
    pub busyness: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderItem {
    pub code: String,
    pub name: String,
    pub quantity: i32,
    pub price: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    #[serde(rename = "studentName")]
    pub student_name: String,
    #[serde(rename = "slotId")]
    pub slot_id: String,
    #[serde(rename = "slotLabel")]
    pub slot_label: String,
    pub items: Vec<OrderItem>,
    pub total: f64,
    pub status: String, // "queued", "preparing", "ready", "picked_up"
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalOrder {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub item: String,
    pub slot: String,
    #[serde(rename = "dayOfWeek")]
    pub day_of_week: String,
    pub quantity: i32,
    pub price: f64,
    pub date: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrderItemInput {
    pub code: String,
    pub quantity: i32,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrderRequest {
    #[serde(rename = "studentName")]
    pub student_name: String,
    #[serde(rename = "slotId")]
    pub slot_id: String,
    pub items: Vec<CreateOrderItemInput>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateStatusRequest {
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct SlotStat {
    pub slot: String,
    pub orders: i32,
}

#[derive(Debug, Serialize)]
pub struct ItemCount {
    pub item: String,
    pub quantity: i32,
}

#[derive(Debug, Serialize)]
pub struct DayTopItems {
    pub day: String,
    #[serde(rename = "topItems")]
    pub top_items: Vec<ItemCount>,
}

#[derive(Debug, Serialize)]
pub struct CookAheadSuggestion {
    pub item: String,
    #[serde(rename = "recommendedQty")]
    pub recommended_qty: i32,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct InsightsResponse {
    #[serde(rename = "historicalOrderCount")]
    pub historical_order_count: usize,
    #[serde(rename = "peakSlots")]
    pub peak_slots: Vec<SlotStat>,
    #[serde(rename = "topItemsByDay")]
    pub top_items_by_day: Vec<DayTopItems>,
    #[serde(rename = "cookAhead")]
    pub cook_ahead: Vec<CookAheadSuggestion>,
    #[serde(rename = "comboOfTheDay")]
    pub combo_of_the_day: String,
    #[serde(rename = "liveQueueCount")]
    pub live_queue_count: usize,
}
