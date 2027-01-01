use crate::models::{HistoricalOrder, MenuItem, PickupSlot};
use chrono::{Duration, Utc};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

pub fn default_menu() -> Vec<MenuItem> {
    vec![
        MenuItem { id: None, code: "samosa".into(), name: "Crispy Samosa (2 pcs)".into(), category: "Snacks".into(), price: 30.0, prep_minutes: 3, emoji: "🥟".into() },
        MenuItem { id: None, code: "chole_bhature".into(), name: "Chole Bhature".into(), category: "Meals".into(), price: 85.0, prep_minutes: 6, emoji: "🍛".into() },
        MenuItem { id: None, code: "masala_dosa".into(), name: "Masala Dosa".into(), category: "Meals".into(), price: 75.0, prep_minutes: 5, emoji: "🥞".into() },
        MenuItem { id: None, code: "cold_coffee".into(), name: "Iced Cold Coffee".into(), category: "Drinks".into(), price: 55.0, prep_minutes: 2, emoji: "🥤".into() },
        MenuItem { id: None, code: "paneer_roll".into(), name: "Paneer Tikka Roll".into(), category: "Snacks".into(), price: 70.0, prep_minutes: 4, emoji: "🌯".into() },
        MenuItem { id: None, code: "veg_biryani".into(), name: "Veg Biryani Bowl".into(), category: "Meals".into(), price: 95.0, prep_minutes: 4, emoji: "🍚".into() },
        MenuItem { id: None, code: "masala_chai".into(), name: "Masala Chai".into(), category: "Drinks".into(), price: 20.0, prep_minutes: 2, emoji: "☕".into() },
        MenuItem { id: None, code: "maggi".into(), name: "Cheese Masala Maggi".into(), category: "Snacks".into(), price: 45.0, prep_minutes: 4, emoji: "🍜".into() },
    ]
}

pub fn default_slots() -> Vec<PickupSlot> {
    vec![
        PickupSlot { id: None, slot_id: "12:30".into(), label: "12:30 - 12:45 pm".into(), capacity: 5, booked: 1 },
        PickupSlot { id: None, slot_id: "12:45".into(), label: "12:45 - 1:00 pm".into(), capacity: 5, booked: 2 },
        PickupSlot { id: None, slot_id: "13:00".into(), label: "1:00 - 1:15 pm".into(), capacity: 5, booked: 0 },
        PickupSlot { id: None, slot_id: "13:15".into(), label: "1:15 - 1:30 pm".into(), capacity: 5, booked: 1 },
        PickupSlot { id: None, slot_id: "13:30".into(), label: "1:30 - 1:45 pm".into(), capacity: 5, booked: 0 },
        PickupSlot { id: None, slot_id: "13:45".into(), label: "1:45 - 2:00 pm".into(), capacity: 5, booked: 0 },
    ]
}

pub fn generate_30_days_orders() -> Vec<HistoricalOrder> {
    let mut rng = StdRng::seed_from_u64(2027);
    let menu = default_menu();
    let slots = [
        "12:30 - 12:45 pm",
        "12:45 - 1:00 pm",
        "1:00 - 1:15 pm",
        "1:15 - 1:30 pm",
        "1:30 - 1:45 pm",
        "1:45 - 2:00 pm",
    ];
    let days = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

    let mut orders = Vec::with_capacity(600);
    let today = Utc::now().date_naive();

    for day_offset in 1..=30 {
        let d = today - Duration::days(day_offset);
        let day_name = days[(day_offset as usize) % 7];
        let daily_count = rng.gen_range(16..=24);

        for _ in 0..daily_count {
            // Peak at 1:00 - 1:15 pm and 1:15 - 1:30 pm
            let slot_roll = rng.gen_range(0..100);
            let slot = if slot_roll < 36 {
                slots[2]
            } else if slot_roll < 62 {
                slots[3]
            } else if slot_roll < 78 {
                slots[1]
            } else {
                slots[rng.gen_range(0..slots.len())]
            };

            let item_idx = if rng.gen_range(0..100) < 55 {
                rng.gen_range(0..4)
            } else {
                rng.gen_range(0..menu.len())
            };
            let m = &menu[item_idx];
            let qty = rng.gen_range(1..=3);

            orders.push(HistoricalOrder {
                id: None,
                item: m.name.clone(),
                slot: slot.to_string(),
                day_of_week: day_name.to_string(),
                quantity: qty,
                price: m.price * (qty as f64),
                date: d.format("%Y-%m-%d").to_string(),
            });
        }
    }

    orders
}
