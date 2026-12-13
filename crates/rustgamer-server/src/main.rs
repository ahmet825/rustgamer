//! RustGamer platform sunucusunun giriş noktası.

#![forbid(unsafe_code)]

mod api;
mod auth;
mod config;
mod grading;
mod install;
mod render;
mod repo;
mod service;
mod state;
mod store;
mod web;

use std::sync::Arc;
use axum::Router;
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Arc::new(config::Config::from_env());

    std::fs::create_dir_all(&config.data_dir)
        .map_err(|err| anyhow::anyhow!("veri dizini oluşturulamadı: {err}"))?;
    std::fs::create_dir_all(&config.workspace)
        .map_err(|err| anyhow::anyhow!("çalışma alanı oluşturulamadı: {err}"))?;

    let store = Arc::new(store::Store::open(&config.db_path)?);
    let catalog = Arc::new(rustgamer_challenge_pacman::Catalog::load(&config.content_dir)?);
    let admin = Arc::new(repo::AdminBridge::new(
        config.admin_bin.clone(),
        config.workspace.clone(),
        config.provider.clone(),
    ));

    let challenges = catalog
        .challenges
        .iter()
        .map(|c| format!("{} ({} bölüm)", c.title, c.chapters.len()))
        .collect::<Vec<_>>()
        .join(", ");

    let state = state::AppState {
        store,
        catalog,
        admin,
        config: config.clone(),
    };

    let app = Router::new()
        .merge(web::router())
        .nest("/api/v1", api::router())
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(&config.bind)
        .await
        .map_err(|err| anyhow::anyhow!("{} dinlenemedi: {err}", config.bind))?;

    println!("RustGamer platformu hazır");
    println!("  adres    : http://{}", config.bind);
    println!("  sağlayıcı: {}", config.provider);
    println!("  challenge: {challenges}");
    println!("  admin CLI: {}", config.admin_bin.display());

    axum::serve(listener, app).await?;
    Ok(())
}
