use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, patch},
};
use serde::Serialize;
use uuid::Uuid;

use crate::application::service::{AppService, CarrierError};
use crate::domain::entity::Carrier;

pub fn routes() -> Router<AppService> {
    Router::new()
        .route("/api/carriers", get(list).post(create))
        .route("/api/carriers/{id}", delete(remove))
        .route("/api/carriers/{id}/toggle", patch(toggle))
}

#[derive(Serialize)]
struct CarrierResponse {
    id: Uuid,
    name: String,
    country: String,
    upstream_addr: String,
    online: bool,
}

impl From<Carrier> for CarrierResponse {
    fn from(c: Carrier) -> Self {
        Self {
            id: c.id,
            name: c.name,
            country: c.country,
            upstream_addr: c.upstream_addr,
            online: c.online,
        }
    }
}

fn error_response(status: StatusCode, message: String) -> Response {
    (status, Json(serde_json::json!({"error": message}))).into_response()
}

async fn list(State(svc): State<AppService>) -> Json<Vec<CarrierResponse>> {
    let carriers = svc
        .list_carriers()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(CarrierResponse::from)
        .collect();
    Json(carriers)
}

async fn create(
    State(svc): State<AppService>,
    Json(payload): Json<serde_json::Value>,
) -> Response {
    match svc.create_carrier(&payload).await {
        Ok(c) => (StatusCode::CREATED, Json(CarrierResponse::from(c))).into_response(),
        Err(e @ CarrierError::Invalid(_)) => error_response(StatusCode::BAD_REQUEST, e.to_string()),
        Err(e @ CarrierError::NameTaken(_)) => error_response(StatusCode::CONFLICT, e.to_string()),
        Err(e @ CarrierError::Storage(_)) => {
            error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
        }
    }
}

async fn remove(State(svc): State<AppService>, Path(id): Path<Uuid>) -> Response {
    match svc.delete_carrier(id).await {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => error_response(StatusCode::NOT_FOUND, format!("carrier {id} not found")),
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn toggle(State(svc): State<AppService>, Path(id): Path<Uuid>) -> Response {
    match svc.toggle_carrier(id).await {
        Ok(Some(c)) => Json(CarrierResponse::from(c)).into_response(),
        Ok(None) => error_response(StatusCode::NOT_FOUND, format!("carrier {id} not found")),
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}
