// 右侧面板模块
use eframe::{App, CreationContext};
use egui::{Ui, RichText, ScrollArea};
use crate::localization::{LocalizationManager, Language};

/// 右侧面板组件
pub struct RightPanel {
    localization_manager: LocalizationManager,
}

impl RightPanel {
    /// 创建新的右侧面板实例
    pub fn new(localization_manager: LocalizationManager) -> Self {
        Self {
            localization_manager,
        }
    }
    
    /// 渲染右侧面板
    pub fn render(&mut self, ui: &mut Ui) {
        ui.vertical(|ui| {
            // 右侧面板标题
            ui.label(RichText::new("右侧面板").strong().color(egui::Color32::WHITE).size(16.0));
            ui.separator();
            
            // 右侧面板内容
            ui.label("数据库属性信息");
            ui.label("表属性信息");
        });
    }
}
