.PHONY: sam_build sam_deploy build clean test

sam_build:
	sam build

sam_deploy:
	sam deploy --region ap-northeast-1

build-TestCheckRunningEC2Function:
	cp ./target/lambda/check-ec2-status/bootstrap ${ARTIFACTS_DIR}/bootstrap

build:
	cargo lambda build --release --target aarch64-unknown-linux-gnu --target-dir ./target

test:
	cargo test --target aarch64-unknown-linux-gnu --release

clean:
	cargo clean --target-dir ./target