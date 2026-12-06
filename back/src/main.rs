use rfp_back::{app, config::Config, db, games, live, state::AppState};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let config = Config::from_env()?;

    let pool = db::connect(&config.database_url).await?;
    db::migrate(&pool).await?;
    tracing::info!("Database migrations applied successfully");

    if config.dev_identity.is_some() {
        tracing::warn!(
            "DEV_IDENTITY is set: requests without X-NB-User are trusted. Never in production."
        );
    }
    let state = AppState::new(pool.clone(), games::registry(), config.dev_identity.clone());
    tokio::spawn(live::listen(pool, state.hub.clone()));
    let router = app::router(state, &config.allowed_origins, config.front_dir.as_deref());

    let addr = format!("{}:{}", config.bind, config.port);
    tracing::info!("Server listening on {addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, router).await?;
    Ok(())
}
