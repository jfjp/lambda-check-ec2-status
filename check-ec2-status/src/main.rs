use std::sync::Arc;
use aws_config::default_provider::credentials::default_provider;
use aws_config::meta::region::RegionProviderChain;
use aws_config::sts::AssumeRoleProvider;
use aws_sdk_ec2::model::Filter;
use aws_types::credentials::ProvideCredentials;
use aws_types::region::Region;
use tokio;
use aws_sdk_ec2;
use aws_sdk_sts;

async fn assume_role(role_arn: &str) -> AssumeRoleProvider {
    let default_provider = Arc::new(default_provider().await) as Arc<dyn ProvideCredentials + 'static>;
    let credentials_provider = AssumeRoleProvider::builder(role_arn).region(Region::from_static("aws-global")).build(default_provider);
    credentials_provider
}

#[tokio::main]
async fn main() {
    let role_arn = std::env::var("ROLE_ARN").unwrap();
    let credentials_provider = assume_role(&role_arn).await;
    let region_provider = RegionProviderChain::default_provider().or_else("us-east-1");
    let shared_config = aws_config::from_env()
        // just to get regions from ec2 service
        .region(region_provider) // Region::from_static("us-east-1"))
        .credentials_provider(credentials_provider)
        .load()
        .await;

    if cfg!(debug_assertions) {
        let client = aws_sdk_sts::Client::new(&shared_config);
        match client.get_caller_identity().send().await {
            Ok(r) => { println!("arn={}", r.arn().unwrap()); },
            Err(e) => { panic!("{}", e); }
        };
    }

    let regions = get_regions(&shared_config).await;
    for region in regions {
        let region = to_aws_region(region);
        let instances = get_ec2_instances(&shared_config, region).await.unwrap();
        let instances = get_target_instances(instances);
        for instance in instances {
                println!("Instance ID: {}", instance.instance_id.unwrap());
                println!("State:       {:?}", instance.state.unwrap().name.unwrap());
                let tags = instance.tags.unwrap_or_default();
                for tag in tags {
                    println!("tag {}={}", tag.key().unwrap_or_default(), tag.value().unwrap_or_default());
                }
                println!();
        }
    }
    println!("---- end ----");
}

async fn get_regions(shared_config: &aws_config::Config) -> Vec<aws_sdk_ec2::model::Region> {
    let ec2 = aws_sdk_ec2::Client::new(&shared_config);
    let regions_resp = ec2.describe_regions().all_regions(false).send().await.unwrap();
    regions_resp.regions.unwrap_or_default()
}

fn to_aws_region(ec2_region: aws_sdk_ec2::model::Region) -> aws_types::region::Region {
    let region_name = ec2_region.region_name.unwrap_or_default();
    let region_name = region_name.clone();
    println!("region={}", region_name);
    Region::new(region_name)
}

async fn get_ec2_instances(shared_config: &aws_config::Config, region: Region) -> Result<Vec<aws_sdk_ec2::model::Instance>, Box<dyn std::error::Error>> {
    let config = aws_sdk_ec2::config::Builder::from(shared_config).region(Region::from(region)).build();
    let ec2 = aws_sdk_ec2::Client::from_conf(config);
    let resp = ec2.describe_instances()
        .filters(Filter::builder().name("instance-state-name").values("running").build() )
        .send().await.unwrap();
    let mut result = vec![];
    if resp.reservations().unwrap_or_default().is_empty() {
        println!("no instance");
    } else {
        for reservation in resp.reservations.unwrap_or_default() {
            for instance in reservation.instances.unwrap_or_default() {
                result.push(instance);
            }
        }
    }
    Ok(result)
}

fn get_target_instances(instances: Vec<aws_sdk_ec2::model::Instance>) -> Vec<aws_sdk_ec2::model::Instance> {
    let mut result = vec![];
    for instance in instances {
       if instance.tags.is_none() {
           continue;
       }
       let tags = instance.tags.as_ref().unwrap();
       let tags: Vec<&aws_sdk_ec2::model::Tag> = tags.into_iter().filter(|tag| tag.key.is_some())
            .filter(|tag| tag.key.as_ref().unwrap().eq_ignore_ascii_case("Environment")
                                && tag.value.as_ref().unwrap().eq_ignore_ascii_case("production"))
            .collect();
        if tags.is_empty() == false {
            // production instance
            continue;
        }
        result.push(instance);
    }
    result
}