export RUST_LOG := "info"

run *args:
    cargo run -- {{args}}

build-run *args: build 
    cargo run -- {{args}}

build: shaderc
    cargo build

shaderc:
    #!/bin/sh
    mkdir -p ./res/shaders-wgsl
    for shader in ./res/shaders/*.slang; do
        name=$(basename "$shader" .slang)
        printf "compiling %s... " "$shader"
        slangc "$shader" -target wgsl -o "./res/shaders-wgsl/$name.wgsl"
        printf "done\n"
    done
