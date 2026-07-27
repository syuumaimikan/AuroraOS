use uuid::Uuid;

#[derive(Debug, Clone)]

pub enum TaskStatus {
    Created,

    Running,

    Completed,

    Failed,
}

#[derive(Debug, Clone)]

pub struct Task {
    pub id: Uuid,

    pub title: String,

    pub description: String,

    pub priority: u8,

    pub status: TaskStatus,
}

impl Task {
    pub fn new(title: &str, description: &str) -> Self {
        Self {
            id: Uuid::new_v4(),

            title: title.into(),

            description: description.into(),

            priority: 1,

            status: TaskStatus::Created,
        }
    }
}
