use crate::domain::user::CreateUser;
use crate::error::AppError;
use crate::service::user_service::UserService;
use actix_web::{web, HttpResponse, Responder};
use std::sync::Arc;

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/users")
            .route("", web::get().to(get_all_users))
            .route("/{id}", web::get().to(get_user_by_id))
            .route("", web::post().to(create_user)),
    );
}

async fn get_all_users(user_service: web::Data<Arc<UserService>>) -> impl Responder {
    match user_service.get_all_users().await {
        Ok(users) => HttpResponse::Ok().json(users),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

async fn get_user_by_id(
    user_service: web::Data<Arc<UserService>>,
    path: web::Path<i32>,
) -> impl Responder {
    let id = path.into_inner();
    match user_service.get_user_by_id(id).await {
        Ok(user) => HttpResponse::Ok().json(user),
        Err(AppError::NotFound) => HttpResponse::NotFound().finish(),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

async fn create_user(
    user_service: web::Data<Arc<UserService>>,
    new_user: web::Json<CreateUser>,
) -> impl Responder {
    match user_service.create_user(new_user.into_inner()).await {
        Ok(user) => HttpResponse::Created().json(user),
        Err(AppError::InvalidInput(msg)) => HttpResponse::BadRequest().body(msg),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}
