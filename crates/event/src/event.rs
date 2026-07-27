#[derive(Debug, Clone)]

pub enum Event {
    Startup,

    Shutdown,

    TaskCreated { id: String },

    TaskStarted { id: String },

    TaskCompleted { id: String },

    AgentStarted { name: String },

    AgentFinished { name: String },
}
