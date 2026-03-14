use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

impl Task {
    pub fn new(id: u32, title: String) -> Self {
        Task {
            id,
            title,
            done: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_task_is_not_done() {
        let task = Task::new(1, String::from("Aprender Rust"));
        assert!(!task.done);
        assert_eq!(task.id, 1);
        assert_eq!(task.title, "Aprender Rust")
    }

    #[test]
    fn task_serializes_to_json() {
        let task = Task::new(42, "Test".to_string());
        let json = serde_json::to_string(&task).unwrap();
        assert!(json.contains("\"id\":42"));
        assert!(json.contains("\"title\":\"Test\""));
        assert!(json.contains("\"done\":false"));

        let recovered: Task = serde_json::from_str(&json).unwrap();
        assert_eq!(recovered.id, task.id);
        assert_eq!(recovered.title, task.title);
    }
}
