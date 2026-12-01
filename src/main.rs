use hadal::Application;

fn main() -> anyhow::Result<()> {
    env_logger::builder().format_timestamp(None).init();
    log_panics::init();

    let event_loop = winit::event_loop::EventLoop::new()?;
    let mut application = Application::default();

    event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);

    Ok(event_loop.run_app(&mut application)?)
}
