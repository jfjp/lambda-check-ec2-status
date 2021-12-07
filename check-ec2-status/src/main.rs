use tokio;
use aws_sdk_ec2::Client;
use aws_sdk_sts::Client;

#[tokio::main]
async fn main() {
    let shared_config = aws_config::load_from_env().await;
    let client = aws_sdk_sts::Client::new(&shared_config);
    println!("Hello, world!");
}
