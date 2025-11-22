# 使用说明

## 配置文档爬虫工具 (pc)

这是一个用 Rust 编写的 Clash 配置文档爬虫工具，用于从 MetaCubeX Wiki 抓取配置相关文档。

## 功能特性

- ✅ 自动发现并列出所有子页面
- ✅ 用户确认机制（在爬取前展示页面列表）
- ✅ 限流保护（每次请求间隔 10 秒）
- ✅ 单线程顺序请求
- ✅ HTML 转 Markdown 格式
- ✅ 友好的错误处理

## 编译

```bash
cargo build --bin pc --release
```

## 运行

```bash
# 调试版本
cargo run --bin pc

# 或直接运行编译后的可执行文件
./target/debug/pc

# 发布版本（优化后）
./target/release/pc
```

## 输出

所有抓取的文档将保存在 `./data` 目录下，文件名格式为 `<页面名称>.md`。

## 运行流程

1. 程序启动后会首先访问主页面: `https://wiki.metacubex.one/en/config/`
2. 解析并提取所有子页面链接
3. 显示发现的页面列表
4. 等待用户确认（输入 `y` 继续，其他键取消）
5. 依次爬取每个页面（每次请求间隔 10 秒）
6. 将内容转换为 Markdown 并保存到本地

## 示例输出

```
Clash 配置文档爬虫 (Rust 版本)
================================

正在获取主页面: https://wiki.metacubex.one/en/config/

发现 15 个子页面:
  1. https://wiki.metacubex.one/en/config/general
  2. https://wiki.metacubex.one/en/config/dns
  3. https://wiki.metacubex.one/en/config/proxies
  ...

是否开始爬取这些页面? (y/n): y

开始爬取...
(每次请求间隔 10 秒)

[1/15] 正在处理: https://wiki.metacubex.one/en/config/general
  ✓ 已保存: general.md
[2/15] 正在处理: https://wiki.metacubex.one/en/config/dns
  ✓ 已保存: dns.md
...

爬取完成! 文件保存在: ./data
```

## 依赖项

- `reqwest`: HTTP 客户端
- `scraper`: HTML 解析
- `html2md`: HTML 到 Markdown 转换
- `anyhow`: 错误处理

## 注意事项

- 请遵守目标网站的 robots.txt 和使用条款
- 程序已内置 10 秒请求间隔，避免对服务器造成负担
- 如果网络不稳定，部分页面可能爬取失败，但不会影响其他页面的爬取
