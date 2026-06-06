use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Usuario {
    pub id: i32,
    pub username: String,
    pub nombre_usuario: String,
    pub version_preferida: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UsuarioContrasena {
    pub id: i32,
    pub username: String,
    pub nombre_usuario: String,
    pub version_preferida: String,
    pub contrasena: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: Usuario,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub nombre_usuario: String,
    pub version_preferida: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RegisterResponse {
    pub user: Usuario,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMeRequest {
    pub username: Option<String>,
    pub password: Option<String>,
    pub nombre_usuario: Option<String>,
    pub version_preferida: Option<String>,
}
