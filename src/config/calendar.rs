pub fn current_month() -> String {
    chrono::Utc::now().format("%Y-%m").to_string()
}
