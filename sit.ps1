type -a rustc
type -a cargo
type -a rustup

rustc --version
cargo --version

rustup show
rustup show active-toolchain
rustup override list

rustup which rustc
rustup which cargo

env | grep -E '^(RUST|CARGO)'
cargo check --workspace
cargo fmt --all
./3_build_and_test.sh

cargo update
./2_install_deps.sh

cargo fmt --all
cargo clippy --locked --workspace --all-targets -- -D warnings

./5_release_wasm.sh
./4_run.sh

cargo run --locked --release --example generate_reference_images
