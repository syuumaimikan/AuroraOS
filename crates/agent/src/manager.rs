use std::collections::HashMap;


use super::agent::Agent;



pub struct AgentManager {


    agents:
    HashMap<String,Box<dyn Agent>>


}



impl AgentManager {


pub fn new()
->Self{


Self{

agents:HashMap::new()

}


}



pub fn register(
&mut self,
agent:Box<dyn Agent>
){


let name =
agent.name()
.to_string();



self.agents.insert(
name,
agent
);


}



pub fn count(
&self
)
->usize{


self.agents.len()


}



}