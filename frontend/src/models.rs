use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChangelogEntry {
    pub version: String,
    pub date: String,
    pub tag: String,
    pub title: String,
    pub items: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateRequest {
    pub id: u64,
    pub name: String,
    pub req_type: String,
    pub text: String,
    pub votes: u32,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Landmark {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub cat_label: &'static str,
    pub address: &'static str,
    pub real_info: &'static str,
    pub game_role: &'static str,
    pub danger: &'static str,
    pub reward: &'static str,
}
