use async_trait::async_trait;


use common::{
    context::Context,
    error::AuroraError
};



pub type AgentResult =
Result<String,AuroraError>;



#[async_trait]

pub trait Agent:
Send+Sync {


    fn name(&self)
    -> &'static str;



    async fn initialize(
        &mut self
    )->AgentResult;



    async fn execute(
        &self,
        ctx:Context
    )->AgentResult;


}