use std::time::Duration;

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use axum_extra::extract::cookie::CookieJar;
use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::db::repo::{
    create_site, delete_site, get_site_by_id, is_slug_available, list_sites_for_actor,
    list_versions, publish_site, update_site_spec,
};
use crate::error::{AppError, AppResult};
use crate::models::site_spec::{normalize_site_spec, SiteSpec};
use crate::routes::client_ip_key;
use crate::services::auth::{can_edit_site, ensure_guest_cookie, get_actor};
use crate::services::generator::{apply_assist, generate_site_spec, GenerateSiteInput};
use crate::services::html_export::generate_static_html;
use crate::services::meta_ai::generate_image_meta_ai;
use crate::services::nlp::{is_reserved_slug, moderate_site_spec, normalize_whatsapp, slugify};
use crate::state::AppState;

pub async fn list_my_sites(State(state): State<AppState>, jar: CookieJar) -> AppResult<Json<Value>> {
    let actor = get_actor(&state.db, &jar).await;
    let sites = list_sites_for_actor(&state.db, &actor).await?;
    Ok(Json(json!({ "sites": sites })))
}

pub async fn generate(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    Json(input): Json<GenerateSiteInput>,
) -> AppResult<(StatusCode, CookieJar, Json<Value>)> {
    if !state.limiter.check(&client_ip_key(&headers, "gen"), 20, Duration::from_secs(60)) {
        return Err(AppError::TooManyRequests("Terlalu banyak permintaan pembuatan situs. Tunggu sebentar.".into()));
    }

    let has_story = input.story.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false);
    let has_tpl = input.template_id.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false);
    let has_name = input.business_name.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false);
    if !has_story && !has_tpl && !has_name {
        return Err(AppError::BadRequest("Ceritakan sedikit tentang usahamu atau pilih salah satu desain.".into()));
    }

    let actor = get_actor(&state.db, &jar).await;
    let (jar, guest_id_opt) = if actor.user.is_none() {
        let (next_jar, gid) = ensure_guest_cookie(jar, state.config.cookie_secure);
        (next_jar, Some(gid))
    } else {
        (jar, None)
    };

    let result = generate_site_spec(&state.http, &state.config, &input).await;
    let label = if result.engine == "llm" { "Disusun dengan bantuan AI" } else { "Disusun otomatis" };

    let site = create_site(
        &state.db,
        actor.user_id(),
        guest_id_opt.as_deref(),
        input.template_id.as_deref(),
        &result.spec,
        label,
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        jar,
        Json(json!({
            "site": site,
            "engine": result.engine,
            "summary": result.summary
        })),
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckSlugQuery {
    pub slug: Option<String>,
    pub exclude_id: Option<String>,
}

pub async fn check_slug(
    State(state): State<AppState>,
    Query(q): Query<CheckSlugQuery>,
) -> AppResult<Json<Value>> {
    let cleaned = slugify(q.slug.as_deref().unwrap_or(""));
    if cleaned.len() < 3 {
        return Ok(Json(json!({
            "slug": cleaned,
            "available": false,
            "reason": "Alamat minimal 3 karakter (huruf kecil, angka, atau tanda hubung)."
        })));
    }
    if is_reserved_slug(&cleaned) {
        return Ok(Json(json!({
            "slug": cleaned,
            "available": false,
            "reason": "Alamat ini dipakai sistem. Coba tambahkan nama kotamu."
        })));
    }
    let available = is_slug_available(&state.db, &cleaned, q.exclude_id.as_deref()).await?;
    Ok(Json(json!({
        "slug": cleaned,
        "available": available,
        "reason": if available { "Alamat tersedia dan siap dipakai." } else { "Alamat sudah digunakan usaha lain." }
    })))
}

pub async fn get_site(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let site = get_site_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;
    let actor = get_actor(&state.db, &jar).await;
    if !can_edit_site(&actor, &site) {
        return Err(AppError::Forbidden("Kamu tidak memiliki akses ke website ini.".into()));
    }
    Ok(Json(json!({ "site": site })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatchSiteBody {
    pub spec: Option<SiteSpec>,
    #[serde(default)]
    pub save_version: bool,
    pub label: Option<String>,
}

pub async fn patch_site(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<String>,
    Json(body): Json<PatchSiteBody>,
) -> AppResult<Json<Value>> {
    let existing = get_site_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;
    let actor = get_actor(&state.db, &jar).await;
    if !can_edit_site(&actor, &existing) {
        return Err(AppError::Forbidden("Kamu tidak memiliki akses ke website ini.".into()));
    }

    let mut next_spec = normalize_site_spec(body.spec.unwrap_or(existing.spec));
    next_spec.meta.updated_at = Utc::now().format("%Y-%m-%d").to_string();
    next_spec.meta.flags = moderate_site_spec(&next_spec);

    let label = body.label.as_deref().unwrap_or("Perubahan disimpan");
    let updated = update_site_spec(&state.db, &id, &next_spec, body.save_version, label).await?;
    Ok(Json(json!({ "site": updated })))
}

pub async fn remove_site(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let existing = get_site_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;
    let actor = get_actor(&state.db, &jar).await;
    if !can_edit_site(&actor, &existing) {
        return Err(AppError::Forbidden("Kamu tidak memiliki akses.".into()));
    }
    delete_site(&state.db, &id).await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn duplicate_site(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<String>,
) -> AppResult<(StatusCode, CookieJar, Json<Value>)> {
    let existing = get_site_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;
    let actor = get_actor(&state.db, &jar).await;
    if !can_edit_site(&actor, &existing) && !existing.is_demo {
        return Err(AppError::Forbidden("Tidak memiliki akses menduplikasi situs ini.".into()));
    }

    let (jar, guest_opt) = if actor.user.is_none() {
        let (next_jar, gid) = ensure_guest_cookie(jar, state.config.cookie_secure);
        (next_jar, Some(gid))
    } else {
        (jar, None)
    };

    let mut cloned = existing.spec;
    cloned.business.name = format!("{} (Salinan)", cloned.business.name).chars().take(80).collect();
    cloned.meta.updated_at = Utc::now().format("%Y-%m-%d").to_string();

    let created = create_site(
        &state.db,
        actor.user_id(),
        guest_opt.as_deref(),
        existing.template_id.as_deref(),
        &cloned,
        "Salinan website",
    )
    .await?;
    Ok((StatusCode::CREATED, jar, Json(json!({ "site": created }))))
}

#[derive(Deserialize)]
pub struct AssistBody {
    pub action: String,
    pub instruction: Option<String>,
}

pub async fn ai_assist(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<String>,
    Json(body): Json<AssistBody>,
) -> AppResult<Json<Value>> {
    let existing = get_site_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;
    let actor = get_actor(&state.db, &jar).await;
    if !can_edit_site(&actor, &existing) {
        return Err(AppError::Forbidden("Tidak memiliki akses.".into()));
    }

    let (mut next_spec, reply) = apply_assist(&existing.spec, &body.action, body.instruction.as_deref());
    next_spec.meta.flags = moderate_site_spec(&next_spec);

    let label = match body.action.as_str() {
        "polish_copy" => "Merapikan bahasa",
        "translate_en" => "Aktifkan dwibahasa ID/EN",
        "generate_faq" => "Tambah FAQ otomatis",
        "enrich_descriptions" => "Lengkapi deskripsi produk",
        _ => "Perubahan cepat",
    };

    let updated = update_site_spec(&state.db, &id, &next_spec, true, label).await?;
    Ok(Json(json!({ "site": updated, "reply": reply })))
}

#[derive(Deserialize)]
pub struct GenImageBody {
    pub subject: String,
    #[serde(default = "default_target")]
    pub target: String,
    pub style: Option<String>,
}

fn default_target() -> String {
    "product".into()
}

pub async fn generate_image(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(id): Path<String>,
    Json(body): Json<GenImageBody>,
) -> AppResult<Json<Value>> {
    let existing = get_site_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;
    let actor = get_actor(&state.db, &jar).await;
    if !can_edit_site(&actor, &existing) {
        return Err(AppError::Forbidden("Kamu tidak memiliki akses.".into()));
    }
    let subject = body.subject.trim();
    let subject_len = subject.chars().count();
    if subject_len < 3 {
        return Err(AppError::BadRequest("Tulis deskripsi foto minimal 3 karakter.".into()));
    }
    if subject_len > 200 {
        return Err(AppError::BadRequest("Deskripsi foto maksimal 200 karakter.".into()));
    }
    if !state.limiter.check(&client_ip_key(&headers, "genimg"), 6, Duration::from_secs(600)) {
        return Err(AppError::TooManyRequests("Batas pembuatan foto per perangkat tercapai. Tunggu 10 menit.".into()));
    }
    if !state.limiter.check(&format!("genimg-site:{id}"), 8, Duration::from_secs(600)) {
        return Err(AppError::TooManyRequests("Batas pembuatan foto untuk situs ini tercapai. Tunggu 10 menit.".into()));
    }
    if !state.limiter.check("genimg-global", 40, Duration::from_secs(3600)) {
        return Err(AppError::TooManyRequests("Layanan pembuatan foto AI sedang padat. Coba lagi sebentar.".into()));
    }

    let target = if body.target == "hero" { "hero" } else { "product" };
    let style = body.style.as_deref().unwrap_or(&existing.spec.design.layout_id);
    let url = generate_image_meta_ai(&state.http, &state.config, subject, target, style).await?;
    Ok(Json(json!({ "imageUrl": url, "provider": "meta-ai" })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishBody {
    pub slug: String,
    pub whatsapp: Option<String>,
    pub owner_confirmed: bool,
}

pub async fn publish(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<String>,
    Json(body): Json<PublishBody>,
) -> AppResult<Json<Value>> {
    let existing = get_site_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;
    let actor = get_actor(&state.db, &jar).await;
    if !can_edit_site(&actor, &existing) {
        return Err(AppError::Forbidden("Tidak memiliki akses.".into()));
    }
    if !body.owner_confirmed {
        return Err(AppError::BadRequest("Centang konfirmasi pemeriksaan konten terlebih dahulu.".into()));
    }
    if existing.spec.business.mode != "export_b2b"
        && existing.spec.products.iter().any(|p| !p.hidden && p.price <= 0)
    {
        return Err(AppError::BadRequest(
            "Masih ada produk tampil yang harganya belum diisi. Lengkapi harga atau sembunyikan produk terlebih dahulu.".into(),
        ));
    }

    let slug = slugify(&body.slug);
    if slug.len() < 3 {
        return Err(AppError::BadRequest("Alamat website minimal 3 karakter.".into()));
    }
    if is_reserved_slug(&slug) {
        return Err(AppError::BadRequest("Alamat ini dipakai sistem. Pilih variasi lain.".into()));
    }
    if !is_slug_available(&state.db, &slug, Some(&id)).await? {
        return Err(AppError::Conflict("Alamat sudah digunakan usaha lain.".into()));
    }

    let mut next = existing.spec;
    if let Some(wa) = body.whatsapp {
        next.business.whatsapp = normalize_whatsapp(&wa);
    }
    next.meta.updated_at = Utc::now().format("%Y-%m-%d").to_string();
    let flags = moderate_site_spec(&next);
    next.meta.flags = flags.clone();
    if !flags.is_empty() {
        return Err(AppError::BadRequest(format!(
            "Konten mengandung kata sensitif ({}). Periksa kembali sebelum tayang.",
            flags.join(", ")
        )));
    }

    let published = publish_site(&state.db, &id, &slug, &next).await?;
    Ok(Json(json!({ "site": published, "publicPath": format!("/s/{slug}") })))
}

pub async fn get_versions(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let site = get_site_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;
    let actor = get_actor(&state.db, &jar).await;
    if !can_edit_site(&actor, &site) {
        return Err(AppError::Forbidden("Tidak memiliki akses.".into()));
    }
    let versions = list_versions(&state.db, &id).await?;
    Ok(Json(json!({ "versions": versions })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreBody {
    pub version_id: String,
}

pub async fn restore_version(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<String>,
    Json(body): Json<RestoreBody>,
) -> AppResult<Json<Value>> {
    let site = get_site_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;
    let actor = get_actor(&state.db, &jar).await;
    if !can_edit_site(&actor, &site) {
        return Err(AppError::Forbidden("Tidak memiliki akses.".into()));
    }
    let versions = list_versions(&state.db, &id).await?;
    let target = versions
        .into_iter()
        .find(|v| v.id == body.version_id)
        .ok_or_else(|| AppError::NotFound("Versi tidak ditemukan.".into()))?;

    let updated = update_site_spec(
        &state.db,
        &id,
        &target.spec,
        true,
        &format!("Dipulihkan dari: {}", target.label),
    )
    .await?;
    Ok(Json(json!({ "site": updated })))
}

pub async fn export_html(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    Path(id): Path<String>,
) -> AppResult<Response> {
    let site = get_site_by_id(&state.db, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Website tidak ditemukan.".into()))?;
    let actor = get_actor(&state.db, &jar).await;
    if !can_edit_site(&actor, &site) && !site.is_demo {
        return Err(AppError::Forbidden("Tidak memiliki akses.".into()));
    }

    let host = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("localhost:5173");
    let origin = format!("http://{host}");
    let html = generate_static_html(&site.spec, &origin);
    let fname = slugify(site.slug.as_deref().unwrap_or(&site.spec.business.name));
    let filename = if fname.is_empty() { "lokaweb-site" } else { &fname };

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{filename}.html\"")),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        ],
        html,
    )
        .into_response())
}
