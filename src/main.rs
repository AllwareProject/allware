#[cfg(feature = "bluetooth")]
mod bluetooth;

fn main() {
    println!("Hello, world!");

    #[cfg(feature = "bluetooth")]
    if std::env::args_os().skip(1).any(|arg| arg == "--bluetooth") {
        bluetooth::greet_nearby_devices();
    }
}
