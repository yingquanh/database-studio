// 简单的GPUI测试程序
use gpui::prelude::*;

fn main() {
    Application::new().run(|cx| {
        let bounds = Bounds::centered(None, size(px(800.0), px(600.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| TestApp::new())
            },
        )
        .unwrap();
        cx.activate(true);
    });
}

struct TestApp;

impl TestApp {
    fn new() -> Self {
        Self
    }
}

// 尝试找到正确的View trait
impl gpui::View for TestApp {
    fn render(&mut self, cx: &mut gpui::ViewContext<Self>) -> impl gpui::IntoElement {
        // 尝试使用不同的UI组件API
        gpui::div().text("Hello World")
    }
}
