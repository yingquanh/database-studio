// 左侧面板模块
use eframe::{App, CreationContext};
use egui::{Ui, RichText, CollapsingResponse};
use crate::localization::{LocalizationManager, Language};

/// 左侧面板组件
pub struct LeftPanel {
    localization_manager: LocalizationManager,
    selected_database: Option<String>,
}

impl LeftPanel {
    /// 创建新的左侧面板实例
    pub fn new(localization_manager: LocalizationManager) -> Self {
        Self {
            localization_manager,
            selected_database: None,
        }
    }
    
    /// 渲染左侧面板
    pub fn render(&mut self, ui: &mut Ui) {
        ui.vertical(|ui| {
            // 左侧面板标题
            ui.label(RichText::new("左侧面板").strong().color(egui::Color32::WHITE).size(16.0));
            ui.separator();
            
            // 数据库列表示例
            ui.collapsing("数据库连接", |ui| {
                ui.label("连接1");
                ui.label("连接2");
                ui.label("连接3");
            });
        });
    }
}
