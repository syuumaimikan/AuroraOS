use event::bus::EventBus;

use scheduler::Scheduler;

pub struct AuroraEngine {
    pub events: EventBus,

    pub scheduler: Scheduler,
}

impl AuroraEngine {
    pub fn new() -> Self {
        Self {
            events: EventBus::new(),

            scheduler: Scheduler::new(),
        }
    }

    pub async fn start(&self) {
        println!("AuroraOS Core Started");

        self.scheduler.start().await;
    }
}
