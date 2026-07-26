// Copyright (C) 2026 Keyou
// SPDX-License-Identifier: AGPL-3.0-or-later

use axum::{
    Json,
    extract::{Multipart, State},
    response::IntoResponse,
};
use ripguard_model::app_state::AppState;
use ripguard_service::detect_service;

fn send_error(e: impl std::fmt::Display) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "success": false,
        "error": e.to_string(),
    }))
}

pub async fn detect_handler(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    while let Some(field) = match multipart.next_field().await {
        Ok(field) => field,
        Err(e) => {
            return send_error(e);
        }
    } {
        let name = field.name().unwrap_or("");

        if name == "file" {
            let data = match field.bytes().await {
                Ok(data) => data,
                Err(e) => {
                    return send_error(e);
                }
            };

            let data_size = data.len();

            let Ok(results) = detect_service::detect(&state, data).await else {
                return send_error("internal server error");
            };

            return Json(serde_json::json!({
                "success": true,
                "size": data_size,
                "result": results,
            }));
        }
    }

    Json(serde_json::json!({
        "success": false,
        "error": "no file received"
    }))
}
