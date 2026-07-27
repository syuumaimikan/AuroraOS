use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Task {
    pub id: Uuid,

    pub title: String,

    pub description: String,

    pub priority: u8,
}

impl Task {
    pub fn new(title: &str, description: &str) -> Self {
        Self {
            id: Uuid::new_v4(),

            title: title.into(),

            description: description.into(),

            priority: 1,
        }
    }
}
