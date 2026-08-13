use crate::domain::*;
use chrono::Utc;
use rmcp::{handler::server::wrapper::Parameters, schemars, tool, tool_router};
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct EmptyInput {}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct IdInput { pub id: String }

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct CreateFormInput {
    pub name: String,
    pub description: Option<String>,
    pub fields: Vec<FieldInput>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct FieldInput {
    pub label: String,
    pub field_type: String, // "text", "email", "number", "date", "select", "multi_select", "checkbox", "textarea", "file", "rating"
    pub required: Option<bool>,
    pub options: Option<Vec<String>>,
    pub validation: Option<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct AddFieldInput {
    pub form_id: String,
    pub label: String,
    pub field_type: String,
    pub required: Option<bool>,
    pub options: Option<Vec<String>>,
    pub validation: Option<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct SubmitInput {
    pub form_id: String,
    pub data: serde_json::Value,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct FormIdInput { pub form_id: String }

fn parse_field_type(s: &str) -> FieldType {
    match s { "email" => FieldType::Email, "number" => FieldType::Number, "date" => FieldType::Date, "select" => FieldType::Select, "multi_select" => FieldType::MultiSelect, "checkbox" => FieldType::Checkbox, "textarea" => FieldType::TextArea, "file" => FieldType::File, "rating" => FieldType::Rating, _ => FieldType::Text }
}

#[derive(Clone)]
pub struct FormsServer {
    pub forms: Arc<RwLock<Vec<Form>>>,
    pub submissions: Arc<RwLock<Vec<Submission>>>,
}

impl FormsServer {
    pub fn seeded() -> Self {
        let forms = vec![
            Form {
                id: "form-feedback".into(), name: "Customer Feedback".into(), description: "Collect product feedback".into(), published: true, created_by: "Product Team".into(), submission_count: 42,
                fields: vec![
                    Field { id: "f1".into(), label: "Name".into(), field_type: FieldType::Text, required: true, options: None, validation: None },
                    Field { id: "f2".into(), label: "Email".into(), field_type: FieldType::Email, required: true, options: None, validation: Some("email".into()) },
                    Field { id: "f3".into(), label: "Rating".into(), field_type: FieldType::Rating, required: true, options: None, validation: Some("1-5".into()) },
                    Field { id: "f4".into(), label: "Comments".into(), field_type: FieldType::TextArea, required: false, options: None, validation: None },
                ],
            },
            Form {
                id: "form-onboard".into(), name: "New Hire Onboarding".into(), description: "Collect new employee info".into(), published: true, created_by: "HR".into(), submission_count: 8,
                fields: vec![
                    Field { id: "f1".into(), label: "Full Name".into(), field_type: FieldType::Text, required: true, options: None, validation: None },
                    Field { id: "f2".into(), label: "Start Date".into(), field_type: FieldType::Date, required: true, options: None, validation: None },
                    Field { id: "f3".into(), label: "Department".into(), field_type: FieldType::Select, required: true, options: Some(vec!["Engineering".into(), "Product".into(), "HR".into(), "Finance".into()]), validation: None },
                    Field { id: "f4".into(), label: "T-Shirt Size".into(), field_type: FieldType::Select, required: false, options: Some(vec!["S".into(), "M".into(), "L".into(), "XL".into()]), validation: None },
                ],
            },
        ];
        let submissions = vec![
            Submission { id: "sub-1".into(), form_id: "form-feedback".into(), data: serde_json::json!({"Name": "Alice", "Email": "alice@test.com", "Rating": 5, "Comments": "Great product!"}), submitted_at: "2026-05-24T14:00:00Z".into(), valid: true, errors: vec![] },
            Submission { id: "sub-2".into(), form_id: "form-feedback".into(), data: serde_json::json!({"Name": "Bob", "Email": "bob@test.com", "Rating": 3, "Comments": "Needs improvement"}), submitted_at: "2026-05-24T15:30:00Z".into(), valid: true, errors: vec![] },
        ];
        Self { forms: Arc::new(RwLock::new(forms)), submissions: Arc::new(RwLock::new(submissions)) }
    }

    fn run_validation(form: &Form, data: &serde_json::Value) -> (bool, Vec<String>) {
        let mut errors = Vec::new();
        let obj = data.as_object();
        for field in &form.fields {
            if field.required {
                let has_value = obj.map_or(false, |o| o.get(&field.label).map_or(false, |v| !v.is_null() && v.as_str().map_or(true, |s| !s.is_empty())));
                if !has_value { errors.push(format!("'{}' is required", field.label)); }
            }
            if let Some(val) = obj.and_then(|o| o.get(&field.label)) {
                if let Some(ref v) = field.validation {
                    if v == "email" { if let Some(s) = val.as_str() { if !s.contains('@') { errors.push(format!("'{}' must be a valid email", field.label)); } } }
                    if v == "1-5" { if let Some(n) = val.as_i64() { if !(1..=5).contains(&n) { errors.push(format!("'{}' must be between 1 and 5", field.label)); } } }
                }
            }
        }
        (errors.is_empty(), errors)
    }
}

#[tool_router]
impl FormsServer {
    #[tool(description = "List all forms")]
    async fn list_forms(&self, Parameters(_): Parameters<EmptyInput>) -> String {
        let forms = self.forms.read().await;
        let summary: Vec<serde_json::Value> = forms.iter().map(|f| serde_json::json!({"id": f.id, "name": f.name, "fields": f.fields.len(), "published": f.published, "submissions": f.submission_count})).collect();
        serde_json::to_string_pretty(&summary).unwrap()
    }

    #[tool(description = "Get form definition with all fields")]
    async fn get_form(&self, Parameters(input): Parameters<IdInput>) -> String {
        let forms = self.forms.read().await;
        match forms.iter().find(|f| f.id == input.id) {
            Some(f) => serde_json::to_string_pretty(f).unwrap(),
            None => format!("Form {} not found", input.id),
        }
    }

    #[tool(description = "Create a new form with fields")]
    async fn create_form(&self, Parameters(input): Parameters<CreateFormInput>) -> String {
        let id = format!("form-{}", &uuid::Uuid::new_v4().to_string()[..8]);
        let fields: Vec<Field> = input.fields.iter().enumerate().map(|(i, f)| {
            Field { id: format!("f{}", i + 1), label: f.label.clone(), field_type: parse_field_type(&f.field_type), required: f.required.unwrap_or(false), options: f.options.clone(), validation: f.validation.clone() }
        }).collect();
        let form = Form { id: id.clone(), name: input.name.clone(), description: input.description.unwrap_or_default(), fields, published: false, created_by: "AI Agent".into(), submission_count: 0 };
        self.forms.write().await.push(form);
        format!("Created form '{}' (id: {})", input.name, id)
    }

    #[tool(description = "Add a field to an existing form")]
    async fn add_field(&self, Parameters(input): Parameters<AddFieldInput>) -> String {
        let mut forms = self.forms.write().await;
        match forms.iter_mut().find(|f| f.id == input.form_id) {
            Some(f) => {
                let fid = format!("f{}", f.fields.len() + 1);
                f.fields.push(Field { id: fid.clone(), label: input.label.clone(), field_type: parse_field_type(&input.field_type), required: input.required.unwrap_or(false), options: input.options, validation: input.validation });
                format!("Added field '{}' to form {}", input.label, input.form_id)
            }
            None => format!("Form {} not found", input.form_id),
        }
    }

    #[tool(description = "Publish a form (makes it available for submissions)")]
    async fn publish_form(&self, Parameters(input): Parameters<IdInput>) -> String {
        let mut forms = self.forms.write().await;
        match forms.iter_mut().find(|f| f.id == input.id) {
            Some(f) => { f.published = true; format!("Form '{}' published", f.name) }
            None => format!("Form {} not found", input.id),
        }
    }

    #[tool(description = "Submit a form response with validation")]
    async fn submit_form(&self, Parameters(input): Parameters<SubmitInput>) -> String {
        let forms = self.forms.read().await;
        let form = match forms.iter().find(|f| f.id == input.form_id) {
            Some(f) => f.clone(),
            None => return format!("Form {} not found", input.form_id),
        };
        let (valid, errors) = Self::run_validation(&form, &input.data);
        let id = format!("sub-{}", &uuid::Uuid::new_v4().to_string()[..8]);
        let sub = Submission { id: id.clone(), form_id: input.form_id.clone(), data: input.data, submitted_at: Utc::now().to_rfc3339(), valid, errors: errors.clone() };
        self.submissions.write().await.push(sub);
        drop(forms);
        let mut forms = self.forms.write().await;
        if let Some(f) = forms.iter_mut().find(|f| f.id == input.form_id) { f.submission_count += 1; }
        if valid { format!("Submission {} accepted", id) } else { format!("Submission {} has validation errors: {:?}", id, errors) }
    }

    #[tool(description = "Validate form data without submitting")]
    async fn validate_submission(&self, Parameters(input): Parameters<SubmitInput>) -> String {
        let forms = self.forms.read().await;
        let form = match forms.iter().find(|f| f.id == input.form_id) {
            Some(f) => f,
            None => return format!("Form {} not found", input.form_id),
        };
        let (valid, errors) = Self::run_validation(form, &input.data);
        serde_json::to_string_pretty(&serde_json::json!({"valid": valid, "errors": errors})).unwrap()
    }

    #[tool(description = "List submissions for a form")]
    async fn list_submissions(&self, Parameters(input): Parameters<FormIdInput>) -> String {
        let subs = self.submissions.read().await;
        let filtered: Vec<&Submission> = subs.iter().filter(|s| s.form_id == input.form_id).collect();
        serde_json::to_string_pretty(&filtered).unwrap()
    }

    #[tool(description = "Get a specific submission")]
    async fn get_submission(&self, Parameters(input): Parameters<IdInput>) -> String {
        let subs = self.submissions.read().await;
        match subs.iter().find(|s| s.id == input.id) {
            Some(s) => serde_json::to_string_pretty(s).unwrap(),
            None => format!("Submission {} not found", input.id),
        }
    }

    #[tool(description = "Get response analytics for a form (counts, averages, distributions)")]
    async fn get_analytics(&self, Parameters(input): Parameters<FormIdInput>) -> String {
        let forms = self.forms.read().await;
        let form = match forms.iter().find(|f| f.id == input.form_id) {
            Some(f) => f,
            None => return format!("Form {} not found", input.form_id),
        };
        let subs = self.submissions.read().await;
        let form_subs: Vec<&Submission> = subs.iter().filter(|s| s.form_id == input.form_id && s.valid).collect();
        let mut analytics = serde_json::json!({"form": form.name, "total_submissions": form.submission_count, "valid_submissions": form_subs.len()});
        for field in &form.fields {
            if matches!(field.field_type, FieldType::Rating) {
                let values: Vec<f64> = form_subs.iter().filter_map(|s| s.data.get(&field.label).and_then(|v| v.as_f64())).collect();
                if !values.is_empty() {
                    let avg = values.iter().sum::<f64>() / values.len() as f64;
                    analytics[&field.label] = serde_json::json!({"average": (avg * 10.0).round() / 10.0, "count": values.len()});
                }
            }
        }
        serde_json::to_string_pretty(&analytics).unwrap()
    }

    #[tool(description = "Delete a form and all its submissions")]
    async fn delete_form(&self, Parameters(input): Parameters<IdInput>) -> String {
        let mut forms = self.forms.write().await;
        let before = forms.len();
        forms.retain(|f| f.id != input.id);
        if forms.len() < before {
            self.submissions.write().await.retain(|s| s.form_id != input.id);
            format!("Deleted form {}", input.id)
        } else {
            format!("Form {} not found", input.id)
        }
    }
}

adk_mcp_sdk::mcp_2026_server! {
    server: FormsServer,
    task_tools: [],
    approval_tools: [],
    cache_ttl_ms: 60_000,
}
