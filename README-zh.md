# Todo TUI - 终端待办事项管理工具

一个快速、键盘驱动的终端待办事项管理工具，专为开发者和系统管理员设计。

## 功能特性

- 键盘驱动的 TUI 界面
- 支持标签分类
- 搜索和筛选功能
- 自动保存数据
- 简洁高效的交互设计

## 一键安装

```bash
cargo install --git https://github.com/your-repo/todo.git
```

或者克隆后本地安装：

```bash
git clone https://github.com/your-repo/todo.git
cd todo
cargo install --path .
```

安装完成后，直接运行：

```bash
todo
```

## 命令行使用

```bash
# 启动 TUI 界面（默认）
todo

# 添加待办
todo add "完成项目报告 #work"

# 列出所有待办
todo list

# 标记完成
todo done 1

# 删除待办
todo rm 1

# 切换完成状态
todo toggle 1

# 搜索待办
todo search "报告"
```

## TUI 快捷键

### 导航

| 快捷键 | 功能 |
|--------|------|
| `j` 或 `↓` | 向下移动选择 |
| `k` 或 `↑` | 向上移动选择 |
| `g` | 跳转到列表顶部 |
| `G` | 跳转到列表底部 |

### 待办操作

| 快捷键 | 功能 |
|--------|------|
| `n` | 新建待办事项 |
| `x` | 切换完成状态（标记完成/取消完成） |
| `d` | 删除选中的待办 |

### 搜索和筛选

| 快捷键 | 功能 |
|--------|------|
| `/` | 进入搜索模式 |
| `a` | 显示全部（All） |
| `c` | 只显示已完成的（Completed） |
| `o` | 只显示进行中的（Active） |
| `t` | 按标签筛选（提示使用 `/` 搜索标签） |

### 其他

| 快捷键 | 功能 |
|--------|------|
| `?` | 显示帮助窗口 |
| `q` | 退出程序 |
| `Esc` | 取消当前操作 / 返回上一级 |

### 搜索模式

在搜索模式下：
- 输入关键词搜索标题和标签
- 按 `Enter` 确认搜索
- 按 `Esc` 清除搜索并返回

### 新建待办

在新建模式下：
- 输入待办内容
- 使用 `#标签名` 添加标签（如 `#work #urgent`）
- 按 `Enter` 保存
- 按 `Esc` 取消

## 数据存储

所有数据保存在用户主目录的隐藏文件中：

```
~/.todo.json
```

这是一个 JSON 格式的文件，可以直接查看或备份：

```bash
# 查看数据
cat ~/.todo.json

# 备份数据
cp ~/.todo.json ~/.todo.json.backup

# 恢复数据
cp ~/.todo.json.backup ~/.todo.json
```

## 示例工作流

```bash
# 1. 启动 TUI
todo

# 2. 按 n 新建待办，输入：完成 Rust 学习 #coding #learning
# 3. 按 n 继续添加：购买生活用品 #shopping
# 4. 使用 j/k 导航，x 标记完成
# 5. 按 / 搜索 "coding" 查找特定待办
# 6. 按 q 退出
```

## 依赖

- Rust 2021 edition
- ratatui 0.28 - TUI 框架
- crossterm 0.28 - 终端处理
- clap 4.5 - CLI 参数解析

## 许可证

MIT License