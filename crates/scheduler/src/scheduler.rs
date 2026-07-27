use task::queue::TaskReceiver;

pub struct Scheduler {
    receiver: TaskReceiver,
}

impl Scheduler {
    pub fn new(receiver: TaskReceiver) -> Self {
        Self { receiver }
    }

    pub async fn start(&mut self) {
        println!("Scheduler started");

        while let Some(task) = self.receiver.next().await {
            println!("Running task: {}", task.title);
        }
    }
}
