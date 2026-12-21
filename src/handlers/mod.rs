use axum::Json;
use serde_json::{json, Value};

pub mod categories;
pub mod items;
pub mod logs;
pub mod users;

pub use categories::*;
pub use items::*;
pub use logs::*;
pub use users::*;

/// GET / - Return static JSON messages for checking health
pub async fn check_health() -> Json<Value> {
    Json(
        json!(
            {
                "1_greetings": "Hello, User!",
                "2_description": "This is the uni-coat-of-arms API.",
                "3_status": "healthy"
            }
        )
    )
}
