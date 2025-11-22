use anyhow::{Context, Result};
use reqwest::blocking::Client;
use scraper::{Html, Selector};
use std::collections::HashSet;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::thread;
use std::time::Duration;

const BASE_URL: &str = "https://wiki.metacubex.one/en/config/";
const OUTPUT_DIR: &str = "./data";
const REQUEST_INTERVAL: Duration = Duration::from_secs(10);

fn main() -> Result<()> {
    println!("Clash 配置文档爬虫 (Rust 版本)");
    println!("================================");
    
    scrape_config_docs()?;
    
    Ok(())
}

/// 下载网页并返回 HTML 文本
fn fetch_page(client: &Client, url: &str) -> Result<String> {
    let resp = client
        .get(url)
        .send()
        .context("Failed to send request")?;
    
    resp.error_for_status_ref()
        .context("HTTP error status")?;
    
    let text = resp.text().context("Failed to get response text")?;
    Ok(text)
}

/// 提取 config 页面下的所有子链接
fn extract_links(html: &str) -> Result<Vec<String>> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("a[href]").unwrap();
    
    let mut links = HashSet::new();
    
    for element in document.select(&selector) {
        if let Some(href) = element.value().attr("href") {
            // 匹配以 /en/config/ 开头但不完全等于 /en/config/ 的链接
            if href.starts_with("/en/config/") && href != "/en/config/" {
                let full_url = format!("https://wiki.metacubex.one{}", href);
                links.insert(full_url);
            }
        }
    }
    
    Ok(links.into_iter().collect())
}

/// 保存为 markdown 文件
fn save_markdown(content: &str, filename: &str) -> Result<()> {
    fs::create_dir_all(OUTPUT_DIR).context("Failed to create output directory")?;
    
    let filepath = Path::new(OUTPUT_DIR).join(filename);
    fs::write(&filepath, content)
        .context(format!("Failed to write file: {:?}", filepath))?;
    
    Ok(())
}

/// 从用户获取确认
fn get_user_confirmation(prompt: &str) -> bool {
    print!("{} (y/n): ", prompt);
    io::stdout().flush().unwrap();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    
    input.trim().to_lowercase() == "y"
}

/// 主爬取逻辑
fn scrape_config_docs() -> Result<()> {
    let client = Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .timeout(Duration::from_secs(30))
        .build()
        .context("Failed to build HTTP client")?;
    
    // 1. 抓取主页面
    println!("\n正在获取主页面: {}", BASE_URL);
    let html = fetch_page(&client, BASE_URL)
        .context("Failed to fetch base page")?;
    
    // 2. 提取所有子链接
    let links = extract_links(&html)
        .context("Failed to extract links")?;
    
    println!("\n发现 {} 个子页面:", links.len());
    for (i, url) in links.iter().enumerate() {
        println!("  {}. {}", i + 1, url);
    }
    
    // 3. 用户确认
    println!();
    if !get_user_confirmation("是否开始爬取这些页面?") {
        println!("操作已取消。");
        return Ok(());
    }
    
    // 4. 爬取每个页面
    println!("\n开始爬取...");
    println!("(每次请求间隔 {} 秒)\n", REQUEST_INTERVAL.as_secs());
    
    for (i, url) in links.iter().enumerate() {
        println!("[{}/{}] 正在处理: {}", i + 1, links.len(), url);
        
        match fetch_page(&client, url) {
            Ok(page_html) => {
                // 解析 HTML 并提取 main 内容
                let document = Html::parse_document(&page_html);
                
                // 尝试提取 main 标签，如果没有就用整个文档
                let content_html = if let Ok(main_selector) = Selector::parse("main") {
                    if let Some(main_element) = document.select(&main_selector).next() {
                        main_element.html()
                    } else {
                        page_html.clone()
                    }
                } else {
                    page_html.clone()
                };
                
                // 转换为 Markdown
                let markdown_text = html2md::parse_html(&content_html);
                
                // 生成文件名
                let filename = url
                    .trim_end_matches('/')
                    .split('/')
                    .last()
                    .unwrap_or("index")
                    .to_string() + ".md";
                
                // 保存文件
                match save_markdown(&markdown_text, &filename) {
                    Ok(_) => println!("  ✓ 已保存: {}", filename),
                    Err(e) => println!("  ✗ 保存失败: {} - {}", filename, e),
                }
            }
            Err(e) => {
                println!("  ✗ 请求失败: {}", e);
            }
        }
        
        // 如果不是最后一个，等待指定时间
        if i < links.len() - 1 {
            thread::sleep(REQUEST_INTERVAL);
        }
    }
    
    println!("\n爬取完成! 文件保存在: {}", OUTPUT_DIR);
    Ok(())
}