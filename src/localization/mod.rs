// 本地化模块
use std::borrow::Cow;
use std::collections::HashMap;
// 系统语言检测 - 暂时使用环境变量或默认值


/// 支持的语言枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Chinese,
    English,
}

impl Language {
    /// 获取语言的代码
    pub fn code(&self) -> &'static str {
        match self {
            Self::Chinese => "zh",
            Self::English => "en",
        }
    }
    
    /// 获取语言的显示名称
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Chinese => "中文",
            Self::English => "English",
        }
    }
}

/// 本地化管理器
#[derive(Clone)]
pub struct LocalizationManager {
    /// 当前语言
    current_language: Language,
    /// 翻译资源
    translations: HashMap<Language, HashMap<String, String>>,
}

impl LocalizationManager {
    /// 检测系统语言
    fn detect_system_language() -> Language {
        // 尝试从环境变量获取语言设置
        if let Some(lang) = std::env::var_os("LANG") {
            if let Ok(lang_str) = lang.into_string() {
                // 处理如 "zh_CN.UTF-8" 或 "en_US.UTF-8" 这样的语言标签
                let lang_code = lang_str.split('.').next().unwrap_or(&lang_str);
                
                // 检测是否为中文
                if lang_code.starts_with("zh") {
                    return Language::Chinese;
                }
            }
        }
        // 如果环境变量不可用或不是中文，默认返回英文
        Language::English
    }
    
    /// 创建新的本地化管理器
    pub fn new() -> Self {
        // 初始化翻译资源
        let mut translations = HashMap::new();
        
        // 英文翻译
        let mut en_translations = HashMap::new();
        en_translations.insert("app-title".to_string(), "Database Management Tool".to_string());
        en_translations.insert("connections".to_string(), "Connections".to_string());
        en_translations.insert("my-connections".to_string(), "My Connections".to_string());
        en_translations.insert("new-connection".to_string(), "New Connection".to_string());
        en_translations.insert("refresh".to_string(), "Refresh".to_string());
        en_translations.insert("delete".to_string(), "Delete".to_string());
        en_translations.insert("properties".to_string(), "Properties".to_string());
        en_translations.insert("new-query".to_string(), "New Query".to_string());
        en_translations.insert("new-table".to_string(), "New Table".to_string());
        en_translations.insert("new-view".to_string(), "New View".to_string());
        en_translations.insert("import".to_string(), "Import".to_string());
        en_translations.insert("export".to_string(), "Export".to_string());
        en_translations.insert("search".to_string(), "Search".to_string());
        en_translations.insert("connection".to_string(), "Connection".to_string());
        en_translations.insert("function".to_string(), "Function".to_string());
        en_translations.insert("user".to_string(), "User".to_string());
        en_translations.insert("other".to_string(), "Other".to_string());
        en_translations.insert("sql-server-backup".to_string(), "SQL Server Backup".to_string());
        en_translations.insert("query".to_string(), "Query".to_string());
        en_translations.insert("auto-run".to_string(), "Auto Run".to_string());
        en_translations.insert("model".to_string(), "Model".to_string());
        en_translations.insert("bi".to_string(), "BI".to_string());
        en_translations.insert("name".to_string(), "Name".to_string());
        en_translations.insert("rows".to_string(), "Rows".to_string());
        en_translations.insert("modified-date".to_string(), "Modified Date".to_string());
        en_translations.insert("comment".to_string(), "Comment".to_string());
        en_translations.insert("properties-panel".to_string(), "Properties".to_string());
        en_translations.insert("basic-info".to_string(), "Basic Info".to_string());
        en_translations.insert("share".to_string(), "Share".to_string());
        en_translations.insert("path".to_string(), "Path".to_string());
        en_translations.insert("statistics".to_string(), "Statistics".to_string());
        en_translations.insert("oid".to_string(), "OID".to_string());
        en_translations.insert("row-count".to_string(), "Row Count".to_string());
        en_translations.insert("create-date".to_string(), "Create Date".to_string());
        en_translations.insert("database-browser".to_string(), "Database Browser".to_string());
        en_translations.insert("query-editor".to_string(), "Query Editor".to_string());
        en_translations.insert("query-hint".to_string(), "Enter your SQL query here...".to_string());
        en_translations.insert("search-hint".to_string(), "Tables, Views, Functions...".to_string());
        en_translations.insert("tables".to_string(), "Tables".to_string());
        en_translations.insert("views".to_string(), "Views".to_string());
        en_translations.insert("functions".to_string(), "Functions".to_string());
        en_translations.insert("stored-procedures".to_string(), "Stored Procedures".to_string());
        en_translations.insert("queries".to_string(), "Queries".to_string());
        en_translations.insert("create-new".to_string(), "New".to_string());
        en_translations.insert("edit".to_string(), "Edit".to_string());
        en_translations.insert("view".to_string(), "View".to_string());
        en_translations.insert("copy".to_string(), "Copy".to_string());
        en_translations.insert("design-table".to_string(), "Design Table".to_string());
        en_translations.insert("table-search".to_string(), "Table...".to_string());
        en_translations.insert("click-to-sort".to_string(), "Click to sort".to_string());
        en_translations.insert("untitled-query".to_string(), "Untitled - Query".to_string());
        en_translations.insert("total-tables".to_string(), "Total Tables".to_string());
        translations.insert(Language::English, en_translations);
        
        // 中文翻译
        let mut zh_translations = HashMap::new();
        zh_translations.insert("app-title".to_string(), "数据库管理工具".to_string());
        zh_translations.insert("connections".to_string(), "连接".to_string());
        zh_translations.insert("my-connections".to_string(), "我的连接".to_string());
        zh_translations.insert("new-connection".to_string(), "新建连接".to_string());
        zh_translations.insert("refresh".to_string(), "刷新".to_string());
        zh_translations.insert("delete".to_string(), "删除".to_string());
        zh_translations.insert("properties".to_string(), "属性".to_string());
        zh_translations.insert("new-query".to_string(), "新建查询".to_string());
        zh_translations.insert("new-table".to_string(), "新建表".to_string());
        zh_translations.insert("new-view".to_string(), "新建视图".to_string());
        zh_translations.insert("import".to_string(), "导入".to_string());
        zh_translations.insert("export".to_string(), "导出".to_string());
        zh_translations.insert("search".to_string(), "搜索".to_string());
        zh_translations.insert("connection".to_string(), "连接".to_string());
        zh_translations.insert("function".to_string(), "函数".to_string());
        zh_translations.insert("user".to_string(), "用户".to_string());
        zh_translations.insert("other".to_string(), "其他".to_string());
        zh_translations.insert("sql-server-backup".to_string(), "SQL Server备份".to_string());
        zh_translations.insert("query".to_string(), "查询".to_string());
        zh_translations.insert("auto-run".to_string(), "自动运行".to_string());
        zh_translations.insert("model".to_string(), "模型".to_string());
        zh_translations.insert("bi".to_string(), "BI".to_string());
        zh_translations.insert("name".to_string(), "名称".to_string());
        zh_translations.insert("rows".to_string(), "行".to_string());
        zh_translations.insert("modified-date".to_string(), "修改日期".to_string());
        zh_translations.insert("comment".to_string(), "注释".to_string());
        zh_translations.insert("properties-panel".to_string(), "属性".to_string());
        zh_translations.insert("basic-info".to_string(), "基本信息".to_string());
        zh_translations.insert("share".to_string(), "共享".to_string());
        zh_translations.insert("path".to_string(), "路径".to_string());
        zh_translations.insert("statistics".to_string(), "统计信息".to_string());
        zh_translations.insert("oid".to_string(), "OID".to_string());
        zh_translations.insert("row-count".to_string(), "行数".to_string());
        zh_translations.insert("create-date".to_string(), "创建日期".to_string());
        zh_translations.insert("database-browser".to_string(), "数据库浏览器".to_string());
        zh_translations.insert("query-editor".to_string(), "查询编辑器".to_string());
        zh_translations.insert("query-hint".to_string(), "在此输入您的SQL查询...".to_string());
        zh_translations.insert("search-hint".to_string(), "表、视图、函数...".to_string());
        zh_translations.insert("tables".to_string(), "表".to_string());
        zh_translations.insert("views".to_string(), "视图".to_string());
        zh_translations.insert("functions".to_string(), "函数".to_string());
        zh_translations.insert("stored-procedures".to_string(), "存储过程".to_string());
        zh_translations.insert("queries".to_string(), "查询".to_string());
        zh_translations.insert("create-new".to_string(), "新建".to_string());
        zh_translations.insert("edit".to_string(), "编辑".to_string());
        zh_translations.insert("view".to_string(), "查看".to_string());
        zh_translations.insert("copy".to_string(), "复制".to_string());
        zh_translations.insert("design-table".to_string(), "设计表".to_string());
        zh_translations.insert("table-search".to_string(), "表...".to_string());
        zh_translations.insert("click-to-sort".to_string(), "点击排序".to_string());
        zh_translations.insert("untitled-query".to_string(), "无标题 - 查询".to_string());
        zh_translations.insert("total-tables".to_string(), "表总数".to_string());
        translations.insert(Language::Chinese, zh_translations);
        
        Self {
            current_language: Self::detect_system_language(), // 默认使用系统语言
            translations,
        }
    }
    
    /// 设置当前语言
    pub fn set_language(&mut self, language: Language) {
        self.current_language = language;
    }
    
    /// 获取当前语言
    pub fn current_language(&self) -> Language {
        self.current_language
    }
    
    /// 翻译文本
    pub fn translate(&self, key: &str) -> Cow<'static, str> {
        if let Some(lang_translations) = self.translations.get(&self.current_language) {
            if let Some(trans) = lang_translations.get(key) {
                return Cow::Owned(trans.clone());
            }
        }
        // 如果未找到翻译，返回键的副本作为Owned
        Cow::Owned(key.to_string())
    }
    
    /// 翻译带参数的文本
    pub fn translate_with_args<'a>(&self, key: &str, args: &[(&str, &'a str)]) -> Cow<'static, str> {
        let mut trans = self.translate(key).to_string();
        
        for (arg_key, arg_value) in args {
            let placeholder = format!("{{{}}}", arg_key);
            trans = trans.replace(&placeholder, arg_value);
        }
        
        Cow::Owned(trans)
    }
}

// 全局本地化管理器实例
lazy_static::lazy_static! {
    pub static ref LOCALIZATION: LocalizationManager = LocalizationManager::new();
    pub static ref LOCALIZATION_MANAGER: &'static LocalizationManager = &LOCALIZATION;
}

/// 翻译宏
#[macro_export]
macro_rules! t {
    ($key:expr) => { $crate::localization::LOCALIZATION.translate($key) };
    ($key:expr, $($args:expr),*) => { $crate::localization::LOCALIZATION.translate_with_args($key, &[$($args),*]) };
}
