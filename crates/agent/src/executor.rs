use common::context::Context;

use common::error::AuroraError;

use super::agent::Agent;

pub struct AgentExecutor;

impl AgentExecutor {
    pub async fn execute(agent: &dyn Agent, ctx: Context) -> Result<String, AuroraError> {
        agent.execute(ctx).await
    }
}
