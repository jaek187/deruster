mod app;
mod launcher;

use launcher::launch_app;

#[macroquad::main("deruster")]
async fn main() {
    launch_app().await;
}
