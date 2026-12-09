mod routes;
mod state;
mod error;
use sqlx::postgres::PgPoolOptions;
use axum::routing::{delete, get, post};
use axum::Router;

use crate::state::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn  std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")?;
    
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    sqlx::migrate!().run(&pool).await?;

    let app: Router = Router::new()
        .route("/monitors", get(routes::list_monitors))
        .route("/monitors", post(routes::create_monitor))
        .route("/monitors/{id}", delete(routes::delete_monitor))
        .with_state(AppState { pool });

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Uptime(pulse) backend is running on http://localhost:3000");
    axum::serve(listener, app).await?;

    Ok(())
}