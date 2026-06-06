use actix_web::{HttpResponse, delete, get, patch, post, web};
use serde::Deserialize;
use sqlx::PgPool;

use crate::auth::AuthenticatedUser;
use crate::error::ApiError;
use crate::models::contacto::{CreateContactoRequest, UpdateContactoRequest};
use crate::services::contacto;

#[derive(Debug, Deserialize)]
struct ListContactosQuery {
    q: Option<String>,
}

#[get("/contacts")]
pub async fn list_contactos(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser,
    query: web::Query<ListContactosQuery>,
) -> Result<HttpResponse, ApiError> {
    let contactos =
        contacto::list_contactos(pool.get_ref(), user.user_id, query.q.as_deref()).await?;
    Ok(HttpResponse::Ok().json(contactos))
}

#[post("/contacts")]
pub async fn create_contacto(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser,
    body: web::Json<CreateContactoRequest>,
) -> Result<HttpResponse, ApiError> {
    let contacto = contacto::create_contacto(pool.get_ref(), user.user_id, &body).await?;
    Ok(HttpResponse::Created().json(contacto))
}

#[get("/contacts/{id}")]
pub async fn get_contacto(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser,
    path: web::Path<i32>,
) -> Result<HttpResponse, ApiError> {
    let contacto = contacto::get_contacto(pool.get_ref(), user.user_id, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(contacto))
}

#[patch("/contacts/{id}")]
pub async fn update_contacto(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser,
    path: web::Path<i32>,
    body: web::Json<UpdateContactoRequest>,
) -> Result<HttpResponse, ApiError> {
    let contacto =
        contacto::update_contacto(pool.get_ref(), user.user_id, path.into_inner(), &body).await?;
    Ok(HttpResponse::Ok().json(contacto))
}

#[delete("/contacts/{id}")]
pub async fn delete_contacto(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser,
    path: web::Path<i32>,
) -> Result<HttpResponse, ApiError> {
    contacto::delete_contacto(pool.get_ref(), user.user_id, path.into_inner()).await?;
    Ok(HttpResponse::NoContent().finish())
}
