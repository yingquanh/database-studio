// SQLite数据库连接器实现
use std::sync::{Arc, Mutex};
use async_trait::async_trait;
use rusqlite::{Connection};
use crate::connection::{connector::{DatabaseConnector, DatabaseError, DatabaseObject, DatabaseObjectType, QueryResult, TableColumn}, config::{DatabaseConfig, SqliteConfig}};

/// SQLite数据库连接器
#[derive(Debug)]
pub struct SqliteConnector {
    /// 连接配置
    config: DatabaseConfig,
    /// 数据库连接（使用Mutex保证线程安全）
    connection: Option<Arc<Mutex<Connection>>>,
}

impl SqliteConnector {
    /// 创建新的SQLite连接器
    pub fn new(config: DatabaseConfig) -> Self {
        Self {
            config,
            connection: None,
        }
    }
    
    /// 获取SQLite配置详情
    fn sqlite_config(&self) -> &SqliteConfig {
        match &self.config.details {
            crate::connection::config::DatabaseConfigDetails::SQLite(config) => config,
            _ => unreachable!("SQLite连接器必须使用SQLite配置"),
        }
    }
}

#[async_trait]
impl DatabaseConnector for SqliteConnector {
    fn database_type(&self) -> crate::connection::connector::DatabaseType {
        crate::connection::connector::DatabaseType::SQLite
    }
    
    async fn test_connection(&self) -> Result<(), DatabaseError> {
        let config = self.sqlite_config();
        
        // 对于SQLite，测试连接就是尝试打开数据库文件
        let conn = Connection::open(&config.file_path)
            .map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        // 执行简单查询测试
        conn.execute("SELECT 1", [])
            .map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        Ok(())
    }
    
    async fn connect(&mut self) -> Result<(), DatabaseError> {
        if self.connection.is_some() {
            return Ok(());
        }
        
        let config = self.sqlite_config();
        
        // 打开数据库连接
        let conn = Connection::open(&config.file_path)
            .map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        self.connection = Some(Arc::new(Mutex::new(conn)));
        Ok(())
    }
    
    async fn disconnect(&mut self) -> Result<(), DatabaseError> {
        // SQLite连接会在drop时自动关闭
        self.connection.take();
        Ok(())
    }
    
    fn is_connected(&self) -> bool {
        self.connection.is_some()
    }
    
    async fn get_databases(&self) -> Result<Vec<DatabaseObject>, DatabaseError> {
        // SQLite是文件数据库，只有一个数据库
        let config = self.sqlite_config();
        let file_name = std::path::Path::new(&config.file_path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("SQLite");
        
        Ok(vec![DatabaseObject {
            name: file_name.to_string(),
            r#type: DatabaseObjectType::Database,
            path: vec![file_name.to_string()],
            extra: None,
        }])
    }
    
    async fn get_database_objects(
        &self, 
        _database: &str, 
        parent_path: &[String]
    ) -> Result<Vec<DatabaseObject>, DatabaseError> {
        let conn = self.connection.as_ref()
            .ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?;
        
        // 如果是根路径，返回表
        if parent_path.len() == 1 {
            let mut objects = Vec::new();
            
            // 获取表
            let locked_conn = conn.lock().unwrap();
            let mut stmt = locked_conn
                .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'")
                .map_err(|e| DatabaseError::QueryError(e.into()))?;
            
            let table_iter = stmt.query_map([], |row| {
                let name: String = row.get(0)?;
                Ok(name)
            })
            .map_err(|e| DatabaseError::QueryError(e.into()))?;
            
            for table_name in table_iter {
                let table_name = table_name.map_err(|e| DatabaseError::QueryError(e.into()))?;
                objects.push(DatabaseObject {
                    name: table_name.clone(),
                    r#type: DatabaseObjectType::Table,
                    path: vec![parent_path[0].clone(), table_name],
                    extra: None,
                });
            }
            
            Ok(objects)
        } else {
            // 如果有子路径，返回表的列信息（这里简化处理，实际可以返回更多对象类型）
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
        
        // 执行查询
        let start_time = std::time::Instant::now();
        
        let locked_conn = conn.lock().unwrap();
        let mut stmt = locked_conn
            .prepare(query)
            .map_err(|e| DatabaseError::QueryError(e.into()))?;
        
        let columns = stmt.column_count();
        let column_names: Vec<String> = (0..columns)
            .map(|i| stmt.column_name(i).unwrap_or("").to_string())
            .collect();
        
        let rows = stmt.query_map([], |row| {
            let mut row_data = Vec::new();
            for i in 0..columns {
                let value: rusqlite::types::Value = row.get(i)?;
                row_data.push(Self::value_to_string(&value));
            }
            Ok(row_data)
        })
        .map_err(|e| DatabaseError::QueryError(e.into()))?;
        
        let mut data_rows = Vec::new();
        for row in rows {
            let row = row.map_err(|e| DatabaseError::QueryError(e.into()))?;
            data_rows.push(row);
        }
        
        let execution_time = start_time.elapsed().as_millis() as u64;
        
        Ok(QueryResult {
            columns: column_names,
            rows: data_rows,
            affected_rows: None,
            execution_time: Some(execution_time),
        })
    }
    
    async fn execute_non_query(
        &self, 
        database: &str, 
        query: &str
    ) -> Result<u64, DatabaseError> {
        let conn = self.connection.as_ref()
            .ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?;
        
        // 执行非查询语句
        conn.lock().unwrap()
            .execute_batch(query)
            .map_err(|e| DatabaseError::ExecuteError(e.into()))?;
        
        // SQLite的execute_batch方法不返回受影响的行数，所以返回0
        Ok(0)
    }
    
    async fn get_table_structure(
        &self, 
        _database: &str, 
        table: &str
    ) -> Result<Vec<TableColumn>, DatabaseError> {
        let conn = self.connection.as_ref()
            .ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?;
        
        // 查询表结构
        let sql = format!("PRAGMA table_info({})", table);
        let conn_lock = conn.lock().unwrap();
        let mut stmt = conn_lock
            .prepare(sql.as_str())
            .map_err(|e| DatabaseError::QueryError(e.into()))?;
        
        let column_iter = stmt.query_map([], |row| {
            let _cid: i32 = row.get(0)?;
            let name: String = row.get(1)?;
            let data_type: String = row.get(2)?;
            let not_null: i32 = row.get(3)?;
            let default_value: Option<String> = row.get(4)?;
            let pk: i32 = row.get(5)?;
            
            Ok(TableColumn {
                name,
                data_type,
                is_primary_key: pk == 1,
                is_nullable: not_null == 0,
                default_value,
                description: None,
            })
        })
        .map_err(|e| DatabaseError::QueryError(e.into()))?;
        
        let mut columns = Vec::new();
        for column in column_iter {
            let column = column.map_err(|e| DatabaseError::QueryError(e.into()))?;
            columns.push(column);
        }
        
        Ok(columns)
    }
}

impl SqliteConnector {
    /// 将SQLite值转换为字符串
    fn value_to_string(value: &rusqlite::types::Value) -> String {
        match value {
            rusqlite::types::Value::Null => "NULL".to_string(),
            rusqlite::types::Value::Integer(i) => i.to_string(),
            rusqlite::types::Value::Real(f) => f.to_string(),
            rusqlite::types::Value::Text(s) => s.to_string(),
            rusqlite::types::Value::Blob(b) => format!("<BLOB {} bytes>", b.len()),
        }
    }
}
