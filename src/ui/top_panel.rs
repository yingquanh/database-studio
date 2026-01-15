// 顶部面板模块
use eframe::{App, CreationContext};
use egui::{Ui, RichText, FontId, FontFamily};
use crate::localization::{LocalizationManager, Language};

/// 顶部面板组件
pub struct TopPanel {
    localization_manager: LocalizationManager,
}

impl TopPanel {
    /// 创建新的顶部面板实例
    pub fn new(localization_manager: LocalizationManager) -> Self {
        Self {
            localization_manager,
        }
    }
    
    /// 渲染顶部面板
    pub fn render(&mut self, ui: &mut Ui) {
        ui.vertical(|ui| {
            // 顶部面板标题
            ui.horizontal(|ui| {
                ui.label(RichText::new("顶部面板").strong().color(egui::Color32::WHITE).size(18.0));
            });
            ui.separator();
        });
    }
}
