mod app;
mod launcher;

use launcher::launch_app;

#[macroquad::main("deruster")]
async fn main() -> std::io::Result<()> {
    launch_app().await?;
    Ok(())
}
