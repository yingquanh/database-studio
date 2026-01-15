// PostgreSQL数据库连接器实现
use async_trait::async_trait;
use tokio_postgres::{NoTls, Client, Config};
use crate::connection::{connector::{DatabaseConnector, DatabaseError, DatabaseObject, DatabaseObjectType, QueryResult, TableColumn}, config::{DatabaseConfig, PostgresConfig}};

/// PostgreSQL数据库连接器
#[derive(Debug)]
pub struct PostgresConnector {
    /// 连接配置
    config: DatabaseConfig,
    /// 客户端连接
    client: Option<Client>,
}

impl PostgresConnector {
    /// 创建新的PostgreSQL连接器
    pub fn new(config: DatabaseConfig) -> Self {
        Self {
            config,
            client: None,
        }
    }
    
    /// 获取PostgreSQL配置详情
    fn postgres_config(&self) -> &PostgresConfig {
        match &self.config.details {
            crate::connection::config::DatabaseConfigDetails::PostgreSQL(config) => config,
            _ => unreachable!("PostgreSQL连接器必须使用PostgreSQL配置"),
        }
    }
    
    /// 创建连接配置
    fn create_config(&self) -> Config {
        let config = self.postgres_config();
        
        let mut builder = Config::new();
        builder.host(&config.host);
        builder.port(config.port);
        builder.user(&config.username);
        builder.connect_timeout(std::time::Duration::from_secs(config.connect_timeout as u64));
        
        if let Some(password) = &config.password {
            builder.password(password);
        }
        
        if let Some(database) = &config.database {
            builder.dbname(database);
        }
        
        builder
    }
}

#[async_trait]
impl DatabaseConnector for PostgresConnector {
    fn database_type(&self) -> crate::connection::connector::DatabaseType {
        crate::connection::connector::DatabaseType::PostgreSQL
    }
    
    async fn test_connection(&self) -> Result<(), DatabaseError> {
        let config = self.create_config();
        let (client, connection) = config.connect(NoTls).await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        // 启动连接处理
        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("PostgreSQL连接错误: {}", e);
            }
        });
        
        // 测试连接
        client.simple_query("SELECT 1").await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        Ok(())
    }
    
    async fn connect(&mut self) -> Result<(), DatabaseError> {
        if self.client.is_some() {
            return Ok(());
        }
        
        let config = self.create_config();
        let (client, connection) = config.connect(NoTls).await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        // 启动连接处理
        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("PostgreSQL连接错误: {}", e);
            }
        });
        
        // 测试连接
        client.simple_query("SELECT 1").await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        self.client = Some(client);
        Ok(())
    }
    
    async fn disconnect(&mut self) -> Result<(), DatabaseError> {
        // Postgres客户端会在drop时自动断开连接
        self.client.take();
        Ok(())
    }
    
    fn is_connected(&self) -> bool {
        self.client.is_some()
    }
    
    async fn get_databases(&self) -> Result<Vec<DatabaseObject>, DatabaseError> {
        let client = self.client.as_ref().ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?;
        
        let query = "SELECT datname FROM pg_database WHERE datistemplate = false";
        let rows = client.simple_query(query).await.map_err(|e| DatabaseError::QueryError(e.into()))?;
        
        let mut databases = Vec::new();
        for row in rows {
            if let tokio_postgres::SimpleQueryMessage::Row(row) = row {
                if let Some(db_name) = row.get(0) {
                    databases.push(DatabaseObject {
                        name: db_name.to_string(),
                        r#type: DatabaseObjectType::Database,
                        path: vec![db_name.to_string()],
                        extra: None,
                    });
                }
            }
        }
        
        Ok(databases)
    }
    
    async fn get_database_objects(
        &self, 
        database: &str, 
        parent_path: &[String]
    ) -> Result<Vec<DatabaseObject>, DatabaseError> {
        let _client = self.client.as_ref().ok_or_else(|| DatabaseError::ConnectionError(anyhow::anyhow!("未连接到数据库")))?;
        
        // 如果是根路径，返回表和视图
        if parent_path.len() == 1 {
            let mut objects = Vec::new();
            
            // 切换到指定数据库
            let mut conn_config = self.create_config();
            conn_config.dbname(database);
            let (db_client, connection) = conn_config.connect(NoTls).await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
            
            // 启动连接处理
            tokio::spawn(async move {
                if let Err(e) = connection.await {
                    eprintln!("PostgreSQL连接错误: {}", e);
                }
            });
            
            // 获取表
            let tables_query = "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public'";
            let table_rows = db_client.simple_query(tables_query).await.map_err(|e| DatabaseError::QueryError(e.into()))?;
            
            for row in table_rows {
                if let tokio_postgres::SimpleQueryMessage::Row(row) = row {
                    if let Some(table_name) = row.get(0) {
                        objects.push(DatabaseObject {
                            name: table_name.to_string(),
                            r#type: DatabaseObjectType::Table,
                            path: vec![database.to_string(), table_name.to_string()],
                            extra: None,
                        });
                    }
                }
            }
            
            // 获取视图
            let views_query = "SELECT table_name FROM information_schema.views WHERE table_schema = 'public'";
            let view_rows = db_client.simple_query(views_query).await.map_err(|e| DatabaseError::QueryError(e.into()))?;
            
            for row in view_rows {
                if let tokio_postgres::SimpleQueryMessage::Row(row) = row {
                    if let Some(view_name) = row.get(0) {
                        objects.push(DatabaseObject {
                            name: view_name.to_string(),
                            r#type: DatabaseObjectType::View,
                            path: vec![database.to_string(), view_name.to_string()],
                            extra: None,
                        });
                    }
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
        // 切换到指定数据库
        let mut conn_config = self.create_config();
        conn_config.dbname(database);
        let (client, connection) = conn_config.connect(NoTls).await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        // 启动连接处理
        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("PostgreSQL连接错误: {}", e);
            }
        });
        
        // 执行查询
        let start_time = std::time::Instant::now();
        let rows = client.simple_query(query).await.map_err(|e| DatabaseError::QueryError(e.into()))?;
        let execution_time = start_time.elapsed().as_millis() as u64;
        
        // 处理结果
        let mut columns = Vec::new();
        let mut data_rows = Vec::new();
        
        for row in rows {
            match row {
                tokio_postgres::SimpleQueryMessage::Row(row) => {
                    if columns.is_empty() {
                        // 获取列名
                        columns = row.columns().iter()
                            .map(|col| col.name().to_string())
                            .collect();
                    }
                    
                    // 转换行数据
                    let mut row_data = Vec::new();
                    for i in 0..columns.len() {
                        let value = row.get(i);
                        row_data.push(value.map(|v| v.to_string()).unwrap_or("NULL".to_string()));
                    }
                    data_rows.push(row_data);
                },
                tokio_postgres::SimpleQueryMessage::CommandComplete(_) => {
                    // 命令完成消息，忽略
                },
                _ => {
                    // 其他消息类型，忽略
                }
            }
        }
        
        Ok(QueryResult {
            columns,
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
        // 切换到指定数据库
        let mut conn_config = self.create_config();
        conn_config.dbname(database);
        let (client, connection) = conn_config.connect(NoTls).await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        // 启动连接处理
        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("PostgreSQL连接错误: {}", e);
            }
        });
        
        // 执行非查询语句
        let result = client.simple_query(query).await.map_err(|e| DatabaseError::ExecuteError(e.into()))?;
        
        // 提取受影响的行数
        let affected_rows = result.iter()
            .find_map(|msg| {
                if let tokio_postgres::SimpleQueryMessage::CommandComplete(cmd) = msg {
                    cmd.to_string().split_whitespace().nth(1).and_then(|s| s.parse::<u64>().ok())
                } else {
                    None
                }
            })
            .unwrap_or(0);
        
        Ok(affected_rows)
    }
    
    async fn get_table_structure(
        &self, 
        database: &str, 
        table: &str
    ) -> Result<Vec<TableColumn>, DatabaseError> {
        // 切换到指定数据库
        let mut conn_config = self.create_config();
        conn_config.dbname(database);
        let (client, connection) = conn_config.connect(NoTls).await.map_err(|e| DatabaseError::ConnectionError(e.into()))?;
        
        // 启动连接处理
        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("PostgreSQL连接错误: {}", e);
            }
        });
        
        // 查询表结构
        let query = r#"
            SELECT 
                column_name, 
                data_type, 
                is_nullable = 'YES' as is_nullable, 
                column_default, 
                column_name IN (SELECT column_name FROM information_schema.key_column_usage WHERE table_name = $1 AND constraint_name LIKE '%_pkey') as is_primary_key
            FROM information_schema.columns 
            WHERE table_name = $1 AND table_schema = 'public'
            ORDER BY ordinal_position
        "#;
        
        let rows = client.query(query, &[&table]).await.map_err(|e| DatabaseError::QueryError(e.into()))?;
        
        let mut columns = Vec::new();
        for row in rows {
            let name: String = row.get(0);
            let data_type: String = row.get(1);
            let is_nullable: bool = row.get(2);
            let default_value: Option<String> = row.get(3);
            let is_primary_key: bool = row.get(4);
            
            columns.push(TableColumn {
                name,
                data_type,
                is_primary_key,
                is_nullable,
                default_value,
                description: None,
            });
        }
        
        Ok(columns)
    }
}
