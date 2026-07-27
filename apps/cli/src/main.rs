use common::task::Task;

use aurora_core::engine::AuroraEngine;

#[tokio::main]

async fn main() {
    tracing_subscriber::fmt::init();

    let mut engine = AuroraEngine::new();

    engine.start().await;

    let task = Task::new("Analyze Rust optimization", "Find memory improvement");

    engine.tasks.submit(task).await;
}
