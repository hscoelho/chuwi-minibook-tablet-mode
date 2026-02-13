RELEASE_FOLDER := "target/release/"
APP_NAME := "chuwi-minibook-tablet-mode"
APP_PATH := RELEASE_FOLDER + APP_NAME
BIN_DEST := "/usr/local/bin/" + APP_NAME
SERVICE_SRC := "tablet-mode.service"
SERVICE_DEST := "/etc/systemd/system/" + SERVICE_SRC

run-debug:
  cargo build
  sudo RUST_LOG=trace target/debug/chuwi-minibook-tablet-mode

run:
  cargo build --release
  sudo target/release/chuwi-minibook-tablet-mode

# Install a service that runs the executable as root on start
install:
    @echo "Installing {{APP_NAME}}..."
    
    sudo install -m 755 -o root -g root {{APP_PATH}} {{BIN_DEST}}
    
    sudo install -m 644 -o root -g root {{SERVICE_SRC}} {{SERVICE_DEST}}
    
    # 3. Reload systemd and kick off the service
    sudo systemctl daemon-reload
    sudo systemctl enable --now {{SERVICE_SRC}}
    @echo "Installation successful. {{APP_NAME}} is now a system service."

# Stop and remove everything
uninstall:
    @echo "Removing {{APP_NAME}}..."
    sudo systemctl stop {{SERVICE_SRC}} || true
    sudo systemctl disable {{SERVICE_SRC}} || true
    sudo rm -f {{SERVICE_DEST}}
    sudo rm -f {{BIN_DEST}}
    sudo systemctl daemon-reload
    @echo "Cleanup complete."
