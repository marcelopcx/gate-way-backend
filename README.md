# Gate Way — Backend

API REST en Rust (Actix Web) para la aplicación de contactos **Gate Way**, con autenticación JWT y persistencia en PostgreSQL.

## Requisitos

- Rust (edition 2024)
- PostgreSQL 14+

## Configuración

1. Copia el archivo de entorno:

```bash
cp .env.example .env
```

2. Ajusta las variables en `.env` (sobre todo `DATABASE_URL` y `JWT_SECRET`).

3. Crea la base de datos y aplica el esquema:

```bash
createdb gateway_db
psql -d gateway_db -f db/gate_way.sql
```

## Ejecución

```bash
cargo run
```

El servidor escucha en `http://127.0.0.1:8080` (configurable con `HOST` y `PORT`).

## Endpoints

| Método | Ruta | Descripción |
|--------|------|-------------|
| GET | `/health` | Health check |
| POST | `/auth/register` | Registro de usuario |
| POST | `/auth/login` | Inicio de sesión (devuelve JWT) |
| GET | `/auth/me` | Perfil del usuario autenticado |
| PATCH | `/auth/me` | Actualizar perfil |
| GET | `/contacts` | Listar contactos (`?q=` búsqueda opcional) |
| POST | `/contacts` | Crear contacto |
| GET | `/contacts/{id}` | Obtener contacto |
| PATCH | `/contacts/{id}` | Actualizar contacto |
| DELETE | `/contacts/{id}` | Eliminar contacto |

Las rutas de contactos y `/auth/me` requieren el header `Authorization: Bearer <token>`.

## Colección Bruno

En `api/gateway-backend/` hay requests de ejemplo para probar la API con [Bruno](https://www.usebruno.com/).
