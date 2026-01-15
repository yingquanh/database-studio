// 数据库连接配置
use serde::{Deserialize, Serialize};
use crate::connection::connector::DatabaseType;

/// 数据库连接配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    /// 连接名称
    pub name: String,
    /// 数据库类型
    pub database_type: DatabaseType,
    /// 连接配置详情
    pub details: DatabaseConfigDetails,
    /// 是否保存密码
    pub save_password: bool,
}

/// 数据库连接配置详情
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DatabaseConfigDetails {
    /// MySQL连接配置
    MySQL(MySqlConfig),
    /// PostgreSQL连接配置
    PostgreSQL(PostgresConfig),
    /// SQLite连接配置
    SQLite(SqliteConfig),
    /// Redis连接配置
    Redis(RedisConfig),
}

/// MySQL连接配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MySqlConfig {
    /// 主机地址
    pub host: String,
    /// 端口
    pub port: u16,
    /// 用户名
    pub username: String,
    /// 密码
    pub password: Option<String>,
    /// 默认数据库
    pub database: Option<String>,
    /// 连接超时时间（秒）
    pub connect_timeout: u32,
    /// 是否使用SSL
    pub use_ssl: bool,
}

/// PostgreSQL连接配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostgresConfig {
    /// 主机地址
    pub host: String,
    /// 端口
    pub port: u16,
    /// 用户名
    pub username: String,
    /// 密码
    pub password: Option<String>,
    /// 默认数据库
    pub database: Option<String>,
    /// 连接超时时间（秒）
    pub connect_timeout: u32,
    /// 是否使用SSL
    pub use_ssl: bool,
}

/// SQLite连接配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SqliteConfig {
    /// 数据库文件路径
    pub file_path: String,
}

/// Redis连接配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisConfig {
    /// 主机地址
    pub host: String,
    /// 端口
    pub port: u16,
    /// 密码
    pub password: Option<String>,
    /// 数据库索引
    pub db_index: u32,
    /// 连接超时时间（秒）
    pub connect_timeout: u32,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            name: "新连接".to_string(),
            database_type: DatabaseType::MySQL,
            details: DatabaseConfigDetails::MySQL(MySqlConfig::default()),
            save_password: false,
        }
    }
}

impl Default for MySqlConfig {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 3306,
            username: "root".to_string(),
            password: None,
            database: None,
            connect_timeout: 10,
            use_ssl: false,
        }
    }
}

impl Default for PostgresConfig {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 5432,
            username: "postgres".to_string(),
            password: None,
            database: None,
            connect_timeout: 10,
            use_ssl: false,
        }
    }
}

impl Default for SqliteConfig {
    fn default() -> Self {
        Self {
            file_path: "".to_string(),
        }
    }
}

impl Default for RedisConfig {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 6379,
            password: None,
            db_index: 0,
            connect_timeout: 10,
        }
    }
}
