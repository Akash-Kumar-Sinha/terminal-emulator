use akssora_terminal_app::{App, AppEvent};
use winit::event_loop::EventLoop;

fn main() {
    let event_loop = EventLoop::<AppEvent>::with_user_event()
        .build()
        .expect("failed to create winit event loop");
    let mut app = App::new();
    app.set_event_loop_proxy(event_loop.create_proxy());

    let _ = event_loop.run_app(&mut app);
}
