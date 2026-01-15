// 工具函数模块

/// 格式化字节大小为人类可读的字符串
pub fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    
    let k = 1024.0;
    let sizes = ["B", "KB", "MB", "GB", "TB", "PB"];
    let i = (bytes as f64).log(k) as usize;
    let i = i.min(sizes.len() - 1);
    
    format!("{:.2} {}", bytes as f64 / k.powi(i as i32), sizes[i])
}

/// 格式化查询执行时间
pub fn format_execution_time(ms: u64) -> String {
    if ms < 1000 {
        format!("{} ms", ms)
    } else {
        format!("{:.2} s", ms as f64 / 1000.0)
    }
}

/// 验证数据库连接名称是否有效
pub fn is_valid_connection_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 100
}

/// 生成随机字符串
pub fn generate_random_string(length: usize) -> String {
    use rand::Rng;
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    
    let mut rng = rand::thread_rng();
    (0..length)
        .map(|_| CHARSET[rng.gen_range(0..CHARSET.len())] as char)
        .collect()
}
