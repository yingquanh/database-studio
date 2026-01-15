// MySQL数据库连接器实现
use async_trait::async_trait;
use mysql_async::{Opts, Pool, Value};
use mysql_async::prelude::Queryable;
use crate::connection::{connector::{DatabaseConnector, DatabaseError, DatabaseObject, DatabaseObjectType, QueryResult, TableColumn}, config::{DatabaseConfig, MySqlConfig}};

/// MySQL数据库连接器
#[derive(Debug)]
pub struct MySqlConnector {
    /// 连接配置
    config: DatabaseConfig,
    /// 连接池
    pool: Option<Pool>,
}

impl MySqlConnector {
    /// 创建新的MySQL连接器
    pub fn new(config: DatabaseConfig) -> Self {
        Self {
            config,
            pool: None,
        }
    }
    
    /// 获取MySQL配置详情
    fn mysql_config(&self) -> &MySqlConfig {
        match &self.config.details {
            crate::connection::config::DatabaseConfigDetails::MySQL(config) => config,
            _ => unreachable!("MySQL连接器必须使用MySQL配置"),
        }
    }
    
    /// 创建连接选项
    fn create_opts(&self) -> Opts {
        let config = self.mysql_config();
        
        // 使用连接字符串创建Opts
        let ssl_param = if config.use_ssl { "?ssl_mode=require" } else { "" };
        let dsn = format!("mysql://{}:{}@{}:{}/{}{}", 
            config.username, 
            config.password.as_deref().unwrap_or(""), 
            config.host, 
            config.port, 
            config.database.as_deref().unwrap_or(""),
            ssl_param
        );
        
        Opts::from_url(&dsn).unwrap()
    }
}

#[async_trait]
impl DatabaseConnector for MySqlConnector {
    fn database_type(&self) -> crate::connection::connector::DatabaseType {
        crate::connection::connector::DatabaseType::MySQL
    }
    
    async fn test_connection(&self) -> Result<(), DatabaseError> {
        let opts = self.create_opts();
        let pool = Pool::new(opts);
        let mut conn = pool.get_conn().await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        conn.ping().await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        Ok(())
    }
    
    async fn connect(&mut self) -> Result<(), DatabaseError> {
        if self.pool.is_some() {
            return Ok(());
        }
        
        let opts = self.create_opts();
        let pool = Pool::new(opts);
        let mut conn = pool.get_conn().await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        conn.ping().await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        self.pool = Some(pool);
        Ok(())
    }
    
    async fn disconnect(&mut self) -> Result<(), DatabaseError> {
        self.pool.take();
        Ok(())
    }
    
    fn is_connected(&self) -> bool {
        self.pool.is_some()
    }
    
    async fn get_databases(&self) -> Result<Vec<DatabaseObject>, DatabaseError> {
        let mut conn = self.pool.as_ref().ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?
            .get_conn().await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        let query = "SHOW DATABASES";
        let rows: Vec<mysql_async::Row> = conn.query(query).await.map_err(|e| DatabaseError::QueryError(e.into()))?;
        
        let mut databases = Vec::new();
        for row in rows {
            if let Some(db_name) = row.get::<String, _>(0) {
                databases.push(DatabaseObject {
                    name: db_name.clone(),
                    r#type: DatabaseObjectType::Database,
                    path: vec![db_name.to_string()],
                    extra: None,
                });
            }
        }
        
        Ok(databases)
    }
    
    async fn get_database_objects(
        &self, 
        database: &str, 
        parent_path: &[String]
    ) -> Result<Vec<DatabaseObject>, DatabaseError> {
        let mut conn = self.pool.as_ref().ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?
            .get_conn().await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        // 切换到指定数据库
        conn.query_drop(format!("USE {}", database)).await.map_err(|e| DatabaseError::ExecuteError(e.into()))?;
        
        // 如果是根路径，返回表和视图
        if parent_path.len() == 1 {
            let mut objects = Vec::new();
            
            // 获取表
            let tables_query = "SHOW TABLES";
            let table_rows: Vec<mysql_async::Row> = conn.query(tables_query).await.map_err(|e| DatabaseError::QueryError(e.into()))?;
            
            for row in table_rows {
                if let Some(table_name) = row.get::<String, _>(0) {
                    objects.push(DatabaseObject {
                        name: table_name.clone(),
                        r#type: DatabaseObjectType::Table,
                        path: vec![database.to_string(), table_name],
                        extra: None,
                    });
                }
            }
            
            // 获取视图
            let views_query = "SHOW FULL TABLES WHERE TABLE_TYPE = 'VIEW'";
            let view_rows: Vec<mysql_async::Row> = conn.query(views_query).await.map_err(|e| DatabaseError::QueryError(e.into()))?;
            
            for row in view_rows {
                if let Some(view_name) = row.get::<String, _>(0) {
                    objects.push(DatabaseObject {
                        name: view_name.to_string(),
                        r#type: DatabaseObjectType::View,
                        path: vec![database.to_string(), view_name.to_string()],
                        extra: None,
                    });
                }
            }
            
            Ok(objects)
        } else {
            // 如果有子路径，返回表的列信息（这里简化处理，实际可以返回更多对象类型）
            Ok(Vec::new())
        }
    }
    
    async fn execute_query(
        &self, 
        database: &str, 
        query: &str
    ) -> Result<QueryResult, DatabaseError> {
        let mut conn = self.pool.as_ref().ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?
            .get_conn().await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        // 切换到指定数据库
        conn.query_drop(format!("USE {}", database)).await.map_err(|e| DatabaseError::ExecuteError(e.into()))?;
        
        // 执行查询
        let start_time = std::time::Instant::now();
        let result: Vec<mysql_async::Row> = conn.query(query).await.map_err(|e| DatabaseError::QueryError(e.into()))?;
        let execution_time = start_time.elapsed().as_millis() as u64;
        
        // 处理结果
        let mut columns = Vec::new();
        let mut rows = Vec::new();
        
        if let Some(first_row) = result.first() {
            // 获取列名
            columns = first_row.columns_ref().iter()
                .map(|col| col.name_str().to_string())
                .collect();
            
            // 转换行数据
            for row in result {
                let mut row_data = Vec::new();
                for (i, _) in columns.iter().enumerate() {
                    // 获取Value类型
                    let value: Option<Value> = row.get(i);
                    row_data.push(self.value_to_string(value.as_ref().unwrap_or(&Value::NULL)));
                }
                rows.push(row_data);
            }
        }
        
        Ok(QueryResult {
            columns,
            rows,
            affected_rows: None,
            execution_time: Some(execution_time),
        })
    }
    
    async fn execute_non_query(
        &self, 
        database: &str, 
        query: &str
    ) -> Result<u64, DatabaseError> {
        let mut conn = self.pool.as_ref().ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?
            .get_conn().await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        // 切换到指定数据库
        conn.query_drop(format!("USE {}", database)).await.map_err(|e| DatabaseError::ExecuteError(e.into()))?;
        
        // 执行非查询语句
        // 执行非查询语句，不需要获取结果集
        conn.exec_drop(query, ()).await.map_err(|e| DatabaseError::ExecuteError(e.into()))?;
        
        // 由于exec_drop不返回受影响行数，这里返回0作为占位符
        // 实际应用中可能需要使用其他方式获取受影响行数
        Ok(0)
    }
    
    async fn get_table_structure(
        &self, 
        database: &str, 
        table: &str
    ) -> Result<Vec<TableColumn>, DatabaseError> {
        let mut conn = self.pool.as_ref().ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?
            .get_conn().await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        // 切换到指定数据库
        conn.query_drop(format!("USE {}", database)).await.map_err(|e| DatabaseError::ExecuteError(e.into()))?;
        
        // 查询表结构
        let query = format!("DESCRIBE {}", table);
        let rows: Vec<mysql_async::Row> = conn.query(query).await.map_err(|e| DatabaseError::QueryError(e.into()))?;
        
        let mut columns = Vec::new();
        for row in rows {
            let name: String = row.get(0).unwrap_or("".to_string());
            let data_type: String = row.get(1).unwrap_or("".to_string());
            let is_nullable: bool = row.get(2).unwrap_or("YES".to_string()) == "YES";
            let key: String = row.get(3).unwrap_or("".to_string());
            let default_value: Option<String> = row.get(4);
            
            columns.push(TableColumn {
                name,
                data_type,
                is_primary_key: key == "PRI",
                is_nullable,
                default_value,
                description: None,
            });
        }
        
        Ok(columns)
    }
}

impl MySqlConnector {
    /// 将MySQL值转换为字符串
    fn value_to_string(&self, value: &Value) -> String {
        match value {
            Value::NULL => "NULL".to_string(),
            Value::Bytes(b) => {
                // 使用更严格的UTF-8处理方式，确保数据完整性
                String::from_utf8(b.to_vec())
                    .unwrap_or_else(|_| format!("<BLOB {} bytes>", b.len()))
            },
            Value::Int(i) => {
                // 处理布尔值（0 = false, 1 = true）
                if *i == 0 || *i == 1 {
                    (*i == 1).to_string()
                } else {
                    i.to_string()
                }
            },
            Value::UInt(u) => u.to_string(),
            Value::Float(f) => f.to_string(),
            Value::Double(d) => d.to_string(),
            Value::Date(year, month, day, hour, minute, second, microsecond) => {
                format!("{}-{:02}-{:02} {:02}:{:02}:{:02}.{:06}", 
                        year, month, day, hour, minute, second, microsecond)
            },
            Value::Time(negative, days, hours, minutes, seconds, microseconds) => {
                let sign = if *negative { "-" } else { "" };
                format!("{}{} days {:02}:{:02}:{:02}.{:06}", 
                        sign, days, hours, minutes, seconds, microseconds)
            },
        }
    }
}
