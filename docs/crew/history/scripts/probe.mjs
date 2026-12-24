const { chromium } = await import(process.cwd() + "/node_modules/playwright-core/index.mjs");
const b = await chromium.launch({ executablePath: "/etc/profiles/per-user/$USER/bin/google-chrome", headless: true, args: ["--no-sandbox","--disable-gpu"] });
const p = await b.newPage({ viewport: { width: 1440, height: 900 } });
p.on("console", (m) => console.log("console", m.type(), m.text().slice(0, 300)));
p.on("pageerror", (e) => console.log("pageerror", e.stack?.slice(0, 600)));
await p.goto("http://127.0.0.1:7893", { waitUntil: "networkidle" });
await p.waitForTimeout(3000);
console.log(await p.evaluate(() => document.body.innerText.slice(0, 400)));
await b.close();
