use uuid::Uuid;

#[derive(Debug, Clone)]

pub struct TaskResult {
    pub task_id: Uuid,

    pub success: bool,

    pub output: String,
}

impl TaskResult {
    pub fn success(id: Uuid, output: String) -> Self {
        Self {
            task_id: id,

            success: true,

            output,
        }
    }
}
