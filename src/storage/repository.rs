use anyhow::{bail, Context, Result};
use serde_json::Value;
use sqlx::SqlitePool;

#[derive(Clone)]
pub struct WorkspaceRepository { pool: SqlitePool }

impl WorkspaceRepository {
    pub fn new(pool: SqlitePool) -> Self { Self { pool } }

    fn validate_entity(entity: &str) -> Result<()> {
        match entity {
            "project" | "scene" | "character" | "conversation" | "message" | "video" |
            "production_settings" | "provider_config" | "comfy_settings" | "comfy_run" |
            "media_asset" | "app_setting" => Ok(()),
            _ => bail!("Tipo de registro não permitido: {entity}"),
        }
    }

    pub async fn save(&self, entity: &str, value: &Value) -> Result<()> {
        Self::validate_entity(entity)?;
        let object = value.as_object().context("O registro deve ser um objeto JSON")?;
        let id = object.get("id").and_then(Value::as_str)
            .filter(|v| !v.trim().is_empty()).context("O registro precisa de um id não vazio")?;
        let project_id = object.get("projectId").or_else(|| object.get("project_id")).and_then(Value::as_str);
        let payload = serde_json::to_string(value)?;
        sqlx::query("INSERT INTO workspace_records(entity_type,id,project_id,payload_json,updated_at) VALUES(?1,?2,?3,?4,strftime('%Y-%m-%dT%H:%M:%fZ','now')) ON CONFLICT(entity_type,id) DO UPDATE SET project_id=excluded.project_id,payload_json=excluded.payload_json,updated_at=excluded.updated_at")
            .bind(entity).bind(id).bind(project_id).bind(payload).execute(&self.pool).await
            .context("Não foi possível persistir o registro no SQLite")?;
        Ok(())
    }

    pub async fn list(&self, entity: &str, project_id: Option<&str>) -> Result<Vec<Value>> {
        Self::validate_entity(entity)?;
        let rows: Vec<String> = if let Some(project_id) = project_id {
            sqlx::query_scalar("SELECT payload_json FROM workspace_records WHERE entity_type=?1 AND project_id=?2 ORDER BY updated_at DESC")
                .bind(entity).bind(project_id).fetch_all(&self.pool).await?
        } else {
            sqlx::query_scalar("SELECT payload_json FROM workspace_records WHERE entity_type=?1 ORDER BY updated_at DESC")
                .bind(entity).fetch_all(&self.pool).await?
        };
        rows.into_iter().map(|row| serde_json::from_str(&row).context("Registro JSON corrompido no SQLite")).collect()
    }

    pub async fn get(&self, entity: &str, id: &str) -> Result<Option<Value>> {
        Self::validate_entity(entity)?;
        let row: Option<String> = sqlx::query_scalar("SELECT payload_json FROM workspace_records WHERE entity_type=?1 AND id=?2")
            .bind(entity).bind(id).fetch_optional(&self.pool).await?;
        row.map(|v| serde_json::from_str(&v).context("Registro JSON corrompido no SQLite")).transpose()
    }

    pub async fn delete(&self, entity: &str, id: &str) -> Result<bool> {
        Self::validate_entity(entity)?;
        let result = sqlx::query("DELETE FROM workspace_records WHERE entity_type=?1 AND id=?2")
            .bind(entity).bind(id).execute(&self.pool).await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn count(&self, entity: &str) -> Result<i64> {
        Self::validate_entity(entity)?;
        Ok(sqlx::query_scalar("SELECT COUNT(*) FROM workspace_records WHERE entity_type=?1")
            .bind(entity).fetch_one(&self.pool).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn repository() -> WorkspaceRepository {
        let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::raw_sql(include_str!("../../migrations/0001_initial.sql")).execute(&pool).await.unwrap();
        sqlx::raw_sql(include_str!("../../migrations/0002_workspace_records.sql")).execute(&pool).await.unwrap();
        WorkspaceRepository::new(pool)
    }

    #[tokio::test]
    async fn saves_lists_updates_and_deletes_project_scoped_records() {
        let repo = repository().await;
        let scene = serde_json::json!({"id":"s1","projectId":"p1","title":"Abertura"});
        repo.save("scene", &scene).await.unwrap();
        assert_eq!(repo.list("scene", Some("p1")).await.unwrap(), vec![scene]);
        let updated = serde_json::json!({"id":"s1","projectId":"p1","title":"Abertura revisada"});
        repo.save("scene", &updated).await.unwrap();
        assert_eq!(repo.get("scene","s1").await.unwrap(), Some(updated));
        assert!(repo.delete("scene","s1").await.unwrap());
        assert_eq!(repo.count("scene").await.unwrap(), 0);
    }

    #[tokio::test]
    async fn rejects_unknown_entity_and_missing_id() {
        let repo = repository().await;
        assert!(repo.list("arbitrary_sql", None).await.is_err());
        assert!(repo.save("project", &serde_json::json!({"title":"sem id"})).await.is_err());
    }
}
