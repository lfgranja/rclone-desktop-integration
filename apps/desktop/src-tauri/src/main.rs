fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Bounded capacity probe only: no product window, context generation, or event loop.
    let _ = tauri::Builder::default();
    Ok(())
}
