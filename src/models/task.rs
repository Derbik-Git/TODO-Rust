use chrono::prelude::*;

#[derive(Debug, Clone)] //debug - вывод в консоль, clone - копирование
pub struct Task {
    pub id: i64,
    pub title: String,
    pub description: Option<String>, //позволяет быть не обязательным за счёт Option
    pub status: String,
    pub created_at: String,
}

impl Task {
    pub fn new(title: String, description: Option<String>) -> Self {
        Self {
            id: 0,
            title,
            description,
            status: "Todo".to_string(),
            created_at: Utc::now().to_rfc3339(),
        }
    }
}