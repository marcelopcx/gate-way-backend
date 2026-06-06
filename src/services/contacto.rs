use sqlx::PgPool;

use crate::models::contacto::{Contacto, CreateContactoRequest, UpdateContactoRequest};

const DEFAULT_FOTO_URL: &str = "/avatars/agumon.png";

#[derive(Debug, thiserror::Error)]
pub enum ContactoError {
    #[error("contacto no encontrado")]
    NotFound,

    #[error("el número debe tener exactamente 11 dígitos")]
    NumeroInvalido,

    #[error("error de base de datos")]
    Database(#[from] sqlx::Error),
}

fn validar_numero(numero: &str) -> Result<(), ContactoError> {
    if numero.len() == 11 && numero.chars().all(|c| c.is_ascii_digit()) {
        Ok(())
    } else {
        Err(ContactoError::NumeroInvalido)
    }
}

pub async fn list_contactos(
    pool: &PgPool,
    user_id: i32,
    busqueda: Option<&str>,
) -> Result<Vec<Contacto>, ContactoError> {
    let termino = busqueda.filter(|q| !q.trim().is_empty());

    let rows = sqlx::query_as::<_, Contacto>(
        r#"
        SELECT
            id,
            nombre,
            apellido,
            numero,
            COALESCE(foto_url, $3) AS foto_url,
            apodo,
            notas,
            correo,
            fecha_creacion
        FROM contacto
        WHERE id_usuario_dueno = $1
          AND (
            $2::text IS NULL
            OR LOWER(nombre) LIKE '%' || LOWER($2) || '%'
            OR LOWER(apellido) LIKE '%' || LOWER($2) || '%'
            OR LOWER(COALESCE(apodo, '')) LIKE '%' || LOWER($2) || '%'
          )
        ORDER BY fecha_creacion DESC
        "#,
    )
    .bind(user_id)
    .bind(termino)
    .bind(DEFAULT_FOTO_URL)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_contacto(
    pool: &PgPool,
    user_id: i32,
    contacto_id: i32,
) -> Result<Contacto, ContactoError> {
    sqlx::query_as::<_, Contacto>(
        r#"
        SELECT
            id,
            nombre,
            apellido,
            numero,
            COALESCE(foto_url, $3) AS foto_url,
            apodo,
            notas,
            correo,
            fecha_creacion
        FROM contacto
        WHERE id = $1 AND id_usuario_dueno = $2
        "#,
    )
    .bind(contacto_id)
    .bind(user_id)
    .bind(DEFAULT_FOTO_URL)
    .fetch_optional(pool)
    .await?
    .ok_or(ContactoError::NotFound)
}

pub async fn create_contacto(
    pool: &PgPool,
    user_id: i32,
    body: &CreateContactoRequest,
) -> Result<Contacto, ContactoError> {
    validar_numero(&body.numero)?;

    let row = sqlx::query_as::<_, Contacto>(
        r#"
        INSERT INTO contacto (
            id_usuario_dueno,
            nombre,
            apellido,
            numero,
            foto_url,
            apodo,
            notas,
            correo
        )
        VALUES ($1, $2, $3, $4, COALESCE($5, $6), $7, $8, $9)
        RETURNING
            id,
            nombre,
            apellido,
            numero,
            foto_url,
            apodo,
            notas,
            correo,
            fecha_creacion
        "#,
    )
    .bind(user_id)
    .bind(&body.nombre)
    .bind(&body.apellido)
    .bind(&body.numero)
    .bind(&body.foto_url)
    .bind(DEFAULT_FOTO_URL)
    .bind(&body.apodo)
    .bind(&body.notas)
    .bind(&body.correo)
    .fetch_one(pool)
    .await?;

    Ok(row)
}

pub async fn update_contacto(
    pool: &PgPool,
    user_id: i32,
    contacto_id: i32,
    body: &UpdateContactoRequest,
) -> Result<Contacto, ContactoError> {
    let mut tx = pool.begin().await?;

    let exists = sqlx::query_scalar::<_, i32>(
        r#"SELECT id FROM contacto WHERE id = $1 AND id_usuario_dueno = $2"#,
    )
    .bind(contacto_id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;

    if exists.is_none() {
        return Err(ContactoError::NotFound);
    }

    if let Some(nombre) = &body.nombre {
        sqlx::query(r#"UPDATE contacto SET nombre = $1 WHERE id = $2"#)
            .bind(nombre)
            .bind(contacto_id)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(apellido) = &body.apellido {
        sqlx::query(r#"UPDATE contacto SET apellido = $1 WHERE id = $2"#)
            .bind(apellido)
            .bind(contacto_id)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(numero) = &body.numero {
        validar_numero(numero)?;
        sqlx::query(r#"UPDATE contacto SET numero = $1 WHERE id = $2"#)
            .bind(numero)
            .bind(contacto_id)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(foto_url) = &body.foto_url {
        sqlx::query(r#"UPDATE contacto SET foto_url = $1 WHERE id = $2"#)
            .bind(foto_url)
            .bind(contacto_id)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(apodo) = &body.apodo {
        sqlx::query(r#"UPDATE contacto SET apodo = $1 WHERE id = $2"#)
            .bind(apodo)
            .bind(contacto_id)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(notas) = &body.notas {
        sqlx::query(r#"UPDATE contacto SET notas = $1 WHERE id = $2"#)
            .bind(notas)
            .bind(contacto_id)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(correo) = &body.correo {
        sqlx::query(r#"UPDATE contacto SET correo = $1 WHERE id = $2"#)
            .bind(correo)
            .bind(contacto_id)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;

    get_contacto(pool, user_id, contacto_id).await
}

pub async fn delete_contacto(
    pool: &PgPool,
    user_id: i32,
    contacto_id: i32,
) -> Result<(), ContactoError> {
    let result = sqlx::query(
        r#"DELETE FROM contacto WHERE id = $1 AND id_usuario_dueno = $2"#,
    )
    .bind(contacto_id)
    .bind(user_id)
    .execute(pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(ContactoError::NotFound);
    }

    Ok(())
}
