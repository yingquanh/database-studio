// 主面板底部区域模块
use eframe::{App, CreationContext};
use egui::{Ui, RichText};
use crate::localization::{LocalizationManager, Language};

/// 主面板底部区域组件
pub struct MainBottom {
    localization_manager: LocalizationManager,
}

impl MainBottom {
    /// 创建新的主面板底部区域实例
    pub fn new(localization_manager: LocalizationManager) -> Self {
        Self {
            localization_manager,
        }
    }
    
    /// 渲染主面板底部区域
    pub fn render(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            // 主面板底部内容
            ui.label(RichText::new("主面板底部内容").color(egui::Color32::LIGHT_GRAY));
        });
    }
}
