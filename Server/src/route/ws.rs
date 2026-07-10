// Copyright (C) 2026 Keyou
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::handler::websocket;
use crate::model::app_state::AppState;
use axum::extract::State;
use axum::{Router, routing::get};

pub fn routes(app_state: AppState) -> Router {
    Router::new().route(
        "/ws",
        get(move |ws| async move { websocket::ws_handler(ws, State(app_state)).await }),
    )
}
