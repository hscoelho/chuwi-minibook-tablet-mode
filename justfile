run-debug:
  cargo build
  sudo RUST_LOG=trace target/debug/chuwi-minibook-tablet-mode

run:
  cargo build --release
  sudo target/release/chuwi-minibook-tablet-mode
