use event::bus::EventBus;

use scheduler::Scheduler;

use agent::runtime::AgentRuntime;

use crate::agent_loader::load_agents;

use task::{manager::TaskManager, queue::TaskQueue};

pub struct AuroraEngine {
    pub events: EventBus,

    pub scheduler: Scheduler,

    pub agents: AgentRuntime,

    pub tasks: TaskManager,
}

impl AuroraEngine {
    pub fn new() -> Self {
        let (queue, receiver) = TaskQueue::new();

        let manager = TaskManager::new(queue);

        Self {
            events: EventBus::new(),

            scheduler: Scheduler::new(receiver),

            agents: AgentRuntime::new(load_agents()),

            tasks: manager,
        }
    }
    pub async fn start(&mut self) {
        println!("AuroraOS Core Started");

        self.agents.start().await;

        self.scheduler.start().await;
    }
}
