pub mod auth;
pub mod contacto;
pub mod health;

pub use auth::{get_me, login, patch_me, register};
pub use contacto::{
    create_contacto, delete_contacto, get_contacto, list_contactos, update_contacto,
};
pub use health::health_check;
