use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Form {
    pub id: String,
    pub name: String,
    pub description: String,
    pub fields: Vec<Field>,
    pub published: bool,
    pub created_by: String,
    pub submission_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Field {
    pub id: String,
    pub label: String,
    pub field_type: FieldType,
    pub required: bool,
    pub options: Option<Vec<String>>,
    pub validation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FieldType {
    Text,
    Email,
    Number,
    Date,
    Select,
    MultiSelect,
    Checkbox,
    TextArea,
    File,
    Rating,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Submission {
    pub id: String,
    pub form_id: String,
    pub data: serde_json::Value,
    pub submitted_at: String,
    pub valid: bool,
    pub errors: Vec<String>,
}
