use anyhow::Result;
use redis::AsyncCommands;
use redis::aio::ConnectionManager; // Correct import path
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize, Deserialize)]
struct Job { id: String, data: String }

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    
    // POINT TO RAILWAY REDIS IF AVAILABLE, ELSE LOCALHOST
    let redis_url = std::env::var("REDIS_URL").unwrap_or("redis://127.0.0.1:6379".into());
    let client = redis::Client::open(redis_url)?;
    
    // Explicit type for the connection manager
    let mut conn: ConnectionManager = ConnectionManager::new(client).await?;

    println!("🔱 Rust Blade Active. Watching 'spartan_queue'...");

    loop {
        // Correcting the return type for blpop: Option<(String, String)>
        match conn.blpop::<&str, Option<(String, String)>>("spartan_queue", 0.0).await {
            Ok(Some((_, json_str))) => {
                if let Ok(job) = serde_json::from_str::<Job>(&json_str) {
                    println!("🚀 Processing Job: {}", job.id);
                    tokio::time::sleep(Duration::from_millis(50)).await; 
                    println!("✅ Job {} Completed", job.id);
                }
            }
            Ok(None) => {
                // This happens if there's a timeout (not possible with 0.0)
            }
            Err(e) => println!("⚠️ Redis Error: {}", e),
        }
    }
}
