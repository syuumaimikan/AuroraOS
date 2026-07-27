pub struct Scheduler;

impl Scheduler {
    pub fn new() -> Self {
        Self
    }

    pub async fn start(&self) {
        println!("Scheduler started");
    }
}
