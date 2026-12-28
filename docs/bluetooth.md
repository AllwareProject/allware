# Bluetooth greetings

From the repository root, run:

```sh
cargo run --locked --features bluetooth -- --bluetooth
```

Allware scans for Bluetooth Low Energy devices using the first available adapter.
It greets each detected device with a usable name once per scan. If Bluetooth
is unavailable or the scan finds no usable names, Allware prints `Hello, world!`.

On Linux (including Raspberry Pi OS), install BlueZ and the D-Bus development
headers (`bluez`, `libdbus-1-dev`, and `pkg-config` on Debian-based systems).
On macOS, allow Bluetooth access for your terminal in System Settings.
