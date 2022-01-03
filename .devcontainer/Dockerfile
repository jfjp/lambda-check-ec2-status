FROM --platform=x86_64 rust:1.57.0-buster

ARG USER_NAME=vscode
ARG USER_UID=1000
ARG GROUP_NAME=vscode
ARG GROUP_GID=1000
# ARG SAM_CLI_URL=https://github.com/aws/aws-sam-cli/releases/latest/download/aws-sam-cli-linux-x86_64.zip

RUN apt-get update
RUN DEBIAN_FRONTEND=noninteractive apt-get install -y curl unzip sudo python3-pip less

RUN pip3 uninstall jinja2 six
RUN pip3 install jinja2==2.11.3 \
    && pip3 install six
RUN pip3 install aws-sam-cli

# RUN curl -L ${SAM_CLI_URL} -o aws-sam-cli.zip \
#     && unzip aws-sam-cli.zip -d sam-installation \
#     && sudo ./sam-installation/install \
#     && rm -rf sam-installation aws-sam-cli.zip

RUN rustup toolchain add 1.57.0 \
    && rustup target add x86_64-unknown-linux-musl

RUN apt-get install -y sudo

RUN groupadd --gid $GROUP_GID $GROUP_NAME \
    && useradd --uid $USER_UID --gid $GROUP_GID -m $USER_NAME \
    && echo "$USER_NAME ALL=(root) NOPASSWD:ALL" > /etc/sudoers.d/$USER_NAME \
    && chmod 440 /etc/sudoers.d/$USER_NAME

RUN apt-get install -y musl-tools musl-dev
RUN apt-get install -y build-essential
RUN yes | apt-get install -y gcc-x86-64-linux-gnu
ENV RUSTFLAGS='-C linker=x86_64-linux-gnu-gcc'

USER $USER_NAME

CMD [ "/bin/bash", "-l" ]