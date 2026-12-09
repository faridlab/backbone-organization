use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::OrgUnitKind;

/// Strongly-typed ID for `OrgUnit`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OrgUnitId(pub Uuid);

impl OrgUnitId {
    #[must_use]
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }
    #[must_use]
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }
    #[must_use]
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl std::fmt::Display for OrgUnitId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for OrgUnitId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for OrgUnitId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<OrgUnitId> for Uuid {
    fn from(id: OrgUnitId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for OrgUnitId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for OrgUnitId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrgUnit {
    pub id: Uuid,
    pub kind: OrgUnitKind,
    pub parent_id: Option<Uuid>,
    pub code: Option<String>,
    pub name: String,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl OrgUnit {
    /// Create a builder for `OrgUnit`
    #[must_use]
    pub fn builder() -> OrgUnitBuilder {
        <OrgUnitBuilder as Default>::default()
    }

    /// Create a new `OrgUnit` with required fields
    #[must_use]
    pub fn new(kind: OrgUnitKind, name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            kind,
            parent_id: None,
            code: None,
            name,
            metadata: AuditMetadata::default(),
        }
    }

    /// Get the entity's unique identifier
    #[must_use]
    pub fn id(&self) -> &Uuid {
        &self.id
    }

    /// Get a strongly-typed ID for this entity
    #[must_use]
    pub fn typed_id(&self) -> OrgUnitId {
        OrgUnitId(self.id)
    }

    /// Get when this entity was created
    #[must_use]
    pub fn created_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.created_at.as_ref()
    }

    /// Get when this entity was last updated
    #[must_use]
    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.updated_at.as_ref()
    }

    /// Check if this entity is soft deleted
    #[must_use]
    pub fn is_deleted(&self) -> bool {
        self.metadata.deleted_at.is_some()
    }

    /// Check if this entity is active (not deleted)
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.metadata.deleted_at.is_none()
    }

    /// Get when this entity was deleted
    #[must_use]
    pub fn deleted_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.deleted_at.as_ref()
    }

    /// Get who created this entity
    #[must_use]
    pub fn created_by(&self) -> Option<&Uuid> {
        self.metadata.created_by.as_ref()
    }

    /// Get who last updated this entity
    #[must_use]
    pub fn updated_by(&self) -> Option<&Uuid> {
        self.metadata.updated_by.as_ref()
    }

    /// Get who deleted this entity
    #[must_use]
    pub fn deleted_by(&self) -> Option<&Uuid> {
        self.metadata.deleted_by.as_ref()
    }

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `parent_id` field (chainable)
    #[must_use]
    pub fn with_parent_id(mut self, value: Uuid) -> Self {
        self.parent_id = Some(value);
        self
    }

    /// Set the `code` field (chainable)
    #[must_use]
    pub fn with_code(mut self, value: String) -> Self {
        self.code = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "kind" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.kind = v;
                    }
                }
                "parent_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.parent_id = v;
                    }
                }
                "code" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.code = v;
                    }
                }
                "name" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.name = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for OrgUnit {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "OrgUnit"
    }
}

impl backbone_core::PersistentEntity for OrgUnit {
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[backbone_core::Reference::new(
            "parent_id",
            "organization.org_units",
            "id",
        )];
        REFERENCES
    }
    fn entity_id(&self) -> String {
        self.id.to_string()
    }
    fn set_entity_id(&mut self, id: String) {
        if let Ok(key) = uuid::Uuid::parse_str(&id) {
            self.id = key;
        }
    }
    fn created_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.created_at
    }
    fn set_created_at(&mut self, ts: chrono::DateTime<chrono::Utc>) {
        self.metadata.created_at = Some(ts);
    }
    fn updated_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.updated_at
    }
    fn set_updated_at(&mut self, ts: chrono::DateTime<chrono::Utc>) {
        self.metadata.updated_at = Some(ts);
    }
    fn deleted_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.deleted_at
    }
    fn set_deleted_at(&mut self, ts: Option<chrono::DateTime<chrono::Utc>>) {
        self.metadata.deleted_at = ts;
    }
}

impl backbone_orm::EntityRepoMeta for OrgUnit {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("parent_id".to_string(), "uuid".to_string());
        m.insert("kind".to_string(), "org_unit_kind".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["name"]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("parent", "org_units", "parentId")]
    }
}

/// Builder for the `OrgUnit` entity
///
/// Provides a fluent API for constructing `OrgUnit` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct OrgUnitBuilder {
    kind: Option<OrgUnitKind>,
    parent_id: Option<Uuid>,
    code: Option<String>,
    name: Option<String>,
}

impl OrgUnitBuilder {
    /// Set the `kind` field (required)
    #[must_use]
    pub fn kind(mut self, value: OrgUnitKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Set the `parent_id` field (optional)
    #[must_use]
    pub fn parent_id(mut self, value: Uuid) -> Self {
        self.parent_id = Some(value);
        self
    }

    /// Set the `code` field (optional)
    #[must_use]
    pub fn code(mut self, value: String) -> Self {
        self.code = Some(value);
        self
    }

    /// Set the `name` field (required)
    #[must_use]
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    /// Build the `OrgUnit` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<OrgUnit, String> {
        let kind = self.kind.ok_or_else(|| "kind is required".to_string())?;
        let name = self.name.ok_or_else(|| "name is required".to_string())?;

        Ok(OrgUnit {
            id: Uuid::new_v4(),
            kind,
            parent_id: self.parent_id,
            code: self.code,
            name,
            metadata: AuditMetadata::default(),
        })
    }
}
