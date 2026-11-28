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
