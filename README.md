# Forms MCP Server

[![Crates.io](https://img.shields.io/crates/v/mcp-forms.svg)](https://crates.io/crates/mcp-forms)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

Form builder and submissions for AI agents — create forms, validate inputs, collect responses, analyze results. 11 tools with field validation and response analytics.

## Tools (11)

| Tool | Purpose | Risk |
|------|---------|------|
| `list_forms` | List all forms | read_only |
| `get_form` | Get form with fields | read_only |
| `create_form` | Create a form with fields | internal_write |
| `add_field` | Add a field to a form | internal_write |
| `publish_form` | Publish form for submissions | internal_write |
| `submit_form` | Submit with validation | internal_write |
| `validate_submission` | Validate without submitting | read_only |
| `list_submissions` | List form responses | read_only |
| `get_submission` | Get a specific response | read_only |
| `get_analytics` | Response analytics (averages, counts) | read_only |
| `delete_form` | Delete form and submissions | destructive |

## Field Types

text, email, number, date, select, multi_select, checkbox, textarea, file, rating

## Installation

```bash
cargo install mcp-forms
```

## Configuration

No configuration needed — starts with demo forms (Customer Feedback, New Hire Onboarding).

```json
{ "mcpServers": { "forms": { "command": "mcp-forms" } } }
```

## License

Apache-2.0 — Part of [ADK-Rust Enterprise](https://enterprise.adk-rust.com)
