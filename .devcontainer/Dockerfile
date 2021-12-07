FROM mcr.microsoft.com/vscode/devcontainers/rust:latest

# ARG SAM_CLI_URL=https://github.com/aws/aws-sam-cli/releases/latest/download/aws-sam-cli-linux-x86_64.zip

RUN apt-get update
RUN DEBIAN_FRONTEND=noninteractive apt-get install -y curl unzip sudo python3-pip

RUN pip3 uninstall jinja2 six
RUN pip3 install jinja2==2.11.3 \
    && pip3 install six
RUN pip3 install aws-sam-cli

# RUN curl -L ${SAM_CLI_URL} -o aws-sam-cli.zip \
#     && unzip aws-sam-cli.zip -d sam-installation \
#     && sudo ./sam-installation/install \
#     && rm -rf sam-installation aws-sam-cli.zip

RUN rustup toolchain add 1.57.0 \
    && rustup target add aarch64-unknown-linux-musl
