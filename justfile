set dotenv-load
set dotenv-override

target_arch := "aarch64-unknown-linux-gnu"

deploy_dir := "/tmp/"
deploy_bin := "brokenithm-plus"
deploy_path := deploy_dir + deploy_bin
deploy_user := env('DEPLOY_USER', 'user')
dest_ip := env('DEST_IP')

build:
    cross build --target {{target_arch}}

build-release:
    cross build --target {{target_arch}} --release

deploy: build
    @echo "Deploying application..."
    rsync -avz target/{{target_arch}}/debug/{{deploy_bin}} {{deploy_user}}@{{dest_ip}}:{{deploy_path}}

deploy-release: build-release
    @echo "Deploying release version of application..."
    rsync -avz target/{{target_arch}}/release/{{deploy_bin}} {{deploy_user}}@{{dest_ip}}:{{deploy_path}}

run: build deploy
    @echo "Running application..."
    ssh -t {{deploy_user}}@{{dest_ip}} "exec {{deploy_path}}"
