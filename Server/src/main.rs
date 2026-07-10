// Copyright (C) 2026 Keyou
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::cli::Commands;
use log::error;
use std::process::exit;

mod adapter;
mod cli;
mod config;
mod handler;
mod logger;
mod model;
mod route;
mod service;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = cli::parse_args();

    if let Err(e) = logger::setup_logger(&args) {
        eprintln!("Failed to setup logger: {}", e);
        exit(1);
    }

    match &args.command {
        Some(Commands::Init { config_path }) => {
            if let Err(e) = adapter::init::init(config_path).await {
                error!("{:?}", e);
                std::process::exit(1);
            }
        }
        Some(Commands::Start { port, config_path }) => {
            if let Err(e) = adapter::start::start(port, config_path).await {
                error!("{:?}", e);
                std::process::exit(1);
            }
        }
        None => {
            cli::show_help()?;
        }
    }

    Ok(())
}
