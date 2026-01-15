# Visual Studio SQL

一个基于Rust和Egui构建的现代化数据库管理工具，支持多种数据库类型，提供直观易用的用户界面。

## 功能特性

- 🎨 **现代化UI界面**：基于Egui框架构建的美观、响应式界面
- 🌍 **多语言支持**：内置本地化功能，支持多种语言切换
- 📊 **数据库管理**：支持MySQL、PostgreSQL、SQLite和Redis数据库
- 📁 **连接管理**：可视化管理多个数据库连接
- 🔍 **数据浏览**：直观地浏览数据库表结构和数据
- 📝 **SQL编辑器**：内置SQL编辑器，支持语法高亮和执行
- 📈 **数据统计**：实时显示数据库统计信息

## 技术栈

- **语言**：Rust 2021
- **UI框架**：eframe + egui
- **数据库驱动**：
  - MySQL: `mysql_async`
  - PostgreSQL: `tokio-postgres`
  - SQLite: `rusqlite`
  - Redis: `redis`
- **异步运行时**：Tokio
- **序列化**：Serde
- **错误处理**：anyhow + thiserror
- **日志**：log + env_logger

## 安装和运行

### 前置要求

- Rust 1.70或更高版本
- Cargo包管理器

### 安装步骤

1. 克隆项目仓库

```bash
git clone <repository-url>
cd visual-studio-sql
```

2. 构建项目

```bash
cargo build --release
```

3. 运行应用程序

```bash
cargo run --release
```

## 项目结构

```
src/
├── app.rs              # 应用程序核心逻辑
├── main.rs             # 程序入口点
├── connection/         # 数据库连接模块
│   └── mod.rs         # 连接模块声明
├── ui/                 # UI组件模块
│   ├── top_panel.rs    # 顶部面板组件
│   ├── left_panel.rs   # 左侧面板组件
│   ├── main_panel.rs   # 主面板组件
│   ├── main_bottom.rs  # 主面板底部组件
│   ├── right_panel.rs  # 右侧面板组件
│   └── mod.rs         # UI模块声明
├── localization/       # 本地化模块
└── utils.rs            # 工具函数
```

## 使用说明

### 界面布局

应用程序采用经典的数据库管理工具布局：

1. **顶部面板**：包含应用标题和菜单栏
2. **左侧面板**：显示数据库连接树和数据库列表
3. **右侧面板**：显示选中对象的属性信息
4. **主面板**：显示主要内容，如表数据、查询结果等
5. **底部面板**：显示状态信息和统计数据

### 数据库连接

1. 点击菜单栏的「连接」按钮
2. 选择数据库类型（MySQL、PostgreSQL、SQLite或Redis）
3. 输入连接信息
4. 点击「连接」按钮建立连接

### 浏览数据

1. 在左侧面板中展开数据库连接
2. 选择要浏览的数据库和表
3. 表数据将显示在主面板中

### 执行SQL查询

1. 点击菜单栏的「查询」按钮
2. 在SQL编辑器中输入查询语句
3. 点击「执行」按钮运行查询
4. 查询结果将显示在主面板中

## 开发说明

### 贡献指南

欢迎提交Issue和Pull Request！

### 开发环境设置

1. 安装Rust和Cargo
2. 克隆项目仓库
3. 安装依赖：`cargo build`
4. 运行开发版本：`cargo run`

### 代码结构

- `src/app.rs`：应用程序核心逻辑和UI渲染
- `src/connection/`：数据库连接和操作逻辑
- `src/ui/`：各UI组件的实现
- `src/localization/`：多语言支持实现

## 许可证

MIT License

## 联系方式

如有问题或建议，请通过以下方式联系：

- 提交Issue：[GitHub Issues](<repository-issues-url>)
- 发送邮件：<contact-email>

---

**Visual Studio SQL** - 现代化数据库管理工具，让数据库操作更简单！