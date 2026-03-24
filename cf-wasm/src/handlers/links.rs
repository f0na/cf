use axum::{extract::{Path, State}, Json};
use serde_json::json;
use std::sync::Arc;
use worker::Env;

use crate::auth::Claims;
use crate::db::get_db;
use crate::error::AppError;
use crate::models::{CreateLinkRequest, LinkResponse};

/// 获取所有链接
#[worker::send]
pub async fn list(
    State(env): State<Arc<Env>>,
) -> Result<Json<Vec<LinkResponse>>, AppError> {
    let db = get_db(&env)?;

    let results = db
        .prepare(
            "SELECT l.id, l.user_id, l.title, l.url, l.created_at, u.username
             FROM links l
             LEFT JOIN users u ON l.user_id = u.id
             ORDER BY l.created_at DESC"
        )
        .all()
        .await?;

    let links: Vec<LinkResponse> = results
        .results::<serde_json::Value>()?
        .into_iter()
        .map(|v| LinkResponse {
            id: v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            user_id: v.get("user_id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            title: v.get("title").and_then(|x| x.as_str()).map(|s| s.to_string()),
            url: v.get("url").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            created_at: v.get("created_at").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            username: v.get("username").and_then(|x| x.as_str()).map(|s| s.to_string()),
        })
        .collect();

    Ok(Json(links))
}

/// 创建链接
#[worker::send]
pub async fn create(
    claims: Claims,
    State(env): State<Arc<Env>>,
    Json(body): Json<CreateLinkRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    if body.url.is_empty() {
        return Err(AppError::BadRequest("链接地址不能为空".into()));
    }

    let db = get_db(&env)?;
    let link_id = uuid::Uuid::now_v7().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    db.prepare(
        "INSERT INTO links (id, user_id, title, url, created_at) VALUES (?1, ?2, ?3, ?4, ?5)"
    )
    .bind(&[
        link_id.clone().into(),
        claims.sub.into(),
        body.title.clone().into(),
        body.url.clone().into(),
        now.clone().into(),
    ])?
    .run()
    .await?;

    Ok(Json(json!({
        "id": link_id,
        "title": body.title,
        "url": body.url,
        "created_at": now
    })))
}

/// 删除链接
#[worker::send]
pub async fn delete(
    claims: Claims,
    State(env): State<Arc<Env>>,
    Path(link_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = get_db(&env)?;

    // 验证链接是否属于当前用户
    let link = db
        .prepare("SELECT user_id FROM links WHERE id = ?1")
        .bind(&[link_id.clone().into()])?
        .first::<serde_json::Value>(None)
        .await?;

    match link {
        Some(l) => {
            let link_user_id = l.get("user_id").and_then(|v| v.as_str()).unwrap_or("");
            if link_user_id != claims.sub {
                return Err(AppError::Unauthorized("无权删除此链接".into()));
            }

            db.prepare("DELETE FROM links WHERE id = ?1")
                .bind(&[link_id.into()])?
                .run()
                .await?;

            Ok(Json(json!({"message": "删除成功"})))
        }
        None => Err(AppError::NotFound("链接不存在".into())),
    }
}