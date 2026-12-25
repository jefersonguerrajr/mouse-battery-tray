//! Lê a bateria uma vez e mostra no console: `cargo run --example ler`

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = hidapi::HidApi::new()?;
    println!("{:?}", scyrox_tray::device::read(&mut api));
    Ok(())
}
