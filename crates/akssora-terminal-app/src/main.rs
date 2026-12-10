use akssora_terminal_app::{App, AppEvent};
use winit::event_loop::EventLoop;

fn main() {
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--version" | "-V" => {
                println!(
                    "akssora {} ({})",
                    env!("CARGO_PKG_VERSION"),
                    std::env::consts::OS
                );
                return;
            }
            "--help" | "-h" => {
                println!(
                    "Akssora Terminal v{}\n\nUSAGE:\n  akssora [OPTIONS]\n\nOPTIONS:\n  -V, --version  Print version and platform information\n  -h, --help     Print this help message",
                    env!("CARGO_PKG_VERSION")
                );
                return;
            }
            _ => {}
        }
    }

    let event_loop = EventLoop::<AppEvent>::with_user_event()
        .build()
        .expect("failed to create winit event loop");
    let mut app = App::new();
    app.set_event_loop_proxy(event_loop.create_proxy());

    let _ = event_loop.run_app(&mut app);
}
