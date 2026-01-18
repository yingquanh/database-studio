// 数据库管理工具主入口
use eframe::{App, CreationContext};
use egui::{Context, FontDefinitions, FontFamily};

// 导入应用程序模块
mod app;
mod connection;
mod localization;
mod utils;
mod ui;

use crate::app::DatabaseApp;

/// 配置字体以支持中文显示
fn configure_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    
    // 添加系统默认的中文字体
        fonts.font_data.insert(
            "system_font".to_string(),
            egui::FontData::from_static(include_bytes!("/System/Library/Fonts/Hiragino Sans GB.ttc"))
        );
    
    // 将中文字体添加到 proportional 字体族中
    fonts.families.get_mut(&FontFamily::Proportional).unwrap()
        .insert(0, "system_font".to_string());
    
    // 应用字体配置
    ctx.set_fonts(fonts);
}

fn main() {
    // 初始化日志
    env_logger::init();
    
    // 设置EGUI选项
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 800.0])  // 增大窗口尺寸
            .with_min_inner_size([1200.0, 600.0])  // 设置最小尺寸为1200*600
            // macOS窗口标题栏设置
            .with_decorations(true)  // 隐藏系统标题栏和按钮
            .with_title_shown(true)    // 隐藏标题
            .with_titlebar_buttons_shown(true)  // 隐藏系统标题栏按钮
            .with_titlebar_shown(false),  // 隐藏标题栏
        default_theme: eframe::Theme::Light,
        ..Default::default()
    };
    
    // 创建临时本地化管理器来获取初始窗口标题
    let temp_locale_manager = localization::LocalizationManager::new();
    let app_title = temp_locale_manager.translate("app-title").to_string();
    
    // 启动应用程序
    match eframe::run_native(
        &app_title,
        options,
        Box::new(|cc| {
            // 配置字体以支持中文显示
            configure_fonts(&cc.egui_ctx);
            Box::new(DatabaseApp::new(cc))
        })
    ) {
        Ok(_) => println!("应用程序正常退出"),
        Err(e) => println!("应用程序启动失败: {:?}", e),
    }
}