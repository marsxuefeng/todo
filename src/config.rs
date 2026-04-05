use std::path::PathBuf;

pub fn get_data_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("todo")
        .join("todos.json")
}

#[allow(dead_code)]
pub fn get_data_dir_path() -> std::path::PathBuf {
    get_data_dir()
}