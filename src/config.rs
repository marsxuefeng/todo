use std::path::PathBuf;

pub fn get_data_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".todo.json")
}

#[allow(dead_code)]
pub fn get_data_dir_path() -> std::path::PathBuf {
    get_data_dir()
}