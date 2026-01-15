/// 数据库连接器接口定义
use std::fmt::Debug;
use async_trait::async_trait;
use thiserror::Error;
use serde::{Serialize, Deserialize};
use serde_json;
use crate::connection::config::DatabaseConfig;
use crate::connection::mysql::MySqlConnector;
use crate::connection::postgres::PostgresConnector;
use crate::connection::sqlite::SqliteConnector;
use crate::connection::redis::RedisConnector;

/// 数据库类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DatabaseType {
    /// MySQL数据库
    MySQL,
    /// PostgreSQL数据库
    PostgreSQL,
    /// SQLite数据库
    SQLite,
    /// Redis数据库
    Redis,
}

impl DatabaseType {
    /// 获取数据库类型的显示名称
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::MySQL => "MySQL",
            Self::PostgreSQL => "PostgreSQL",
            Self::SQLite => "SQLite",
            Self::Redis => "Redis",
        }
    }
    
    /// 获取数据库类型的图标名称
    pub fn icon_name(&self) -> &'static str {
        match self {
            Self::MySQL => "mysql",
            Self::PostgreSQL => "postgres",
            Self::SQLite => "sqlite",
            Self::Redis => "redis",
        }
    }
}

/// 数据库连接错误
#[derive(Error, Debug)]
pub enum DatabaseError {
    /// 连接错误
    #[error("连接错误: {0}")]
    ConnectionError(anyhow::Error),
    /// 查询错误
    #[error("查询错误: {0}")]
    QueryError(anyhow::Error),
    /// 执行错误
    #[error("执行错误: {0}")]
    ExecuteError(anyhow::Error),
    /// 不支持的操作
    #[error("不支持的操作: {0}")]
    UnsupportedOperation(String),
}

impl From<anyhow::Error> for DatabaseError {
    fn from(error: anyhow::Error) -> Self {
        DatabaseError::ConnectionError(error)
    }
}

/// 数据库对象类型
#[derive(Debug, Clone)]
pub enum DatabaseObjectType {
    /// 数据库
    Database,
    /// 表
    Table,
    /// 视图
    View,
    /// 存储过程
    Procedure,
    /// 函数
    Function,
    /// 索引
    Index,
    /// 触发器
    Trigger,
    /// 集合（用于Redis）
    Collection,
    /// 键（用于Redis）
    Key,
}

/// 数据库对象
#[derive(Debug, Clone)]
pub struct DatabaseObject {
    /// 对象名称
    pub name: String,
    /// 对象类型
    pub r#type: DatabaseObjectType,
    /// 对象路径（用于层级结构）
    pub path: Vec<String>,
    /// 附加信息
    pub extra: Option<serde_json::Value>,
}

/// 查询结果
#[derive(Debug)]
pub struct QueryResult {
    /// 列名
    pub columns: Vec<String>,
    /// 行数据
    pub rows: Vec<Vec<String>>,
    /// 受影响的行数
    pub affected_rows: Option<u64>,
    /// 执行时间（毫秒）
    pub execution_time: Option<u64>,
}

/// 数据库连接器接口
#[async_trait]
pub trait DatabaseConnector: Debug + Send + Sync {
    /// 获取数据库类型
    fn database_type(&self) -> DatabaseType;
    
    /// 测试连接是否有效
    async fn test_connection(&self) -> Result<(), DatabaseError>;
    
    /// 连接到数据库
    async fn connect(&mut self) -> Result<(), DatabaseError>;
    
    /// 断开连接
    async fn disconnect(&mut self) -> Result<(), DatabaseError>;
    
    /// 检查连接状态
    fn is_connected(&self) -> bool;
    
    /// 获取数据库列表
    async fn get_databases(&self) -> Result<Vec<DatabaseObject>, DatabaseError>;
    
    /// 获取指定数据库中的对象列表
    async fn get_database_objects(
        &self, 
        database: &str,
        parent_path: &[String]
    ) -> Result<Vec<DatabaseObject>, DatabaseError>;
    
    /// 执行查询语句
    async fn execute_query(
        &self, 
        database: &str,
        query: &str
    ) -> Result<QueryResult, DatabaseError>;
    
    /// 执行非查询语句
    async fn execute_non_query(
        &self, 
        database: &str,
        query: &str
    ) -> Result<u64, DatabaseError>;
    
    /// 获取表结构信息
    async fn get_table_structure(
        &self, 
        database: &str,
        table: &str
    ) -> Result<Vec<TableColumn>, DatabaseError>;
}

/// 表列信息
#[derive(Debug, Clone)]
pub struct TableColumn {
    /// 列名
    pub name: String,
    /// 数据类型
    pub data_type: String,
    /// 是否为主键
    pub is_primary_key: bool,
    /// 是否允许为空
    pub is_nullable: bool,
    /// 默认值
    pub default_value: Option<String>,
    /// 描述信息
    pub description: Option<String>,
}

/// 数据库连接类型，包装了数据库连接器和连接状态
pub struct DatabaseConnection {
    /// 连接名称
    pub name: String,
    /// 连接器实例
    pub connector: Box<dyn DatabaseConnector>,
    /// 连接配置
    pub config: DatabaseConfig,
    /// 连接状态
    pub is_connected: bool,
}

impl DatabaseConnection {
    /// 创建新的数据库连接
    pub fn new(name: String, config: DatabaseConfig) -> Result<Self, DatabaseError> {
        let connector = create_connector(config.clone())?;
        
        Ok(Self {
            name,
            connector,
            config,
            is_connected: false,
        })
    }
    
    /// 测试连接
    pub async fn test(&self) -> Result<(), DatabaseError> {
        self.connector.test_connection().await
    }
    
    /// 建立连接
    pub async fn connect(&mut self) -> Result<(), DatabaseError> {
        self.connector.connect().await?;
        self.is_connected = true;
        Ok(())
    }
    
    /// 断开连接
    pub async fn disconnect(&mut self) -> Result<(), DatabaseError> {
        self.connector.disconnect().await?;
        self.is_connected = false;
        Ok(())
    }
}

/// 创建数据库连接器工厂函数
pub fn create_connector(
    config: DatabaseConfig
) -> Result<Box<dyn DatabaseConnector>, DatabaseError> {
    match config.database_type {
        DatabaseType::MySQL => Ok(Box::new(MySqlConnector::new(config))),
        DatabaseType::PostgreSQL => Ok(Box::new(PostgresConnector::new(config))),
        DatabaseType::SQLite => Ok(Box::new(SqliteConnector::new(config))),
        DatabaseType::Redis => Ok(Box::new(RedisConnector::new(config))),
    }
}
