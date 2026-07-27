use agent::manager::AgentManager;

use supervisor_agent::SupervisorAI;

pub fn load_agents() -> AgentManager {
    let mut manager = AgentManager::new();

    manager.register(Box::new(SupervisorAI));

    manager
}
