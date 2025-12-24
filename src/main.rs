use actix_web::{web, App, HttpServer};
use iam::config::Config;
use iam::db::connection::create_pool;
use iam::handler::user::configure_routes;
use iam::repository::user_repository::UserRepository;
use iam::service::user_service::UserService;
use std::sync::Arc;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = Config::from_env();

    // Create a database connection pool
    let pool = create_pool(&config)
        .await
        .expect("Failed to create database pool");

    // Create repositories
    let user_repo = Arc::new(UserRepository::new(pool.clone()));

    // Create services
    let user_service = Arc::new(UserService::new(user_repo));

    // Start the HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(user_service.clone()))
            .configure(configure_routes)
    })
    .bind(config.server_address)?
    .run()
    .await
}
