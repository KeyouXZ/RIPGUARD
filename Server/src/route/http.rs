// Copyright (C) 2026 Keyou
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{
    handler::{detect, image, report},
    model::app_state::AppState,
};
use axum::{
    Router,
    routing::{get, post},
};

pub fn routes(state: AppState) -> Router {
    Router::new()
        .route("/image/{id}", get(image::image_handler))
        .route("/detect", post(detect::detect_handler))
        .with_state(state)
        .route("/report", post(report::report_handler))
}
