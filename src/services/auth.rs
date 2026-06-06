use bcrypt::BcryptError;
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::models::usuario::{RegisterRequest, UpdateMeRequest, Usuario, UsuarioContrasena};

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("credenciales inválidas")]
    InvalidCredentials,

    #[error("no autorizado")]
    Unauthorized,

    #[error("usuario no encontrado")]
    NotFound,

    #[error("conflicto: usuario ya registrado")]
    Conflict,

    #[error("error de base de datos")]
    Database(#[from] sqlx::Error),

    #[error("error al verificar contraseña")]
    PasswordHash(#[from] BcryptError),

    #[error("error al generar token")]
    Token(#[from] jsonwebtoken::errors::Error),
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: i32,
    exp: usize,
}

pub async fn login(
    pool: &PgPool,
    jwt_secret: &str,
    jwt_expiration_hours: i64,
    username: &str,
    password: &str,
) -> Result<(String, Usuario), AuthError> {
    let user = sqlx::query_as::<_, UsuarioContrasena>(
        r#"
        SELECT
            id,
            username,
            nombre_usuario,
            COALESCE(version_preferida, '1') AS version_preferida,
            contrasena
        FROM usuario
        WHERE LOWER(username) = LOWER($1)
        "#,
    )
    .bind(username)
    .fetch_optional(pool)
    .await?
    .ok_or(AuthError::InvalidCredentials)?;

    let valid = bcrypt::verify(password, &user.contrasena)?;
    if !valid {
        return Err(AuthError::InvalidCredentials);
    }

    let token = create_jwt(user.id, jwt_secret, jwt_expiration_hours)?;
    let public_user = Usuario {
        id: user.id,
        username: user.username,
        nombre_usuario: user.nombre_usuario,
        version_preferida: user.version_preferida,
    };

    Ok((token, public_user))
}

fn conflicto_duplicado(err: sqlx::Error) -> AuthError {
    if let sqlx::Error::Database(db) = &err {
        if db.constraint().is_some() {
            return AuthError::Conflict;
        }
    }
    AuthError::Database(err)
}

pub async fn register(pool: &PgPool, body: &RegisterRequest) -> Result<Usuario, AuthError> {
    let hash = bcrypt::hash(&body.password, bcrypt::DEFAULT_COST)?;

    let mut tx = pool.begin().await?;

    let user = sqlx::query_as::<_, Usuario>(
        r#"
        INSERT INTO usuario (username, contrasena, nombre_usuario, version_preferida)
        VALUES ($1, $2, $3, COALESCE($4, '1'))
        RETURNING
            id,
            username,
            nombre_usuario,
            COALESCE(version_preferida, '1') AS version_preferida
        "#,
    )
    .bind(&body.username)
    .bind(&hash)
    .bind(&body.nombre_usuario)
    .bind(body.version_preferida.clone())
    .fetch_one(&mut *tx)
    .await
    .map_err(conflicto_duplicado)?;

    tx.commit().await?;

    Ok(user)
}

pub fn user_id_from_token(token: &str, secret: &str) -> Result<i32, AuthError> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| AuthError::Unauthorized)?;

    Ok(data.claims.sub)
}

pub async fn get_profile(pool: &PgPool, user_id: i32) -> Result<Usuario, AuthError> {
    let row = sqlx::query_as::<_, Usuario>(
        r#"
        SELECT
            id,
            username,
            nombre_usuario,
            COALESCE(version_preferida, '1') AS version_preferida
        FROM usuario
        WHERE id = $1
        "#,
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or(AuthError::NotFound)?;

    Ok(row)
}

pub async fn update_profile(
    pool: &PgPool,
    user_id: i32,
    body: &UpdateMeRequest,
) -> Result<Usuario, AuthError> {
    let mut tx = pool.begin().await?;

    if let Some(username) = &body.username {
        sqlx::query(r#"UPDATE usuario SET username = $1 WHERE id = $2"#)
            .bind(username)
            .bind(user_id)
            .execute(&mut *tx)
            .await
            .map_err(conflicto_duplicado)?;
    }

    if let Some(password) = &body.password {
        let hash = bcrypt::hash(password, bcrypt::DEFAULT_COST)?;
        sqlx::query(r#"UPDATE usuario SET contrasena = $1 WHERE id = $2"#)
            .bind(hash)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(nombre_usuario) = &body.nombre_usuario {
        sqlx::query(r#"UPDATE usuario SET nombre_usuario = $1 WHERE id = $2"#)
            .bind(nombre_usuario)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(version_preferida) = &body.version_preferida {
        sqlx::query(r#"UPDATE usuario SET version_preferida = $1 WHERE id = $2"#)
            .bind(version_preferida)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;

    get_profile(pool, user_id).await
}

fn create_jwt(
    user_id: i32,
    secret: &str,
    expiration_hours: i64,
) -> Result<String, jsonwebtoken::errors::Error> {
    let exp = (Utc::now() + Duration::hours(expiration_hours)).timestamp() as usize;
    let claims = Claims { sub: user_id, exp };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
}
