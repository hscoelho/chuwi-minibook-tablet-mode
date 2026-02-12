run:
  cargo build
  sudo target/debug/chuwi-minibook-tablet-mode

run-release:
  cargo build --release
  sudo target/release/chuwi-minibook-tablet-mode
