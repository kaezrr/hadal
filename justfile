export RUST_LOG := "info"

run:
    cargo run

build-run: shaderc
    cargo run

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
