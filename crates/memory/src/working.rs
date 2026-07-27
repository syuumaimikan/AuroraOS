use std::collections::HashMap;

pub struct WorkingMemory {
    data: HashMap<String, String>,
}

impl WorkingMemory {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn insert(&mut self, key: String, value: String) {
        self.data.insert(key, value);
    }
}
