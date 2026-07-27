use aurora_core::engine::AuroraEngine;

#[tokio::main]

async fn main() {
    tracing_subscriber::fmt::init();

    println!(
        "
====================
 AuroraOS
 AI Research OS
====================
"
    );

    let engine = AuroraEngine::new();

    engine.start().await;
}
