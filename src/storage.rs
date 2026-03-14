use crate::task::Task;
use std::path::{Path, PathBuf};

pub fn default_path() -> PathBuf {
    let home = std::env::var("HOME").expect("Variable HOME no está definida");
    PathBuf::from(home).join(".task-cli").join("tasks.json")
}

pub fn load(path: &Path) -> Result<Vec<Task>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }

    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("No se pudo leer {}: {e}", path.display()))?;

    serde_json::from_str(&content).map_err(|e| format!("JSON inválido en {}: {e}", path.display()))
}

pub fn save(path: &Path, tasks: &[Task]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear directorio {}: {e}", parent.display()))?;
    }

    let json = serde_json::to_string_pretty(tasks)
        .map_err(|e| format!("Error serializando tareas: {e}"))?;

    std::fs::write(path, json).map_err(|e| format!("No se pudo escribir {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn load_returns_empty_vec_when_file_missing() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nonexistent.json");
        let result = load(&path).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tasks.json");

        let tasks = vec![
            Task::new(1, "Aprender Rust".to_string()),
            Task::new(2, "Escribir tests".to_string()),
        ];

        save(&path, &tasks).unwrap();
        let loaded = load(&path).unwrap();

        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].id, 1);
        assert_eq!(loaded[0].title, "Aprender Rust");
        assert!(!loaded[0].done);
        assert_eq!(loaded[1].id, 2);
        assert_eq!(loaded[1].title, "Escribir tests");
    }
}
