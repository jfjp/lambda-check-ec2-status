.PHONY: sam_build sam_deploy build clean test

sam_build:
	sam build

sam_deploy:
	sam deploy --region ap-northeast-1

build-TestCheckRunningEC2Function:
	cp ./target/x86_64-unknown-linux-musl/release/check-ec2-status* ${ARTIFACTS_DIR}/bootstrap

${ARTIFACTS_DIR}/check-ec2-status*: ./target/x86_64-unknown-linux-musl/release/check-ec2-status*
	cp ./target/x86_64-unknown-linux-musl/release/check-ec2-status* ${ARTIFACTS_DIR}/.

build:
	cargo build --target x86_64-unknown-linux-musl --release --target-dir ./target

test:
	cargo test --target x86_64-unknown-linux-musl --release

clean:
	cargo clean --target-dir ./target