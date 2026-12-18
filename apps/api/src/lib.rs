use axum::extract::DefaultBodyLimit;
use axum::routing::{get, patch, post};
use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

pub mod config;
pub mod db;
pub mod error;
pub mod models;
pub mod routes;
pub mod services;
pub mod state;

use crate::state::AppState;

pub fn build_router(state: AppState) -> Router {
    let uploads_service = ServeDir::new(&state.config.uploads_dir);

    let api = Router::new()
        .route("/health", get(routes::health::health_check))
        .route("/templates", get(routes::public::list_templates))
        .route("/public/showcase", get(routes::public::list_showcase))
        .route("/public/sites/{slug}", get(routes::public::get_public_site))
        .route("/public/{slug}/inquiries", post(routes::public::submit_public_inquiry))
        .route("/public/{slug}/track", post(routes::public::track_public_metric))
        .route("/public/{slug}/report", post(routes::public::submit_report))
        .route("/auth/me", get(routes::auth::me))
        .route("/auth/register", post(routes::auth::register))
        .route("/auth/login", post(routes::auth::login))
        .route("/auth/demo", post(routes::auth::demo_login))
        .route("/auth/logout", post(routes::auth::logout))
        .route("/sites", get(routes::sites::list_my_sites))
        .route("/sites/generate", post(routes::sites::generate))
        .route("/sites/check-slug", get(routes::sites::check_slug))
        .route("/sites/{id}", get(routes::sites::get_site).patch(routes::sites::patch_site).delete(routes::sites::remove_site))
        .route("/sites/{id}/duplicate", post(routes::sites::duplicate_site))
        .route("/sites/{id}/ai-assist", post(routes::sites::ai_assist))
        .route("/sites/{id}/generate-image", post(routes::sites::generate_image))
        .route("/sites/{id}/publish", post(routes::sites::publish))
        .route("/sites/{id}/versions", get(routes::sites::get_versions))
        .route("/sites/{id}/restore", post(routes::sites::restore_version))
        .route("/sites/{id}/export-html", get(routes::sites::export_html))
        .route("/inquiries", get(routes::inquiries::list_inquiries))
        .route("/inquiries/export", get(routes::inquiries::export_csv))
        .route("/inquiries/{id}", patch(routes::inquiries::patch_inquiry));

    Router::new()
        .nest("/api", api)
        .nest_service("/uploads", uploads_service)
        .layer(DefaultBodyLimit::max(8 * 1024 * 1024))
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use crate::services::generator::{generate_deterministic, GenerateSiteInput};
    use crate::services::html_export::generate_static_html;
    use crate::services::nlp::{
        detect_timezone, moderate_text, parse_indonesian_price, redact_pii_for_ai, slugify,
    };

    #[test]
    fn parses_indonesian_price_shorthand() {
        assert_eq!(parse_indonesian_price("20rb"), 20_000);
        assert_eq!(parse_indonesian_price("25 ribu"), 25_000);
        assert_eq!(parse_indonesian_price("35k"), 35_000);
        assert_eq!(parse_indonesian_price("1,5 juta"), 1_500_000);
        assert_eq!(parse_indonesian_price("Rp 45.000"), 45_000);
        assert_eq!(parse_indonesian_price("250g"), 0);
        assert_eq!(parse_indonesian_price("500ml"), 0);
    }

    #[test]
    fn detects_wib_wita_wit_timezones() {
        assert_eq!(detect_timezone("Takengon", "").0, "WIB");
        assert_eq!(detect_timezone("Padang", "").0, "WIB");
        assert_eq!(detect_timezone("Makassar", "").0, "WITA");
        assert_eq!(detect_timezone("Kupang", "").0, "WITA");
        assert_eq!(detect_timezone("Ambon", "").0, "WIT");
        assert_eq!(detect_timezone("Jayapura", "").0, "WIT");
    }

    #[test]
    fn redacts_phone_numbers_for_ai() {
        let (clean, phones) = redact_pii_for_ai("Hubungi 0812-3456-7890 atau +62 813 9988 7766");
        assert!(!clean.contains("0812"));
        assert!(!clean.contains("813"));
        assert!(clean.contains("[NOMOR_WA_DILINDUNGI]"));
        assert_eq!(phones.len(), 2);
    }

    #[test]
    fn moderates_leetspeak_keywords() {
        assert!(moderate_text("Daftar sl0t gac0r maxw1n").contains(&"judi".to_string()));
        assert!(moderate_text("p1njol ilegal cepat cair").contains(&"pinjol_ilegal".to_string()));
        assert!(moderate_text("Kopi arabika Gayo asli Takengon").is_empty());
    }

    #[test]
    fn generates_valid_spec_and_overrides_name() {
        let spec = generate_deterministic(&GenerateSiteInput {
            business_name: Some("Kopi Audit".into()),
            story: Some("Kami Kopi Gayo Lestari di Takengon, Aceh. Jual arabika Gayo 200g harga 78rb, blend 1kg 210rb. Buka jam 8 pagi sampai 8 malam.".into()),
            ..Default::default()
        });
        assert_eq!(spec.business.name, "Kopi Audit");
        assert_eq!(spec.business.location.city, "Takengon");
        assert_eq!(spec.business.timezone, "WIB");
        assert_eq!(spec.business.badges.len(), 0);
        assert!(spec.products.len() >= 2);
        assert!(spec.business.story.contains("Kopi Audit"));
        assert!(!spec.business.story.contains("Kopi Gayo Lestari"));
    }

    #[test]
    fn escapes_xss_in_static_html() {
        let spec = generate_deterministic(&GenerateSiteInput {
            business_name: Some("<script>alert(1)</script> Warung".into()),
            story: Some("Jual bakso 15rb di Semarang.".into()),
            ..Default::default()
        });
        let html = generate_static_html(&spec, "");
        assert!(!html.contains("<script>alert(1)</script>"));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    }

    #[test]
    fn slugifies_safely() {
        assert_eq!(slugify("Kopi Gayo & Roastery!"), "kopi-gayo-roastery");
    }

    #[test]
    fn normalizes_and_overrides_catalog_style_and_layout() {
        use crate::models::site_spec::normalize_site_spec;

        let mut spec = generate_deterministic(&GenerateSiteInput {
            business_name: Some("Senja Mode".into()),
            story: Some("Jual jaket suede 650rb di Bandung.".into()),
            layout_id: Some("boutique".into()),
            catalog_style: Some("lookbook".into()),
            ..Default::default()
        });
        assert_eq!(spec.design.layout_id, "boutique");
        assert_eq!(spec.design.catalog_style, "lookbook");

        spec.design.catalog_style = "invalid_style".into();
        let normalized = normalize_site_spec(spec);
        assert_eq!(normalized.design.catalog_style, "auto");
    }

    #[test]
    fn starter_templates_cover_all_nine_distinct_layouts() {
        use std::collections::HashSet;
        use crate::models::site_spec::default_catalog_style_for_layout;
        use crate::services::presets::starter_templates;

        let templates = starter_templates();
        for req_id in ["tpl-fashion", "tpl-parfum", "tpl-pantry", "tpl-keramik"] {
            assert!(templates.iter().any(|t| t.id == req_id), "missing starter template {req_id}");
        }
        let layouts: HashSet<_> = templates.iter().map(|t| t.layout_id.as_str()).collect();
        assert_eq!(layouts.len(), 9);
        assert_eq!(default_catalog_style_for_layout("gallery"), "atelier");
        assert_eq!(default_catalog_style_for_layout("pantry"), "hud");
        assert_eq!(default_catalog_style_for_layout("minimal"), "atelier");
    }

    #[test]
    fn normalizes_product_badges_and_original_price() {
        use crate::models::site_spec::normalize_site_spec;
        use crate::services::presets::starter_templates;

        let mut spec = generate_deterministic(&GenerateSiteInput {
            business_name: Some("Toko Uji".into()),
            story: Some("Jual kopi arabika 50rb di Bandung.".into()),
            ..Default::default()
        });
        spec.products[0].badge = "INVALID_BADGE".into();
        spec.products[0].original_price = 40_000;
        let n1 = normalize_site_spec(spec);
        assert_eq!(n1.products[0].badge, "");
        assert_eq!(n1.products[0].original_price, 0);

        let mut spec2 = n1;
        spec2.products[0].badge = " DISKON ".into();
        spec2.products[0].original_price = 75_000;
        let n2 = normalize_site_spec(spec2);
        assert_eq!(n2.products[0].badge, "diskon");
        assert_eq!(n2.products[0].original_price, 75_000);

        let tpls = starter_templates();
        let fashion = tpls.iter().find(|t| t.id == "tpl-fashion").expect("tpl-fashion");
        assert!(fashion.spec.products.iter().any(|p| p.badge == "diskon" && p.original_price > p.price));
        assert!(fashion.spec.products.iter().any(|p| p.badge == "terlaris"));
    }

    #[test]
    fn redacts_secrets_in_app_config_debug() {
        use crate::config::AppConfig;

        let cfg = AppConfig {
            port: 8080,
            database_url: "postgres://user:supersecretpass@127.0.0.1:5432/lokaweb".into(),
            db_max_connections: 10,
            meta_ai_api_key: Some("dummy_meta_secret_value".into()),
            gemini_api_key: Some("dummy_gemini_secret_value".into()),
            openai_api_key: None,
            openrouter_api_key: Some("dummy_openrouter_secret_value".into()),
            cookie_secure: true,
            uploads_dir: "data/uploads".into(),
        };
        let rendered = format!("{cfg:?}");
        assert!(rendered.contains("[REDACTED]"));
        assert!(!rendered.contains("supersecretpass"));
        assert!(!rendered.contains("dummy_meta_secret_value"));
        assert!(!rendered.contains("dummy_gemini_secret_value"));
        assert!(!rendered.contains("dummy_openrouter_secret_value"));
    }

    #[test]
    fn client_ip_key_resists_forwarded_for_spoofing() {
        use axum::http::{HeaderMap, HeaderValue};
        use crate::routes::client_ip_key;

        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", HeaderValue::from_static("1.2.3.4, 198.51.100.22"));
        headers.insert("x-real-ip", HeaderValue::from_static("203.0.113.9"));
        assert_eq!(client_ip_key(&headers, "genimg"), "genimg:203.0.113.9");

        headers.remove("x-real-ip");
        assert_eq!(client_ip_key(&headers, "genimg"), "genimg:198.51.100.22");

        headers.clear();
        assert_eq!(client_ip_key(&headers, "genimg"), "genimg:local");
    }
}
