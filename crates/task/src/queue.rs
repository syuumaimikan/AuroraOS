use tokio::sync::mpsc;

use common::task::Task;

pub struct TaskQueue {
    sender: mpsc::Sender<Task>,
}

pub struct TaskReceiver {
    receiver: mpsc::Receiver<Task>,
}

impl TaskQueue {
    pub fn new() -> (Self, TaskReceiver) {
        let (tx, rx) = mpsc::channel(100);

        (Self { sender: tx }, TaskReceiver { receiver: rx })
    }

    pub async fn push(&self, task: Task) {
        let _ = self.sender.send(task).await;
    }
}

impl TaskReceiver {
    pub async fn next(&mut self) -> Option<Task> {
        self.receiver.recv().await
    }
}
