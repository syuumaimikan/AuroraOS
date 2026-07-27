use common::task::Task;

use super::queue::TaskQueue;



pub struct TaskManager {


queue:TaskQueue


}



impl TaskManager {


pub fn new(
queue:TaskQueue
)
->Self{


Self{

queue

}


}



pub async fn submit(
&self,
task:Task
){


self.queue
.push(task)
.await;


}



}