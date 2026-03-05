use std::env;
use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct FrictionEvent {
    timestamp: String,
    keyword: String,
    context: String,
    source: String, // "screen" or "audio"
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    
    let webhook_url = env::var("N8N_WEBHOOK_URL")
        .expect("N8N_WEBHOOK_URL must be set");
    
    let keywords = env::var("FRICTION_KEYWORDS")
        .unwrap_or_else(|_| "Backorder,CDK Error,Pending Authorization,Wait,Delayed".to_string());
    
    println!("ServiceSync-Pipe starting...");
    println!("Monitoring for friction keywords: {}", keywords);
    
    // TODO: Initialize Screenpipe connection
    // TODO: Set up OCR monitoring
    // TODO: Set up audio monitoring
    
    loop {
        // TODO: Process Screenpipe events
        // TODO: Detect friction keywords
        // TODO: Send webhook when detected
        
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
}

async fn send_friction_event(webhook_url: &str, event: FrictionEvent) -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let response = client
        .post(webhook_url)
        .json(&event)
        .send()
        .await?;
    
    println!("Friction event sent: {:?} - Status: {}", event, response.status());
    Ok(())
}

fn detect_friction(text: &str, keywords: &[&str]) -> Option<String> {
    for keyword in keywords {
        let re = Regex::new(&format!(r"(?i){}", regex::escape(keyword))).unwrap();
        if re.is_match(text) {
            return Some(keyword.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_friction_detection() {
        let keywords = vec!["Backorder", "CDK Error", "Wait"];
        
        assert_eq!(
            detect_friction("Part is on Backorder", &keywords),
            Some("Backorder".to_string())
        );
        
        assert_eq!(
            detect_friction("CDK Error: Connection timeout", &keywords),
            Some("CDK Error".to_string())
        );
        
        assert_eq!(
            detect_friction("Normal operation", &keywords),
            None
        );
    }
}
