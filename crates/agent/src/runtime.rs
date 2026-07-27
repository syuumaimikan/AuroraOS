use super::manager::AgentManager;



pub struct AgentRuntime {


manager:AgentManager


}



impl AgentRuntime {


pub fn new(
manager:AgentManager
)
->Self{


Self{

manager

}


}



pub async fn start(
&self
){


println!(
"Agent Runtime Started"
);



println!(
"Loaded Agents: {}",
self.manager.count()
);


}



}