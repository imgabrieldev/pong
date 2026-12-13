use macroquad::miniquad::conf::{LinuxBackend, Platform};
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "pong".to_owned(),
        platform: Platform {
            linux_backend: LinuxBackend::WaylandWithX11Fallback,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        clear_background(BLACK);
        draw_text("pong", 20.0, 40.0, 40.0, WHITE);
        next_frame().await
    }
}
