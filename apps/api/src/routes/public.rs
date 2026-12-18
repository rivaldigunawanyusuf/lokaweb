use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::db::repo::{create_inquiry, create_report, get_published_site_by_slug, increment_metric, list_demo_sites};
use crate::error::{AppError, AppResult};
use crate::routes::client_ip_key;
use crate::services::presets::starter_templates;
use crate::state::AppState;

pub async fn list_templates() -> Json<Value> {
    Json(json!({ "templates": starter_templates() }))
}

pub async fn list_showcase(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let sites = list_demo_sites(&state.db).await?;
    Ok(Json(json!({ "sites": sites })))
}

pub async fn get_public_site(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> AppResult<Json<Value>> {
    let site = get_published_site_by_slug(&state.db, &slug)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;
    Ok(Json(json!({ "site": site })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicInquiryBody {
    #[serde(rename = "type")]
    pub inquiry_type: String,
    pub buyer_name: String,
    pub buyer_contact: String,
    #[serde(default)]
    pub company_name: String,
    #[serde(default)]
    pub country: String,
    pub summary: String,
    #[serde(default)]
    pub total_amount: i64,
    #[serde(default)]
    pub details: Value,
}

pub async fn submit_public_inquiry(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(body): Json<PublicInquiryBody>,
) -> AppResult<(StatusCode, Json<Value>)> {
    if !state.limiter.check(&client_ip_key(&headers, "inq"), 30, Duration::from_secs(60)) {
        return Err(AppError::TooManyRequests("Terlalu banyak kiriman. Coba lagi sebentar.".into()));
    }

    let site = get_published_site_by_slug(&state.db, &slug)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;

    let buyer_name = body.buyer_name.trim();
    let buyer_contact = body.buyer_contact.trim();
    if buyer_name.len() < 2 || buyer_contact.len() < 5 {
        return Err(AppError::BadRequest("Mohon lengkapi nama dan kontak.".into()));
    }

    let typ = if body.inquiry_type == "rfq" { "rfq" } else { "order" };
    let country = if body.country.trim().is_empty() { "Indonesia" } else { body.country.trim() };

    let details = if body.details.is_null() { json!({}) } else { body.details };
    let inquiry = create_inquiry(
        &state.db,
        &site.id,
        typ,
        buyer_name,
        buyer_contact,
        body.company_name.trim(),
        country,
        body.summary.trim(),
        body.total_amount,
        &details,
    )
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "inquiry": inquiry }))))
}

#[derive(Deserialize)]
pub struct TrackBody {
    pub metric: String,
}

pub async fn track_public_metric(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(body): Json<TrackBody>,
) -> Json<Value> {
    if state.limiter.check(&client_ip_key(&headers, "track"), 120, Duration::from_secs(60)) {
        let metric = if body.metric == "wa_click" { "wa_click" } else { "view" };
        let _ = increment_metric(&state.db, &slug, metric).await;
    }
    Json(json!({ "ok": true }))
}

#[derive(Deserialize)]
pub struct ReportBody {
    pub reason: String,
    #[serde(default)]
    pub note: String,
}

pub async fn submit_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(body): Json<ReportBody>,
) -> AppResult<Json<Value>> {
    if !state.limiter.check(&client_ip_key(&headers, "rpt"), 10, Duration::from_secs(60)) {
        return Err(AppError::TooManyRequests("Terlalu banyak laporan. Coba lagi nanti.".into()));
    }
    let site = get_published_site_by_slug(&state.db, &slug)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;
    if body.reason.trim().len() < 3 {
        return Err(AppError::BadRequest("Pilih alasan laporan terlebih dahulu.".into()));
    }
    create_report(&state.db, &site.id, body.reason.trim(), body.note.trim()).await?;
    Ok(Json(json!({ "ok": true })))
}
