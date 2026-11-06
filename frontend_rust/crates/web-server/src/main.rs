#![recursion_limit = "256"]

mod static_files;

use axum::http::{HeaderValue, header};
use axum::response::IntoResponse;
use axum::{Router, routing::get};
use leptos_axum::{LeptosRoutes, file_and_error_handler, generate_route_list};
use leptos_config::get_configuration;
use std::path::Path;
use tower::ServiceBuilder;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;
use web_ui::{App, shell};

async fn healthz() -> &'static str {
    "ok"
}

/// ADR-0013：桌面产品线已取消，旧入口由服务端永久重定向。
/// 301 而不是客户端跳转：SSR 不能再回 200 空壳让搜索引擎收录。
fn permanent_redirect(location: &'static str) -> axum::response::Response {
    (
        axum::http::StatusCode::MOVED_PERMANENTLY,
        [(header::LOCATION, HeaderValue::from_static(location))],
    )
        .into_response()
}

async fn desktop_redirect() -> axum::response::Response {
    permanent_redirect("/")
}

async fn en_desktop_redirect() -> axum::response::Response {
    permanent_redirect("/en")
}

/// llms.txt 由文档清单生成（ADR-0014），与帮助页/.md twin 同一事实源。
async fn llms_txt() -> impl axum::response::IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        web_ui::docs::llms_txt(),
    )
}

/// robots.txt 由 web-server 直接生成（公开路由表在 web_ui::docs 单一维护）。
async fn robots_txt() -> impl axum::response::IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        web_ui::docs::robots_txt(),
    )
}

/// sitemap.xml 由文档清单 + 公开路由表生成（同一事实源）。
async fn sitemap_xml() -> impl axum::response::IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        web_ui::docs::sitemap_xml(),
    )
}

/// MCP server card：Smithery 等目录的静态发现卡片（SEP-1649）。
/// 内容镜像 /api/v1/mcp/manifest 的工具表，工具变更时需同步刷新该文件。
async fn mcp_server_card() -> impl axum::response::IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
        include_str!("../../../assets/.well-known/mcp/server-card.json"),
    )
}

/// Baidu 站长文件验证。
async fn baidu_verify() -> impl axum::response::IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        "c3054d0735912577ce4407383c2a7965",
    )
}

/// 第三方声明 Markdown 下载（licenses 页「下载 .md」入口）。
async fn third_party_notices_md() -> impl axum::response::IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/markdown; charset=utf-8")],
        include_str!("../../../assets/legal/third-party-notices.md"),
    )
}

/// 文档 markdown twin：{path}.md 给 agent 直接抓取，与页面同源（清单源文件）。
/// noindex 防搜索引擎分流；en 路径取译文，无译文回退 zh 源文件。
fn doc_markdown(doc: &'static web_ui::docs::DocEntry, en: bool) -> axum::response::Response {
    use axum::response::IntoResponse;
    let source = if en {
        doc.en.or(doc.zh)
    } else {
        doc.zh.or(doc.en)
    };
    match source {
        Some(md) => (
            [
                (header::CONTENT_TYPE, HeaderValue::from_static("text/markdown; charset=utf-8")),
                (
                    header::HeaderName::from_static("x-robots-tag"),
                    HeaderValue::from_static("noindex"),
                ),
            ],
            md,
        )
            .into_response(),
        None => axum::http::StatusCode::NOT_FOUND.into_response(),
    }
}

#[tokio::main]
async fn main() {
    // 配置唯一源是 workspace Cargo.toml 的 [[workspace.metadata.leptos]]；
    // cargo-leptos 运行/测试时由 LEPTOS_* 环境变量覆盖（site_addr / site_root 等）。
    let conf = get_configuration(Some("Cargo.toml"))
        .or_else(|_| get_configuration(None))
        .expect("failed to load leptos configuration");
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;
    let site_root = Path::new(leptos_options.site_root.as_ref()).to_path_buf();
    static_files::precompress_site(&site_root);
    let routes = generate_route_list(App);

    let pkg = ServiceBuilder::new()
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=31536000, immutable"),
        ))
        .service(
            ServeDir::new(site_root.join("pkg"))
                .precompressed_gzip()
                .precompressed_br(),
        );

    // /style/* 无内容指纹，禁启发式缓存：每次协商验证，未变更走 304
    let style = ServiceBuilder::new()
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache"),
        ))
        .service(
            ServeDir::new(site_root.join("style"))
                .precompressed_gzip()
                .precompressed_br(),
        );

    let mut app = Router::new()
        .route("/healthz", get(healthz))
        .route("/llms.txt", get(llms_txt))
        .route("/robots.txt", get(robots_txt))
        .route("/sitemap.xml", get(sitemap_xml))
        .route(
            "/.well-known/mcp/server-card.json",
            get(mcp_server_card),
        )
        .route("/baidu_verify_codeva-THd6TRYMwv.html", get(baidu_verify))
        .route(
            "/legal/third-party-notices.md",
            get(third_party_notices_md),
        )
        // 退役路径：必须早于 leptos_routes 注册，且 Leptos 路由表已不含它们。
        .route("/desktop", get(desktop_redirect))
        .route("/en/desktop", get(en_desktop_redirect))
        .nest_service("/pkg", pkg)
        .nest_service("/style", style);

    // 每篇有源文档的条目注册 {path}.md 与 /en{path}.md（清单驱动，单源）。
    for doc in web_ui::docs::DOCS {
        if doc.zh.is_none() && doc.en.is_none() {
            continue;
        }
        let md_path = format!("{}.md", doc.path);
        let en_md_path = format!("/en{}.md", doc.path);
        app = app
            .route(&md_path, get(move || async move { doc_markdown(doc, false) }))
            .route(&en_md_path, get(move || async move { doc_markdown(doc, true) }));
    }

    let app = app
        .leptos_routes(&leptos_options, routes, {
            let options = leptos_options.clone();
            move || shell(options.clone())
        })
        .fallback(file_and_error_handler(shell))
        .with_state(leptos_options);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|e| panic!("Failed to bind to {}: {}", addr, e));

    println!("Web server listening on http://{}", addr);
    axum::serve(listener, app.into_make_service())
        .await
        .expect("Server error");
}
