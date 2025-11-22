import os
import requests
from bs4 import BeautifulSoup
from markdownify import markdownify as md

BASE_URL = "https://wiki.metacubex.one/en/config/"
OUTPUT_DIR = "./data"

def fetch_page(url):
    """下载网页并返回 BeautifulSoup 对象"""
    resp = requests.get(url)
    resp.raise_for_status()
    return BeautifulSoup(resp.text, "html.parser")

def extract_links(soup):
    """提取 config 页面下的所有子链接"""
    links = []
    for a in soup.find_all("a", href=True):
        href = a["href"]
        if href.startswith("/en/config/") and not href.endswith("/en/config/"):
            full_url = "https://wiki.metacubex.one" + href
            if full_url not in links:
                links.append(full_url)
    return links

def save_markdown(content, filename):
    """保存为 markdown 文件"""
    os.makedirs(OUTPUT_DIR, exist_ok=True)
    filepath = os.path.join(OUTPUT_DIR, filename)
    with open(filepath, "w", encoding="utf-8") as f:
        f.write(content)

def scrape_config_docs():
    # 抓取主页面
    soup = fetch_page(BASE_URL)
    links = extract_links(soup)

    print(f"发现 {len(links)} 个子页面")

    for url in links:
        print(f"正在处理: {url}")
        page = fetch_page(url)
        # 只取正文部分
        main_content = page.find("main") or page
        markdown_text = md(str(main_content))
        # 文件名用最后的路径部分
        filename = url.rstrip("/").split("/")[-1] + ".md"
        save_markdown(markdown_text, filename)

if __name__ == "__main__":
    scrape_config_docs()
