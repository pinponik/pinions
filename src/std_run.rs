use crate::*;

use vello::util::{RenderContext, RenderSurface};
use vello::wgpu::{self, Device};
use vello::{Renderer, RendererOptions, Scene};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

struct WindowState {
    window: Arc<Window>,
    ctx: vello_cpu::RenderContext,
}

struct Application<A: App<T, W>, const T: usize, const W: usize> {
    windows: Vec<Option<WindowState>>,
    app: A,
    ctx: Ctx<T, W>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: vello::Renderer,
}

impl WindowState {}

impl<A: App<T, W>, const T: usize, const W: usize> ApplicationHandler for Application<A, T, W> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        for i in 0..W {
            let win = event_loop
                .create_window(Window::default_attributes())
                .unwrap();
            self.windows[i] = Some(WindowState {
                window: Arc::new(win),
                ctx: vello_cpu::RenderContext::new(16, 16),
            });
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                for window in self.ctx.windows.iter_mut() {
                    window.should_close = true;
                }
            }
            WindowEvent::RedrawRequested => {
                for i in 0..self.ctx.windows.len() {
                    if let Some(_) = &mut self.windows[i] {
                        self.windows[i].as_ref().unwrap().window.request_redraw();
                    }
                }
            }
            _ => {}
        }
    }
}

pub fn run<const T: usize, const W: usize, A: App<T, W>>(app: A) {
    let (device, queue) = pollster::block_on(async {
        let instance = wgpu::Instance::default();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await
            .expect("No suitable GPU adapters found on the system!");
        adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .expect("Failed to create device")
    });

    let renderer = vello::Renderer::new(&device, RendererOptions::default())
        .expect("Failed to create renderer");
    let mut appl = Application {
        windows: Vect::new(),
        app: app,
        ctx: Ctx::new(),
        device: device,
        queue: queue,
        renderer: renderer,
    };
    appl.app.run(&mut appl.ctx);
    let event_loop = EventLoop::new().unwrap();
    if let Flow::Wait = appl.ctx.flow {
        event_loop.set_control_flow(ControlFlow::Wait);
    } else {
        event_loop.set_control_flow(ControlFlow::Poll);
    }
    event_loop.run_app(&mut appl);
}
