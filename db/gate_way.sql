CREATE SCHEMA IF NOT EXISTS gateway_contacts;
SET search_path TO gateway_contacts;

-- 1. USUARIOS
CREATE TABLE Usuario (
                         id SERIAL PRIMARY KEY,
                         username VARCHAR(50) NOT NULL UNIQUE,
                         contrasena VARCHAR(255) NOT NULL, -- Almacenará la clave para la verificación
                         nombre_usuario VARCHAR(100) NOT NULL,
                         version_preferida VARCHAR(2) DEFAULT '1'
);

-- 2. CONTACTOS
CREATE TABLE Contacto (
                          id SERIAL PRIMARY KEY,
                          id_usuario_dueno INTEGER NOT NULL REFERENCES Usuario(id) ON DELETE CASCADE,
                          nombre VARCHAR(100) NOT NULL,
                          apellido VARCHAR(100) NOT NULL,
                          numero VARCHAR(20) NOT NULL,
                          foto_url TEXT DEFAULT '/avatars/agumon.png', -- Foto predeterminada
                          apodo VARCHAR(50),
                          notas TEXT,
                          correo VARCHAR(150),
                          fecha_creacion TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_usuario_login ON Usuario (LOWER(username));
CREATE INDEX idx_contacto_busqueda ON Contacto (id_usuario_dueno, LOWER(nombre), LOWER(apellido));