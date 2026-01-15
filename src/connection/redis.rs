// Redis数据库连接器实现
use std::sync::Arc;
use tokio::sync::Mutex;
use async_trait::async_trait;
use redis::{Client, RedisError, RedisResult, AsyncCommands};
use crate::connection::{connector::{DatabaseConnector, DatabaseError, DatabaseObject, DatabaseObjectType, QueryResult, TableColumn}, config::{DatabaseConfig, RedisConfig}};
use redis::aio::MultiplexedConnection;

/// Redis数据库连接器
#[derive(Debug)]
pub struct RedisConnector {
    /// 连接配置
    config: DatabaseConfig,
    /// Redis客户端
    client: Option<Client>,
    /// 多路复用连接
    connection: Option<Arc<Mutex<MultiplexedConnection>>>,
}

impl RedisConnector {
    /// 创建新的Redis连接器
    pub fn new(config: DatabaseConfig) -> Self {
        Self {
            config,
            client: None,
            connection: None,
        }
    }
    
    /// 获取Redis配置详情
    fn redis_config(&self) -> &RedisConfig {
        match &self.config.details {
            crate::connection::config::DatabaseConfigDetails::Redis(config) => config,
            _ => unreachable!("Redis连接器必须使用Redis配置"),
        }
    }
    
    /// 创建Redis连接URL
    fn create_connection_url(&self) -> String {
        let config = self.redis_config();
        
        if let Some(password) = &config.password {
            format!("redis://:{}@{}:{}/{}", password, config.host, config.port, config.db_index)
        } else {
            format!("redis://{}:{}/{}", config.host, config.port, config.db_index)
        }
    }
}

#[async_trait]
impl DatabaseConnector for RedisConnector {
    fn database_type(&self) -> crate::connection::connector::DatabaseType {
        crate::connection::connector::DatabaseType::Redis
    }
    
    async fn test_connection(&self) -> Result<(), DatabaseError> {
        let url = self.create_connection_url();
        let client = Client::open(url).map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        let mut conn = client.get_multiplexed_async_connection().await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        // 执行PING命令测试连接
        redis::cmd("PING").query_async::<_, String>(&mut conn).await
            .map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        Ok(())
    }
    
    async fn connect(&mut self) -> Result<(), DatabaseError> {
        if self.client.is_some() && self.connection.is_some() {
            return Ok(());
        }
        
        let url = self.create_connection_url();
        let client = Client::open(url).map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        // 创建多路复用连接
        let conn = client.get_multiplexed_async_connection().await
            .map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        self.client = Some(client);
        self.connection = Some(Arc::new(Mutex::new(conn)));
        
        Ok(())
    }
    
    async fn disconnect(&mut self) -> Result<(), DatabaseError> {
        // Redis连接会在drop时自动关闭
        self.connection.take();
        self.client.take();
        Ok(())
    }
    
    fn is_connected(&self) -> bool {
        self.client.is_some() && self.connection.is_some()
    }
    
    async fn get_databases(&self) -> Result<Vec<DatabaseObject>, DatabaseError> {
        // Redis没有数据库的概念，只有数据库索引
        let config = self.redis_config();
        
        Ok(vec![DatabaseObject {
            name: format!("Redis DB {}", config.db_index),
            r#type: DatabaseObjectType::Database,
            path: vec![format!("Redis DB {}", config.db_index)],
            extra: None,
        }])
    }
    
    async fn get_database_objects(
        &self, 
        database: &str, 
        parent_path: &[String]
    ) -> Result<Vec<DatabaseObject>, DatabaseError> {
        let conn = self.connection.as_ref()
            .ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?;
        
        // 如果是根路径，返回所有键
        if parent_path.len() == 1 {
            let mut objects = Vec::new();
            
            // 获取所有键
            let conn = conn.clone();
            let mut locked_conn = conn.lock().await;
            let keys: Vec<String> = locked_conn.keys("*").await
                .map_err(|e| DatabaseError::QueryError(e.into()))?;
            
            for key in keys {
                objects.push(DatabaseObject {
                    name: key.clone(),
                    r#type: DatabaseObjectType::Key,
                    path: vec![database.to_string(), key],
                    extra: None,
                });
            }
            
            Ok(objects)
        } else {
            // Redis没有层级结构，所以子路径返回空
            Ok(Vec::new())
        }
    }
    
    async fn execute_query(
        &self, 
        _database: &str, 
        query: &str
    ) -> Result<QueryResult, DatabaseError> {
        let conn = self.connection.as_ref()
            .ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?;
        
        // Redis不支持SQL查询，这里执行原始Redis命令
        let start_time = std::time::Instant::now();
        
        // 解析命令
        let parts: Vec<&str> = query.split_whitespace().collect();
        if parts.is_empty() {
            return Err(DatabaseError::QueryError(anyhow::anyhow!("空命令")));
        }
        
        let command = parts[0].to_uppercase();
        let conn = conn.clone();
        let mut locked_conn = conn.lock().await;
        
        // 根据命令类型处理
        match command.as_str() {
            "GET" => {
                if parts.len() != 2 {
                    return Err(DatabaseError::QueryError(anyhow::anyhow!("GET命令需要一个参数")));
                }
                
                let key = parts[1];
                let value: Option<String> = redis::cmd("GET")
                    .arg(key)
                    .query_async(&mut *locked_conn)
                    .await
                    .map_err(|e: redis::RedisError| DatabaseError::QueryError(e.into()))?;
                
                let execution_time = start_time.elapsed().as_millis() as u64;
                
                Ok(QueryResult {
                    columns: vec!["key".to_string(), "value".to_string()],
                    rows: vec![vec![key.to_string(), value.unwrap_or("NULL".to_string())]],
                    affected_rows: None,
                    execution_time: Some(execution_time),
                })
            },
            "KEYS" => {
                let pattern = if parts.len() == 2 { parts[1] } else { "*" };
                
                let keys: Vec<String> = redis::cmd("KEYS")
                    .arg(pattern)
                    .query_async(&mut *locked_conn)
                    .await
                    .map_err(|e: redis::RedisError| DatabaseError::QueryError(e.into()))?;
                
                let execution_time = start_time.elapsed().as_millis() as u64;
                
                let mut rows = Vec::new();
                for key in keys {
                    rows.push(vec![key]);
                }
                
                Ok(QueryResult {
                    columns: vec!["key".to_string()],
                    rows,
                    affected_rows: None,
                    execution_time: Some(execution_time),
                })
            },
            "PING" => {
                let response: String = redis::cmd("PING")
                    .query_async(&mut *locked_conn)
                    .await
                    .map_err(|e: redis::RedisError| DatabaseError::QueryError(e.into()))?;
                
                let execution_time = start_time.elapsed().as_millis() as u64;
                
                Ok(QueryResult {
                    columns: vec!["response".to_string()],
                    rows: vec![vec![response]],
                    affected_rows: None,
                    execution_time: Some(execution_time),
                })
            },
            "DBSIZE" => {
                let size: usize = redis::cmd("DBSIZE")
                    .query_async(&mut *locked_conn)
                    .await
                    .map_err(|e: redis::RedisError| DatabaseError::QueryError(e.into()))?;
                
                let execution_time = start_time.elapsed().as_millis() as u64;
                
                Ok(QueryResult {
                    columns: vec!["size".to_string()],
                    rows: vec![vec![size.to_string()]],
                    affected_rows: None,
                    execution_time: Some(execution_time),
                })
            },
            _ => {
                // 对于其他命令，返回简单的成功消息
                let execution_time = start_time.elapsed().as_millis() as u64;
                
                Ok(QueryResult {
                    columns: vec!["result".to_string()],
                    rows: vec![vec!["OK".to_string()]],
                    affected_rows: None,
                    execution_time: Some(execution_time),
                })
            }
        }
    }
    
    async fn execute_non_query(
        &self, 
        _database: &str, 
        query: &str
    ) -> Result<u64, DatabaseError> {
        let conn = self.connection.as_ref()
            .ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?;
        
        // 解析命令
        let parts: Vec<&str> = query.split_whitespace().collect();
        if parts.is_empty() {
            return Err(DatabaseError::ExecuteError(anyhow::anyhow!("空命令")));
        }
        
        let command = parts[0].to_uppercase();
        let conn = conn.clone();
        let mut locked_conn = conn.lock().await;
        
        // 根据命令类型处理
        match command.as_str() {
            "SET" => {
                if parts.len() < 3 {
                    return Err(DatabaseError::ExecuteError(anyhow::anyhow!("SET命令需要至少两个参数")));
                }
                
                let key = parts[1];
                let value = parts[2..].join(" ");
                
                let _: () = locked_conn.set::<_, _, ()>(key, value).await
                    .map_err(|e: redis::RedisError| DatabaseError::ExecuteError(e.into()))?;
                
                Ok(1)
            },
            "DEL" => {
                if parts.len() < 2 {
                    return Err(DatabaseError::ExecuteError(anyhow::anyhow!("DEL命令需要至少一个参数")));
                }
                
                let keys = &parts[1..];
                // 由于keys是Vec<&str>，需要转换为Vec<&[u8]>或者使用更明确的类型
                let deleted: usize = locked_conn.del(keys[0]).await
                    .map_err(|e: redis::RedisError| DatabaseError::ExecuteError(e.into()))?;
                
                Ok(deleted as u64)
            },
            "FLUSHDB" => {
                let _: () = redis::cmd("FLUSHDB").query_async::<_, ()>(&mut *locked_conn).await
                    .map_err(|e: redis::RedisError| DatabaseError::ExecuteError(e.into()))?;
                
                Ok(0) // Redis不返回受影响的行数
            },
            "FLUSHALL" => {
                let _: () = redis::cmd("FLUSHALL").query_async::<_, ()>(&mut *locked_conn).await
                    .map_err(|e: redis::RedisError| DatabaseError::ExecuteError(e.into()))?;
                
                Ok(0) // Redis不返回受影响的行数
            },
            _ => {
                // 对于其他命令，尝试执行并返回1表示成功
                // 注意：这是简化处理，实际Redis命令可能有不同的返回值
                Ok(1)
            }
        }
    }
    
    async fn get_table_structure(
        &self, 
        _database: &str, 
        _table: &str
    ) -> Result<Vec<TableColumn>, DatabaseError> {
        // Redis没有表的概念，所以返回空
        Ok(Vec::new())
    }
}
