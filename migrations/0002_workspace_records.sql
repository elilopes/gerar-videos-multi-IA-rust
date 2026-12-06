CREATE TABLE IF NOT EXISTS workspace_records (
  entity_type TEXT NOT NULL CHECK (entity_type IN ('project','scene','character','conversation','message','video','production_settings','provider_config','comfy_settings','comfy_run','media_asset','app_setting')),
  id TEXT NOT NULL,
  project_id TEXT,
  payload_json TEXT NOT NULL CHECK (json_valid(payload_json)),
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  PRIMARY KEY(entity_type,id)
);
CREATE INDEX IF NOT EXISTS idx_workspace_records_project ON workspace_records(project_id,entity_type,updated_at);
CREATE INDEX IF NOT EXISTS idx_workspace_records_type ON workspace_records(entity_type,updated_at);
