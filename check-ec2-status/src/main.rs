use tokio;
use aws_sdk_ec2::Client;

#[tokio::main]
async fn main() {
    let shared_config = aws_config::load_from_env().await;
    println!("Hello, world!");
}
