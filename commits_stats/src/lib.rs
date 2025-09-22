use std::collections::HashMap;
use chrono::{Datelike, IsoWeek, Weekday};

pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut commits_map = HashMap::new();
    if let json::JsonValue::Array(commits) = data {
        for commit_data in commits {
            if let Some(date_str) = commit_data["commit"]["author"]["date"].as_str() {
                if let Ok(datetime) = chrono::DateTime::parse_from_rfc3339(date_str) {
                    let iso_week = datetime.iso_week();
                    let week_key = format!("{}-W{}", iso_week.year(), iso_week.week());
                    *commits_map.entry(week_key).or_insert(0) += 1;
                }
            }
        }
    }
    commits_map
}

pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut commits_map = HashMap::new();
    if let json::JsonValue::Array(commits) = data {
        for commit_data in commits {
            if let Some(author_login) = commit_data["author"]["login"].as_str() {
                *commits_map.entry(author_login.to_string()).or_insert(0) += 1;
            }
        }
    }
    commits_map
}
