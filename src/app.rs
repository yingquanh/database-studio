// 应用程序核心模块
use eframe::{App, CreationContext};
use egui::{Ui, SidePanel, TopBottomPanel, CentralPanel, ScrollArea, RichText};
use crate::localization::{LocalizationManager, Language};

// 导入UI模块
use crate::ui::{title_bar, connection_tree, main_panel, table_data, table_statistics, property_panel};

/// 数据库应用程序结构体
pub struct DatabaseApp {
    /// 本地化管理器
    localization_manager: LocalizationManager,
    /// 当前选中的数据库
    selected_database: Option<String>,
    
    /// UI组件
    title_bar: title_bar::TitleBar,
    connection_tree: connection_tree::ConnectionTree,
    main_panel: main_panel::MainPanel,
    table_data: table_data::TableData,
    table_statistics: table_statistics::TableStatistics,
    property_panel: property_panel::PropertyPanel,
}

impl DatabaseApp {
    /// 创建新的数据库应用程序实例
    pub fn new(cc: &CreationContext) -> Self {
        // 显式设置为浅色主题
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        
        let localization_manager = LocalizationManager::new();
        
        Self {
            localization_manager: localization_manager.clone(),
            selected_database: None,
            
            // 初始化UI组件
            title_bar: title_bar::TitleBar::new(localization_manager.clone()),
            connection_tree: connection_tree::ConnectionTree::new(localization_manager.clone()),
            main_panel: main_panel::MainPanel::new(localization_manager.clone()),
            table_data: table_data::TableData::new(localization_manager.clone()),
            table_statistics: table_statistics::TableStatistics::new(localization_manager.clone()),
            property_panel: property_panel::PropertyPanel::new(localization_manager.clone()),
        }
    }
}

/// 实现eframe::App trait来渲染界面
impl App for DatabaseApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 确保每次更新都使用浅色主题
        ctx.set_visuals(egui::Visuals::light());
        // 1. 标题栏 - 自定义标题栏和菜单栏
        TopBottomPanel::top("title_bar")
            .frame(egui::Frame::none()
                .fill(egui::Color32::from_rgb(240, 240, 240))
                .stroke(egui::Stroke::new(0.0, egui::Color32::TRANSPARENT))
            )
            .show(ctx, |ui| {
                // 设置整个顶部面板的背景色为浅色
                ui.style_mut().visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(240, 240, 240);
                ui.style_mut().visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(240, 240, 240);
                ui.style_mut().visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(245, 245, 245);
                ui.style_mut().visuals.widgets.active.bg_fill = egui::Color32::from_rgb(235, 235, 235);
                
                self.title_bar.render(ui);
            });
        
        // 2. 连接树 - 主要包含创建成功的数据库列表，采用树形结构显示内容
        SidePanel::left("connection_tree")
            .default_width(200.0)
            .show(ctx, |ui| {
                self.connection_tree.render(ui);
            });
        
        // 3. 属性面板 - 主要展示数据库、数据表等属性信息
        SidePanel::right("property_panel")
            .default_width(200.0)
            .show(ctx, |ui| {
                self.property_panel.render(ui);
            });
        
        // 4. 主面板 - 主要包含主面板内容区域
        CentralPanel::default().show(ctx, |ui| {
            ui.vertical(|ui| {
                // 主面板标题
                self.main_panel.render(ui);
                
                ui.separator();
                
                // 主面板内容区域 - 表数据展示
                self.table_data.render(ui);
            });
        });
        
        // 5. 表格统计 - 主要展示数据库、数据表等统计信息
        TopBottomPanel::bottom("table_statistics")
            .default_height(30.0)
            .show(ctx, |ui| { 
                self.table_statistics.render(ui);
            });
    }
}
