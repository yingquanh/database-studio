// 顶部面板模块
use eframe::{App, CreationContext};
use egui::{Ui, RichText, FontId, FontFamily};
use crate::localization::{LocalizationManager, Language};

/// 标题栏组件
pub struct TitleBar {
    localization_manager: LocalizationManager,
}

impl TitleBar {
    /// 创建新的标题栏实例
    pub fn new(localization_manager: LocalizationManager) -> Self {
        Self {
            localization_manager,
        }
    }
    
    /// 渲染标题栏
    pub fn render(&mut self, ui: &mut Ui) {
        ui.vertical(|ui| {
            // 标题栏标题
            ui.horizontal(|ui| {
                ui.label(RichText::new("顶部面板").strong().color(egui::Color32::WHITE).size(18.0));
            });
            ui.separator();
        });
    }
}
