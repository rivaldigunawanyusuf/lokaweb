use std::time::Duration;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use axum_extra::extract::cookie::CookieJar;
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

use crate::db::repo::claim_guest_sites;
use crate::error::{AppError, AppResult};
use crate::routes::client_ip_key;
use crate::services::auth::{
    clear_session_cookie, create_session_cookie, get_actor, hash_password, verify_password,
};
use crate::state::AppState;

#[derive(Deserialize)]
pub struct RegisterBody {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginBody {
    pub email: String,
    pub password: String,
}

pub async fn me(State(state): State<AppState>, jar: CookieJar) -> Json<serde_json::Value> {
    let actor = get_actor(&state.db, &jar).await;
    Json(json!({
        "user": actor.user,
        "hasGuestSession": actor.guest_id.is_some()
    }))
}

pub async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    Json(body): Json<RegisterBody>,
) -> AppResult<(StatusCode, CookieJar, Json<serde_json::Value>)> {
    if !state.limiter.check(&client_ip_key(&headers, "reg"), 10, Duration::from_secs(60)) {
        return Err(AppError::TooManyRequests("Terlalu banyak percobaan. Coba lagi sebentar.".into()));
    }

    let name = body.name.trim().to_string();
    let email = body.email.trim().to_lowercase();
    if name.len() < 2 {
        return Err(AppError::BadRequest("Nama minimal 2 karakter.".into()));
    }
    if !email.contains('@') || !email.contains('.') {
        return Err(AppError::BadRequest("Format email belum valid.".into()));
    }
    if body.password.len() < 6 {
        return Err(AppError::BadRequest("Kata sandi minimal 6 karakter.".into()));
    }

    let existing = sqlx::query("SELECT id FROM users WHERE email = $1 LIMIT 1")
        .bind(&email)
        .fetch_optional(&state.db)
        .await?;
    if existing.is_some() {
        return Err(AppError::Conflict("Email tersebut sudah terdaftar. Silakan masuk.".into()));
    }

    let user_id = format!("usr-{}", &Uuid::new_v4().to_string()[..12]);
    let hash = hash_password(&body.password).map_err(AppError::Internal)?;
    sqlx::query("INSERT INTO users (id, email, name, password_hash, created_at) VALUES ($1, $2, $3, $4, $5)")
        .bind(&user_id)
        .bind(&email)
        .bind(&name)
        .bind(&hash)
        .bind(Utc::now())
        .execute(&state.db)
        .await?;

    let actor = get_actor(&state.db, &jar).await;
    if let Some(gid) = actor.guest_id.as_deref() {
        claim_guest_sites(&state.db, gid, &user_id).await?;
    }

    let jar = create_session_cookie(&state.db, jar, &user_id, state.config.cookie_secure).await?;
    Ok((
        StatusCode::CREATED,
        jar,
        Json(json!({ "user": { "id": user_id, "email": email, "name": name } })),
    ))
}

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    Json(body): Json<LoginBody>,
) -> AppResult<(CookieJar, Json<serde_json::Value>)> {
    if !state.limiter.check(&client_ip_key(&headers, "login"), 15, Duration::from_secs(60)) {
        return Err(AppError::TooManyRequests("Terlalu banyak percobaan. Coba lagi sebentar.".into()));
    }

    let email = body.email.trim().to_lowercase();
    let row = sqlx::query("SELECT id, email, name, password_hash FROM users WHERE email = $1 LIMIT 1")
        .bind(&email)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Email atau kata sandi salah.".into()))?;

    let hash: String = row.get("password_hash");
    if !verify_password(&body.password, &hash) {
        return Err(AppError::Unauthorized("Email atau kata sandi salah.".into()));
    }

    let user_id: String = row.get("id");
    let user_email: String = row.get("email");
    let user_name: String = row.get("name");

    let actor = get_actor(&state.db, &jar).await;
    if let Some(gid) = actor.guest_id.as_deref() {
        claim_guest_sites(&state.db, gid, &user_id).await?;
    }

    let jar = create_session_cookie(&state.db, jar, &user_id, state.config.cookie_secure).await?;
    Ok((jar, Json(json!({ "user": { "id": user_id, "email": user_email, "name": user_name } }))))
}

pub async fn demo_login(
    State(state): State<AppState>,
    jar: CookieJar,
) -> AppResult<(CookieJar, Json<serde_json::Value>)> {
    let row = sqlx::query("SELECT id, email, name FROM users WHERE email = 'demo@lokaweb.id' LIMIT 1")
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::Internal("Akun demo belum tersedia.".into()))?;

    let user_id: String = row.get("id");
    let user_email: String = row.get("email");
    let user_name: String = row.get("name");

    let actor = get_actor(&state.db, &jar).await;
    if let Some(gid) = actor.guest_id.as_deref() {
        claim_guest_sites(&state.db, gid, &user_id).await?;
    }

    let jar = create_session_cookie(&state.db, jar, &user_id, state.config.cookie_secure).await?;
    Ok((jar, Json(json!({ "user": { "id": user_id, "email": user_email, "name": user_name } }))))
}

pub async fn logout(State(state): State<AppState>, jar: CookieJar) -> (CookieJar, Json<serde_json::Value>) {
    let jar = clear_session_cookie(&state.db, jar).await;
    (jar, Json(json!({ "ok": true })))
}
