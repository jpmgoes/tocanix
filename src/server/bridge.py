"""Private JSON lines adapter for the local Python providers."""
import asyncio
import base64
import json
import os
import socket
import sys
from contextlib import AsyncExitStack
from pathlib import Path

os.umask(0o077)
cfg = json.load(sys.stdin)
options = cfg["options"]
headless = cfg["mode"] != "Window"
profile = cfg["dir"]
size = options.get("viewport", {"width": 1280, "height": 800})
chrome = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" if sys.platform=="darwin" else "/opt/google/chrome/chrome"


async def launch(stack):
    if cfg["engine"] == "Crawl4AI":
        from crawl4ai import BrowserConfig
        from crawl4ai.async_configs import ProxyConfig
        from crawl4ai.browser_manager import BrowserManager

        config = BrowserConfig(
            headless=headless, user_data_dir=profile, use_persistent_context=True,
            viewport_width=size["width"], viewport_height=size["height"],
            ignore_https_errors=False, accept_downloads=options.get("accept-downloads", False),
            proxy_config=ProxyConfig(server=cfg["proxy"]) if cfg["proxy"] else None,
        )
        manager = BrowserManager(config)
        await manager.start()
        stack.push_async_callback(manager.close)
        return manager.default_context

    from playwright.async_api import async_playwright
    pw = await stack.enter_async_context(async_playwright())
    if cfg["engine"] == "BrowserUse":
        from browser_use.browser.local import LocalBrowser
        local = LocalBrowser()
        stack.callback(local.stop)
        endpoint = local.start(executable_path=chrome, headless=headless, user_data_dir=profile)
    elif cfg["engine"] == "Skyvern":
        from skyvern.cli.core.browser_launcher import launch_chrome_with_cdp, terminate_browser
        with socket.socket() as probe:
            probe.bind(("127.0.0.1", 0))
            port = probe.getsockname()[1]
        local = await launch_chrome_with_cdp(
            port=port, profile_dir=profile, chrome_path=chrome, headless=headless,
            profile_name=options.get("profile-directory", "Default")
        )
        stack.callback(terminate_browser, local)
        endpoint = local.cdp_ws_url
    else:
        raise ValueError("Unknown provider")
    browser = await pw.chromium.connect_over_cdp(endpoint, slow_mo=options.get("slow-mo",0))
    stack.push_async_callback(browser.close)
    return browser.contexts[0]


async def serve(ctx):
    done = asyncio.Event()
    ctx.on("close", lambda *_: done.set())
    page = ctx.pages[-1] if ctx.pages else await ctx.new_page()

    async def resize(target):
        if cfg["engine"] == "BrowserUse" and (headless or "viewport" in options):
            await target.set_viewport_size(size)
    await resize(page)

    def selected(target):
        nonlocal page
        page = target
        asyncio.create_task(resize(page))
    ctx.on("page", selected)

    async def tab_info(q, index):
        try:
            title = await q.title()
        except Exception:
            title = ""
        return {"index":index, "tab":str(id(q)), "active":q==page, "url":q.url, "title":title}

    async def handle(action, p):
        nonlocal page
        if action == "close":
            return {"closed":True}
        if page.is_closed():
            page = ctx.pages[-1] if ctx.pages else await ctx.new_page()
        pages = ctx.pages
        if action == "tabs":
            return {"tabs":await asyncio.gather(*(tab_info(q,i) for i,q in enumerate(pages)))}
        if action == "favicons":
            async def icon(url):
                q = next((q for q in pages if q.url == url), None)
                if q:
                    try:
                        png = await q.evaluate(cfg["pageIcon"], url)
                        if isinstance(png, str) and len(png) <= 16384:
                            return png
                    except Exception:
                        pass
                return None
            return {"icons": await asyncio.gather(*(icon(url) for url in p["urls"]))}
        if action == "agent_new":
            q = await ctx.new_page()
            await resize(q)
            return {"tab":str(id(q))}
        if action == "agent":
            q = next(q for q in pages if str(id(q))==p["tab"])
            op, a = p["op"], p["args"]
            if op=="inspect":
                return await q.evaluate(cfg["inspect"])
            if op=="move":
                await q.mouse.move(a["x"],a["y"],steps=7)
            elif op=="click":
                await q.mouse.click(a["x"],a["y"])
            elif op=="press":
                await q.keyboard.press(a["key"])
            elif op=="type":
                await q.keyboard.type(a["text"],delay=35)
            elif op=="scroll":
                await q.mouse.wheel(0,a["amount"]*(-1 if a["direction"]=="up" else 1))
            elif op=="open":
                await q.goto(a["url"],wait_until="domcontentloaded",timeout=18000)
            else:
                raise ValueError()
            return {"tab":str(id(q))}
        if action == "new_tab":
            page = await ctx.new_page()
            await resize(page)
            await page.bring_to_front()
        elif action in ("switch","close_tab"):
            target = next(q for q in pages if str(id(q))==p["tab"]) if p.get("tab") else pages[p["index"]]
            if action=="close_tab":
                if len(pages)==1:
                    page = await ctx.new_page()
                if page==target:
                    index=pages.index(target)
                    page=pages[index+1] if index+1<len(pages) else pages[index-1]
                await target.close()
            else:
                page=target
            await page.bring_to_front()
        elif action == "mouse_move":
            await page.mouse.move(p["x"],p["y"])
            cursor=await page.evaluate("""([x,y])=>{
              const el=document.elementFromPoint(x,y);
              if (!el) return 'default';
              const cur=getComputedStyle(el).cursor;
              return cur==='auto' && (el.isContentEditable || el.matches('input, textarea'))?'text':cur;
            }""",[p["x"],p["y"]])
            return {"cursor":cursor}
        elif action in ("mouse_down","mouse_up"):
            await page.mouse.move(p["x"],p["y"])
            method = page.mouse.down if action=="mouse_down" else page.mouse.up
            await method(click_count=p["count"])
        elif action == "screenshot":
            preview = p.get("preview")
            target = next(q for q in pages if str(id(q)) == p["tab"]) if preview else page
            raw = await target.screenshot(type="jpeg", quality=82 if preview else 86, scale="css", timeout=2500 if preview else 4000)
            return {"tab":str(id(target)), "base64":base64.b64encode(raw).decode("ascii")}
        elif action == "open":
            await page.goto(p["url"], wait_until="domcontentloaded", timeout=18000)
        elif action in ("back","forward","reload"):
            method = {"back":page.go_back, "forward":page.go_forward, "reload":page.reload}[action]
            await method(wait_until="domcontentloaded", timeout=18000)
        elif action == "mouse_click":
            await page.mouse.click(p["x"],p["y"])
        elif action == "clipboard":
            if p.get("tab") and str(id(page)) != p["tab"]:
                return {"result":None}
            return {"result":await page.evaluate(cfg["clipboard"],p)}
        elif action == "press":
            await page.keyboard.press(p["key"])
        elif action == "scroll":
            await page.mouse.wheel(0,p["amount"] * (-1 if p["direction"]=="up" else 1))
        else:
            raise ValueError()
        return {"url":page.url}

    async def receive(reader, writer):
        try:
            line = await asyncio.wait_for(reader.readline(), 3)
            if not line:
                return
            try:
                req = json.loads(line)
                data = await handle(req["action"], req.get("params", {}))
                result = {"success":True, "data":data}
            except Exception:
                result = {"success":False}
            writer.write((json.dumps(result)+"\n").encode())
            await writer.drain()
            if result["success"] and req["action"]=="close":
                done.set()
        finally:
            writer.close()

    async with await asyncio.start_unix_server(receive, path=cfg["socket"], limit=8*1024*1024) as server:
        await done.wait()
        server.close()
    Path(cfg["socket"]).unlink(missing_ok=True)


async def main():
    async with AsyncExitStack() as stack:
        ctx = await launch(stack)
        await serve(ctx)


asyncio.run(main())
