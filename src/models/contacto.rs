use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Contacto {
    pub id: i32,
    pub nombre: String,
    pub apellido: String,
    pub numero: String,
    pub foto_url: String,
    pub apodo: Option<String>,
    pub notas: Option<String>,
    pub correo: Option<String>,
    pub fecha_creacion: NaiveDateTime,
}

#[derive(Debug, Deserialize)]
pub struct CreateContactoRequest {
    pub nombre: String,
    pub apellido: String,
    pub numero: String,
    pub foto_url: Option<String>,
    pub apodo: Option<String>,
    pub notas: Option<String>,
    pub correo: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateContactoRequest {
    pub nombre: Option<String>,
    pub apellido: Option<String>,
    pub numero: Option<String>,
    pub foto_url: Option<String>,
    pub apodo: Option<String>,
    pub notas: Option<String>,
    pub correo: Option<String>,
}
