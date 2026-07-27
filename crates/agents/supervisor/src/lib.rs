use async_trait::async_trait;


use agent::agent::Agent;


use common::{
context::Context,
error::AuroraError
};



pub struct SupervisorAI;



#[async_trait]

impl Agent for SupervisorAI {



fn name(&self)
-> &'static str
{

"SupervisorAI"

}




async fn initialize(
&mut self
)
->Result<String,AuroraError>
{


println!(
"Supervisor AI initialized"
);



Ok(
"ready".into()
)


}





async fn execute(
&self,
ctx:Context
)
->Result<String,AuroraError>
{


println!(
"Supervisor processing: {}",
ctx.task.title
);



Ok(
"Task analyzed".into()
)


}


}