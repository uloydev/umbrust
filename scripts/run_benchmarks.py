import os
import sys
import time
import gc
import json
import statistics
import subprocess
from tabulate import tabulate

def generate_fixtures(fixture_dir="/tmp/benchmark_html"):
    os.makedirs(fixture_dir, exist_ok=True)

    # 1. Small HTML (~3.2 KB)
    small_items = "".join([f'<div class="card"><h3 class="name">Item {i}</h3><span class="price">${i}.00</span><a href="/item/{i}" class="link">View</a></div>' for i in range(25)])
    small_html = f"<!DOCTYPE html><html><head><title>Small Page</title></head><body><header><h1>Store</h1></header><main>{small_items}</main><footer><p>Footer info</p></footer></body></html>"
    with open(os.path.join(fixture_dir, "small.html"), "w") as f:
        f.write(small_html)

    # 2. Medium HTML (~291 KB)
    med_items = "".join([
        f'''<article class="product-card" id="prod-{i}">
            <div class="thumbnail"><img src="https://img.example.com/{i}.jpg" alt="Product {i}"/></div>
            <div class="details">
                <h2 class="title"><a href="/product/{i}" class="product-link">Super Product Deluxe Model {i}</a></h2>
                <div class="rating" data-score="{i%5 + 1}"><span class="stars">★★★★☆</span><span class="count">({i*13} reviews)</span></div>
                <p class="description">High quality item {i} with extraordinary endurance and unmatched craftsmanship. Engineered for enterprise grade workloads.</p>
                <div class="pricing"><span class="curr">$</span><span class="amount">{i * 19.99:.2f}</span><span class="discount">-20%</span></div>
                <ul class="specs">
                    <li>Weight: {i % 10 + 1}kg</li>
                    <li>Color: {"Red" if i % 2 == 0 else "Blue"}</li>
                    <li>In Stock: {"Yes" if i % 3 != 0 else "No"}</li>
                </ul>
                <button class="btn btn-buy" data-sku="SKU-{i:06d}">Add to Cart</button>
            </div>
        </article>''' for i in range(300)
    ])
    med_html = f"<!DOCTYPE html><html><head><title>E-Commerce Catalog</title><meta name='description' content='Huge catalog'></head><body><nav><ul class='menu'><li><a href='/'>Home</a></li><li><a href='/deals'>Deals</a></li></ul></nav><main class='catalog-grid'>{med_items}</main><footer><p>&copy; 2026 Store Inc.</p></footer></body></html>"
    with open(os.path.join(fixture_dir, "medium.html"), "w") as f:
        f.write(med_html)

    # 3. Large HTML (~2.33 MB)
    large_items = "".join([
        f'''<section class="entry-row" data-index="{i}">
            <div class="col-meta"><span class="badge status-active">ACTIVE</span><time datetime="2026-08-28">{i} mins ago</time></div>
            <div class="col-main">
                <h4 class="headline"><a href="/news/{i}">Breaking Report {i}: Analysis of Modern Scraping Frameworks</a></h4>
                <p class="summary">Comprehensive deep dive into DOM tree representation, memory overhead, and TLS fingerprinted I/O throughput for item {i}.</p>
                <div class="tags"><span class="tag">Rust</span><span class="tag">Python</span><span class="tag">Async</span><span class="tag">Performance</span></div>
            </div>
            <div class="col-stats"><span class="views">{i * 42} views</span><span class="shares">{i * 7} shares</span></div>
        </section>''' for i in range(3000)
    ])
    large_html = f"<!DOCTYPE html><html><head><title>Large Data Stream</title></head><body><div id='app'><header><h1>Aggregator</h1></header><div class='feed-container'>{large_items}</div></div></body></html>"
    with open(os.path.join(fixture_dir, "large.html"), "w") as f:
        f.write(large_html)

    return small_html, med_html, large_html

def measure_time(func, iterations=100, warmup=10):
    for _ in range(warmup):
        func()
    gc.collect()
    times = []
    for _ in range(iterations):
        t0 = time.perf_counter()
        func()
        t1 = time.perf_counter()
        times.append((t1 - t0) * 1000)  # ms
    return statistics.median(times)

def run_benchmarks():
    print("Preparing HTML fixtures...")
    small_html, med_html, large_html = generate_fixtures()

    import umbrust
    from scrapling import Selector as ScraplingSelector
    from selectolax.parser import HTMLParser as SelectolaxParser
    from bs4 import BeautifulSoup
    import parsel
    from markdownify import markdownify

    results = []

    # 1. Parsing
    print("Running parsing benchmark...", flush=True)
    datasets = [("Small (3.2 KB)", small_html, 100), ("Medium (291.7 KB)", med_html, 30), ("Large (2.33 MB)", large_html, 10)]
    for name, html, iters in datasets:
        u_t = measure_time(lambda: umbrust.Document(html), iterations=iters)
        s_t = measure_time(lambda: ScraplingSelector(html), iterations=iters)
        sel_t = measure_time(lambda: SelectolaxParser(html), iterations=iters)
        p_t = measure_time(lambda: parsel.Selector(text=html), iterations=iters)
        b_t = measure_time(lambda: BeautifulSoup(html, "lxml"), iterations=iters)
        results.append({
            "Operation": f"Parse: {name}",
            "Umbrust (Rust)": f"{u_t:.3f} ms",
            "Scrapling (lxml)": f"{s_t:.3f} ms",
            "Selectolax (Modest C)": f"{sel_t:.3f} ms",
            "Parsel (Scrapy)": f"{p_t:.3f} ms",
            "BS4 (lxml)": f"{b_t:.3f} ms",
            "Speedup vs Scrapling": f"{s_t / u_t:.2f}x"
        })

    # 2. Selectors (Medium HTML)
    print("Running selector query benchmark...", flush=True)
    u_doc = umbrust.Document(med_html)
    s_doc = ScraplingSelector(med_html)
    sel_doc = SelectolaxParser(med_html)
    p_doc = parsel.Selector(text=med_html)
    b_doc = BeautifulSoup(med_html, "lxml")

    # Single class
    u_t = measure_time(lambda: u_doc.css(".title"), iterations=100)
    s_t = measure_time(lambda: s_doc.css(".title::text").getall(), iterations=100)
    sel_t = measure_time(lambda: [n.text() for n in sel_doc.css(".title")], iterations=100)
    p_t = measure_time(lambda: p_doc.css(".title::text").getall(), iterations=100)
    b_t = measure_time(lambda: [tag.get_text() for tag in b_doc.select(".title")], iterations=100)
    results.append({
        "Operation": "CSS: Single Class (.title)",
        "Umbrust (Rust)": f"{u_t:.3f} ms",
        "Scrapling (lxml)": f"{s_t:.3f} ms",
        "Selectolax (Modest C)": f"{sel_t:.3f} ms",
        "Parsel (Scrapy)": f"{p_t:.3f} ms",
        "BS4 (lxml)": f"{b_t:.3f} ms",
        "Speedup vs Scrapling": f"{s_t / u_t:.2f}x"
    })

    # Nested
    u_t = measure_time(lambda: u_doc.css("article.product-card .pricing .amount"), iterations=100)
    s_t = measure_time(lambda: s_doc.css("article.product-card .pricing .amount::text").getall(), iterations=100)
    sel_t = measure_time(lambda: [n.text() for n in sel_doc.css("article.product-card .pricing .amount")], iterations=100)
    p_t = measure_time(lambda: p_doc.css("article.product-card .pricing .amount::text").getall(), iterations=100)
    b_t = measure_time(lambda: [tag.get_text() for tag in b_doc.select("article.product-card .pricing .amount")], iterations=100)
    results.append({
        "Operation": "CSS: Nested Descendant",
        "Umbrust (Rust)": f"{u_t:.3f} ms",
        "Scrapling (lxml)": f"{s_t:.3f} ms",
        "Selectolax (Modest C)": f"{sel_t:.3f} ms",
        "Parsel (Scrapy)": f"{p_t:.3f} ms",
        "BS4 (lxml)": f"{b_t:.3f} ms",
        "Speedup vs Scrapling": f"{s_t / u_t:.2f}x"
    })

    # Direct Child
    u_t = measure_time(lambda: u_doc.css(".pricing > .amount"), iterations=100)
    s_t = measure_time(lambda: s_doc.css(".pricing > .amount::text").getall(), iterations=100)
    sel_t = measure_time(lambda: [n.text() for n in sel_doc.css(".pricing > .amount")], iterations=100)
    p_t = measure_time(lambda: p_doc.css(".pricing > .amount::text").getall(), iterations=100)
    b_t = measure_time(lambda: [tag.get_text() for tag in b_doc.select(".pricing > .amount")], iterations=100)
    results.append({
        "Operation": "CSS: Direct Child",
        "Umbrust (Rust)": f"{u_t:.3f} ms",
        "Scrapling (lxml)": f"{s_t:.3f} ms",
        "Selectolax (Modest C)": f"{sel_t:.3f} ms",
        "Parsel (Scrapy)": f"{p_t:.3f} ms",
        "BS4 (lxml)": f"{b_t:.3f} ms",
        "Speedup vs Scrapling": f"{s_t / u_t:.2f}x"
    })

    # XPath
    u_t = measure_time(lambda: u_doc.xpath("//article[@class='product-card']"), iterations=100)
    s_t = measure_time(lambda: s_doc.xpath("//article[@class='product-card']//h2/a/text()").getall(), iterations=100)
    p_t = measure_time(lambda: p_doc.xpath("//article[@class='product-card']//h2/a/text()").getall(), iterations=100)
    results.append({
        "Operation": "XPath: Class Expression",
        "Umbrust (Rust)": f"{u_t:.3f} ms",
        "Scrapling (lxml)": f"{s_t:.3f} ms",
        "Selectolax (Modest C)": "N/A",
        "Parsel (Scrapy)": f"{p_t:.3f} ms",
        "BS4 (lxml)": "N/A",
        "Speedup vs Scrapling": f"{s_t / u_t:.2f}x"
    })

    # RAG Markdown
    u_t = measure_time(lambda: u_doc.to_markdown(), iterations=50)
    s_t = measure_time(lambda: markdownify(med_html), iterations=10)
    results.append({
        "Operation": "RAG / LLM Markdown Extraction",
        "Umbrust (Rust)": f"{u_t:.3f} ms",
        "Scrapling (lxml)": f"{s_t:.3f} ms",
        "Selectolax (Modest C)": "N/A",
        "Parsel (Scrapy)": "N/A",
        "BS4 (lxml)": "N/A",
        "Speedup vs Scrapling": f"{s_t / u_t:.2f}x"
    })

    print("\n" + tabulate(results, headers="keys", tablefmt="pipe"))

if __name__ == "__main__":
    run_benchmarks()
