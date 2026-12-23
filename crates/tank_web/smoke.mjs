import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const args = process.argv.slice(2);
const measuring = args.includes("--measure");
const [output, ...sizes] = args.filter((arg) => arg !== "--measure");
assert(output, "Usage: node crates/tank_web/smoke.mjs SCREENSHOT_DIR [--measure] [WIDTHxHEIGHT ...]");
const screenshots = resolve(output);
await mkdir(screenshots, { recursive: true });
const assets = new Map();
for (const [file, type] of [
    ["index.html", "text/html"], ["tank_web.js", "text/javascript"],
    ["tank_web_bg.wasm", "application/wasm"],
]) {
    assets.set("/" + file, { body: await readFile(join("dist", file)), type });
}
assets.set("/", assets.get("/index.html"));
let workspace, browser, browserExit;
const stop = new AbortController();
for (const [signal, status] of [["SIGINT", 130], ["SIGTERM", 143]]) {
    process.on(signal, () => {
        process.exitCode = status;
        stop.abort(new Error(`Interrupted by ${signal}`));
    });
}
// While set, the server holds the WebAssembly download until the promise settles.
let holdWasm;
const server = createServer(async (request, response) => {
    const asset = assets.get(request.url);
    if (request.url === "/tank_web_bg.wasm") await holdWasm;
    if (!asset) {
        response.writeHead(404).end();
        return;
    }
    response.writeHead(200, { "Content-Type": asset.type }).end(asset.body);
});
function launchBrowser() {
    browser = spawn("chromium", [
        "--headless", "--remote-debugging-pipe", "--disable-background-networking",
        "--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader",
        "--force-device-scale-factor=2.6", "--no-first-run", "--disable-crash-reporter",
        "--user-data-dir=" + join(workspace, "profile"), "about:blank",
    ], {
        cwd: workspace,
        detached: true,
        // Keep Chromium's Unix socket path short while confining its files to the workspace.
        env: { ...process.env, TMPDIR: "/proc/self/cwd", XDG_CONFIG_HOME: workspace, XDG_CACHE_HOME: workspace },
        stdio: ["ignore", "ignore", "inherit", "pipe", "pipe"],
    });
    browserExit = new Promise((resolve) => browser.once("close", () => resolve(true)));
    browser.on("error", (error) => errors.push(error.message));
    browser.stdio[4].setEncoding("utf8").on("data", receive);
    browser.stdio[3].on("error", () => {}); // CDP commands have their own deadline.
}

function signalBrowser(signal) {
    if (!browser?.pid) return;
    try {
        process.kill(-browser.pid, signal); // Include Chromium's subprocesses.
    } catch (error) {
        if (error.code !== "ESRCH") throw error;
    }
}

const commands = new Map();
const errors = [];
const fileChooserListeners = new Map();
let downloadComplete = false;
let nextId = 0;
let partial = "";

function receive(chunk) {
    partial += chunk;
    const messages = partial.split("\0");
    partial = messages.pop();
    for (const frame of messages) {
        const { id, method, params, sessionId, error, result } = JSON.parse(frame);
        if (id) {
            commands.get(id)?.({ error, result });
        } else if (method === "Page.fileChooserOpened") {
            fileChooserListeners.get(sessionId)?.(params.backendNodeId);
        } else if (method === "Browser.downloadProgress" && params.state === "completed") {
            downloadComplete = true;
        } else if (method === "Runtime.exceptionThrown"
            || (method === "Runtime.consoleAPICalled" && ["error", "assert"].includes(params.type))
            || (method === "Log.entryAdded" && params.entry.level === "error")) {
            errors.push(JSON.stringify(params));
        }
    }
}

async function cdp(method, params = {}, sessionId, timeout = 5000) {
    stop.signal.throwIfAborted();
    const id = ++nextId;
    let timer;
    try {
        const { error, result } = await new Promise((resolve, reject) => {
            timer = setTimeout(() => reject(new Error(`CDP timeout: ${method}`)), timeout);
            commands.set(id, resolve);
            browser.stdio[3].write(JSON.stringify({ id, method, params, sessionId }) + "\0", (error) => {
                if (error) reject(new Error(`CDP write failed: ${method}`, { cause: error }));
            });
        });
        assert(!error, `${method}: ${error?.message}`);
        return result;
    } finally {
        clearTimeout(timer);
        commands.delete(id);
    }
}

const normalize = (text) => text.toLowerCase().replace(/[^a-z0-9]/g, "");

function visibleText(png) {
    const mask = spawnSync("magick", ["png:-", "-alpha", "off", "-colorspace", "gray", "-threshold", "32%", "-negate", "png:-"], {
        input: png, timeout: 5000,
    });
    assert.equal(mask.status, 0, mask.stderr?.toString());
    const { error, status, stdout, stderr } = spawnSync("tesseract", ["stdin", "stdout", "--psm", "11", "tsv"], {
        input: mask.stdout, encoding: "utf8", timeout: 5000,
        // One OCR worker avoids contention with Chromium's software renderer.
        env: { ...process.env, OMP_THREAD_LIMIT: "1" },
    });
    assert.ifError(error);
    assert.equal(status, 0, stderr);
    const lines = new Map();
    for (const row of stdout.trim().split("\n").slice(1)) {
        const [level, page, block, paragraph, line, , x, y, width, height, , text] = row.split("\t");
        if (level !== "5" || !text) continue;
        const key = [page, block, paragraph, line].join("/");
        if (!lines.has(key)) lines.set(key, []);
        lines.get(key).push({ text, x: Number(x), y: Number(y), width: Number(width), height: Number(height) });
    }
    // Top to bottom, so that a control is found before text about it further down.
    return [...lines.values()].sort(([a], [b]) => a.y - b.y);
}

// The drawing's hood and stand are the only pixels of this colour.
const WOOD = "#4a3426";
// A whole drawing of the default tank, 30 cm long and 20 cm high, with a hood
// and a stand adding 0.08 and 0.1 of the tank's height, is this many times as
// wide as it is high.
const DRAWING_RATIO = (30 / 20) / (1 + 0.08 + 0.1);

// The wood-coloured regions of `png` that are separated by columns without
// wood, as boxes, keeping those big enough to be a drawing.
function woodRegions(png) {
    const width = png.readUInt32BE(16);
    const { status, stdout, stderr } = spawnSync("magick", [
        "png:-", "-fuzz", "2%", "-fill", "black", "+opaque", WOOD, "-fill", "white", "-opaque", WOOD,
        "-depth", "8", "gray:-",
    ], { input: png, timeout: 5000, maxBuffer: 1 << 26 });
    assert.equal(status, 0, stderr?.toString());
    const height = stdout.length / width;
    const regions = [];
    let region;
    for (let x = 0; x < width; x++) {
        let top = height, bottom = -1;
        for (let y = 0; y < height; y++) {
            if (stdout[y * width + x]) {
                top = Math.min(top, y);
                bottom = y;
            }
        }
        if (bottom < 0) {
            region = undefined;
            continue;
        }
        if (!region) regions.push(region = { x, right: x, top, bottom });
        Object.assign(region, { right: x, top: Math.min(region.top, top), bottom: Math.max(region.bottom, bottom) });
    }
    return regions.map(({ x, right, top, bottom }) => ({ x, y: top, width: right - x + 1, height: bottom - top + 1 }))
        .filter(({ width, height }) => width > 60 && height > 40);
}

// The drawing's pixels on a screenshot, which must show it whole.
function drawingPixels(lines, label) {
    const boxes = woodRegions(lines.png);
    assert.equal(boxes.length, 1, `${label}: expected one tank drawing`);
    return cropDrawing(lines.png, boxes[0]);
}

function cropDrawing(png, box) {
    const { status, stdout } = spawnSync("magick", [
        "png:-", "-crop", `${box.width}x${box.height}+${box.x}+${box.y}`, "+repage", "-depth", "8", "rgb:-",
    ], { input: png, timeout: 5000, maxBuffer: 1 << 26 });
    assert.equal(status, 0);
    return { box, pixels: stdout };
}

function clockOf(lines) {
    for (const line of lines) {
        const text = line.map((word) => word.text).join(" ");
        const match = text.match(/\bDay\s*(\d+)(?:\s*[·•.:-]\s*|\s+)([01]\d|2[0-3])\s*:\s*00\b/i);
        if (match) return `${match[1]}:${match[2]}`;
    }
}

// Hours since day 0, 00:00, on the visible clock, and how the clock shows such an hour.
function hourOf(lines, label) {
    const clock = clockOf(lines);
    assert(clock, `${label}: no clock in view`);
    const [day, hour] = clock.split(":").map(Number);
    return day * 24 + hour;
}
const clockAt = (hour) => `Day ${Math.floor(hour / 24)} ${String(hour % 24).padStart(2, "0")}:00`;

function checkClockParsing() {
    const fromText = (...lines) => clockOf(lines.map((line) => line.split(" ").map((text) => ({ text }))));
    assert.equal(fromText("Day 12 · 01: 00"), "12:01");
    assert.equal(fromText("Tank Simulation Day3-01:00 seed 42"), "3:01");
    assert.equal(fromText("Day 12", "Temperature 01:00"), undefined);
    assert.equal(fromText("Day 12 · 24:00", "Day 12 · 14:01"), undefined);
}

// Capture two frames at the same simulated hour to isolate ambient motion.
async function sameClockPair({ page, canvasText }, label, waitMs) {
    const capture = async () => Buffer.from((await page("Page.captureScreenshot", {
        optimizeForSpeed: true,
    })).data, "base64");
    const attempted = [];
    for (let attempt = 0; attempt < 12; attempt++) {
        assert.deepEqual(errors, [], `${label}: browser errors`);
        const started = Date.now();
        const a = await capture();
        const rest = waitMs - (Date.now() - started);
        if (rest > 0) await delay(rest);
        const b = await capture();
        const hour = clockOf(await canvasText(a));
        const later = clockOf(await canvasText(b));
        attempted.push([hour, later]);
        if (hour && hour === later) {
            await writeFile(join(screenshots, `${label}-a.png`), a);
            await writeFile(join(screenshots, `${label}-b.png`), b);
            return { clock: hour, a, b };
        }
        await delay(150);
    }
    assert.fail(`${label}: could not capture two frames at the same simulated hour: ${JSON.stringify(attempted)}`);
}

// How many bytes differ between two drawings of the same size.
function difference(a, b, label) {
    assert.deepEqual([a.box.width, a.box.height], [b.box.width, b.box.height], `${label}: the drawing changed size`);
    let count = 0;
    for (let index = 0; index < a.pixels.length; index++) count += a.pixels[index] !== b.pixels[index];
    return count;
}

// The share of pixels where some colour channel moved by at least 24 of 255
// between two drawings of the same size, and where those pixels sit on
// average across the drawing's width.
function strongChange(a, b, label) {
    assert.deepEqual([a.box.width, a.box.height], [b.box.width, b.box.height], `${label}: the drawing changed size`);
    let count = 0, x = 0;
    for (let index = 0; index < a.pixels.length; index += 3) {
        let most = 0;
        for (let channel = 0; channel < 3; channel++) {
            most = Math.max(most, Math.abs(a.pixels[index + channel] - b.pixels[index + channel]));
        }
        if (most < 24) continue;
        count++;
        x += (index / 3) % a.box.width;
    }
    const pixels = a.pixels.length / 3;
    return { share: count / pixels, x: count && x / count / a.box.width };
}

// Locate rendered canvas controls without adding test hooks to the application.
function find(lines, label) {
    for (const line of lines) {
        for (let i = 0; i < line.length; i++) {
            let text = "";
            for (const word of line.slice(i)) {
                text += normalize(word.text);
                if (text === normalize(label)) {
                    return {
                        x: (line[i].x + word.x + word.width) / 2,
                        y: word.y + word.height / 2,
                        height: word.height,
                    };
                }
            }
        }
    }
}

// Poll `expression` until it is truthy or `ms` pass; returns its last value.
async function waitFor(page, expression, ms) {
    const deadline = Date.now() + ms;
    for (;;) {
        const { result } = await page("Runtime.evaluate", { expression, returnByValue: true });
        if (result.value || Date.now() > deadline) return result.value;
        await delay(100);
    }
}

const startupText = 'document.getElementById("startup").textContent';

// `script` runs before the page's own scripts; `started: false` skips waiting for the app.
async function openPage(width, height, prefix = "", { script, started = true, reduceMotion = false } = {}) {
    const size = `${width}x${height}`;
    const mobile = width < 720 || height < 500;
    const short = height < 500;
    const scale = 2.6;
    const downloads = join(workspace, prefix + size);
    await mkdir(downloads);
    await cdp("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: downloads, eventsEnabled: true });
    const { targetId } = await cdp("Target.createTarget", { url: "about:blank" });
    const { sessionId } = await cdp("Target.attachToTarget", { targetId, flatten: true });
    const page = (method, params) => cdp(method, params, sessionId);
    for (const domain of ["Page", "Runtime", "Log"]) await page(domain + ".enable");
    // Run `expression` on the page and return its value.
    const evaluate = async (expression) =>
        (await page("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true })).result.value;
    // Collect what the page would speak in `spoken`.
    const listen = () => evaluate(`
        window.spoken = [];
        speechSynthesis.speak = (utterance) => spoken.push(utterance.text);
        undefined;
    `);
    const toggleSpeech = () => evaluate('document.getElementById("tank-speech").click()');
    // The text on a screenshot, without the page's own above the canvas.
    const canvasText = async (png) => {
        const top = await evaluate('document.getElementById("tank-canvas").getBoundingClientRect().top');
        return visibleText(png).filter(([word]) => word.y >= top * scale);
    };
    // Swipes and the pointer's resting place follow the new size.
    const resize = (newWidth, newHeight) => {
        [width, height] = [newWidth, newHeight];
        return page("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: scale, mobile });
    };
    await resize(width, height);
    await page("Emulation.setTouchEmulationEnabled", { enabled: mobile });
    await page("Page.setInterceptFileChooserDialog", { enabled: true });
    if (reduceMotion) {
        await page("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
    }
    if (script) await page("Page.addScriptToEvaluateOnNewDocument", { source: script });
    await page("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/` });
    await cdp("Target.activateTarget", { targetId });
    const ready = () => waitFor(page, `document.querySelector("#tank-settings:not([hidden])")
        ? [innerWidth, innerHeight, devicePixelRatio, navigator.maxTouchPoints > 0]
        : document.getElementById("startup").textContent.startsWith("Tank Simulation could not")
            && document.getElementById("startup").textContent`, 8000);
    if (started) assert.deepEqual(await ready(), [width, height, Math.fround(scale), mobile], `${size}: no start`);

    async function screenshot(state, labels, swipe = 0) {
        let lines;
        for (let attempt = 0; attempt < 12; attempt++) {
            assert.deepEqual(errors, [], `${size} ${state}: browser errors`);
            const { data } = await page("Page.captureScreenshot");
            const png = Buffer.from(data, "base64");
            await writeFile(join(screenshots, `${size}-${prefix}${state}.png`), png);
            lines = await canvasText(png);
            lines.png = png;
            if (labels.every((label) => find(lines, label))) return lines;
            if (swipe && attempt % 3 === 2) await scroll(swipe);
            await delay(180);
        }
        assert.fail(`${size} ${state}: expected ${labels.join(", ")}; saw ${lines.map(
            (line) => line.map((word) => word.text).join(" "),
        ).join(" | ")}`);
    }

    // Swipe up by `swipe` times about half the window, or down when negative.
    async function scroll(swipe) {
        const clamp = (y) => Math.max(0.45, Math.min(0.82, y));
        const start = swipe > 0 ? 0.82 : 0.45;
        const end = clamp(start - swipe * 0.48);
        // The landscape care form's inputs occupy the left side and can
        // capture a drag that starts inside them.
        const x = short ? width * 0.78 : Math.min(width * 0.35, 125);
        await touch("touchStart", x, height * start);
        for (let step = 1; step <= 6; step++) {
            await touch("touchMove", x, height * clamp(start + (end - start) * step / 6));
            await delay(25);
        }
        // Scroll areas keep moving at the pointer's speed over its last 0.1 s
        // after release, by an amount that depends on frame timing. Hold the
        // finger still first so each swipe scrolls exactly its own length.
        for (let hold = 0; hold < 3; hold++) {
            await delay(80);
            await touch("touchMove", x, height * end);
        }
        await touch("touchEnd");
    }

    const touch = (type, x, y) => page("Input.dispatchTouchEvent", {
        type, touchPoints: x === undefined ? [] : [{ x, y }],
    });
    async function click(lines, label) {
        const point = find(lines, label);
        assert(point, `${size}: missing control ${label}`);
        const x = point.x / scale;
        const y = point.y / scale;
        if (mobile) {
            await touch("touchStart", x, y);
            await touch("touchEnd");
        } else {
            // Arrive first, as a real pointer does; a press far from the last
            // position can read as a drag that scrolls the page.
            await page("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
            await delay(50);
            for (const type of ["mousePressed", "mouseReleased"]) {
                await page("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
            }
        }
        await delay(150);
    }

    // A hovered button is too light to read, so move the pointer off it.
    async function unhover() {
        if (!mobile) await page("Input.dispatchMouseEvent", { type: "mouseMoved", x: 5, y: height - 5 });
    }

    // Click a control that is already in view, then wait for `labels`.
    async function tap(label, state, labels, swipe = 0) {
        await click(await screenshot(`before-${state}`, [label]), label);
        await unhover();
        return screenshot(state, labels, swipe);
    }

    async function key(key, extra = {}) {
        for (const type of ["keyDown", "keyUp"]) {
            await page("Input.dispatchKeyEvent", { type, key, ...extra });
        }
    }

    async function load(lines, file) {
        const opened = new Promise((resolve) => fileChooserListeners.set(sessionId, resolve));
        try {
            await click(lines, "Load JSON");
            const backendNodeId = await Promise.race([
                opened,
                delay(5000, undefined, { ref: false, signal: stop.signal }),
            ]);
            assert(backendNodeId, `${size}: Load JSON did not open the file picker`);
            await page("DOM.setFileInputFiles", { backendNodeId, files: [file] });
        } finally {
            fileChooserListeners.delete(sessionId);
        }
    }

    async function download(lines, label, file) {
        downloadComplete = false;
        await click(lines, label);
        for (let attempt = 0; attempt < 30 && !downloadComplete; attempt++) await delay(100);
        assert(downloadComplete, `${size}: ${label} did not complete`);
        return readFile(join(downloads, file), "utf8");
    }

    async function close() {
        await cdp("Target.closeTarget", { targetId });
        assert.deepEqual(errors, [], `${size}: browser errors`);
    }

    return { size, mobile, short, scale, downloads, page, evaluate, listen, toggleSpeech, canvasText, resize, screenshot, scroll, click, unhover, tap, key, load, download, close, ready };
}

const shown = '!document.getElementById("problem").hidden && document.getElementById("problem").textContent';

// Dismiss the error banner with a key or the pointer; focus must move to `target`, not get lost.
async function dismissProblem({ size, page, evaluate, key }, how, target) {
    const [x, y] = await evaluate(`(() => {
        const button = document.querySelector("#problem button");
        if (${how !== "click"}) button.focus();
        const { x, y, width, height } = button.getBoundingClientRect();
        return [x + width / 2, y + height / 2];
    })()`);
    if (how === "click") {
        for (const type of ["mousePressed", "mouseReleased"]) {
            await page("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
        }
    } else if (how === "Enter") {
        await key("Enter", { code: "Enter", windowsVirtualKeyCode: 13, text: "\r" });
    } else {
        await key(" ", { code: "Space", windowsVirtualKeyCode: 32, text: " " });
    }
    const gone = await waitFor(page, 'document.getElementById("problem").hidden', 1000);
    assert(gone, `${size}: Dismiss by ${how} left the error on screen`);
    const focus = await evaluate("document.activeElement.id || document.activeElement.tagName");
    assert.equal(focus, target, `${size}: Dismiss by ${how} lost the keyboard focus`);
}

// The page explains itself when WebAssembly is missing and when loading is slow.
async function startup(width, height) {
    let p = await openPage(width, height, "startup-", { script: "delete globalThis.WebAssembly", started: false });
    const missing = await waitFor(p.page, `${startupText}.includes("needs WebAssembly") && ${startupText}`, 5000);
    assert(missing, `${p.size}: no message without WebAssembly`);
    await p.screenshot("no-wasm", ["WebAssembly"]);
    await p.close();

    // Synthetic events keep the console clean.
    const fail = (message) => p.evaluate(`dispatchEvent(new ErrorEvent("error", { message: "${message}" }))`);
    let release;
    holdWasm = new Promise((resolve) => { release = resolve; });
    p = await openPage(width, height, "startup-slow-", { started: false });
    try {
        const slow = await waitFor(p.page, `${startupText}.startsWith("Still loading") && ${startupText}`, 15000);
        assert(slow, `${p.size}: no note on a slow start`);
        await p.screenshot("note", ["Still loading"]);
        // The startup message covers the page under the banner, which must still take a real click.
        for (const how of ["click", "Enter", "Space", undefined]) {
            await fail("early");
            assert(await waitFor(p.page, `${shown} && !document.getElementById("startup").hidden`, 1000),
                `${p.size}: no error over the startup message`);
            if (how) await dismissProblem(p, how, "tank-canvas");
        }
        await p.evaluate('document.querySelector("#problem button").focus()');
    } finally {
        release();
        holdWasm = undefined;
    }
    assert.deepEqual(await p.ready(), [width, height, Math.fround(p.scale), p.mobile]);
    // The last error is still open with the keyboard on Dismiss, where startup must leave it.
    assert.equal(await p.evaluate(`${shown} && document.activeElement.textContent`), "Dismiss",
        `${p.size}: the end of startup took the keyboard from Dismiss`);
    await dismissProblem(p, "Enter", "tank-speech");

    // A message too long for the banner opens at its first line.
    await fail("long failure ".repeat(100));
    const [above, top, overflow] = await p.evaluate(`(() => {
        const problem = document.getElementById("problem");
        const [box, text] = [problem, problem.firstElementChild].map((element) => element.getBoundingClientRect());
        return [box.top - text.top, problem.scrollTop, problem.scrollHeight - problem.clientHeight];
    })()`);
    assert(overflow > 0, `${p.size}: the long error fits, so it does not test scrolling`);
    assert(above <= 1 && top === 0, `${p.size}: a long error starts ${above} px above its banner, scrolled ${top} px`);
    await dismissProblem(p, "click", "tank-speech");

    // Errors after startup stay on screen until dismissed.
    await fail("ResizeObserver loop limit exceeded");
    assert.equal(await waitFor(p.page, shown, 200), false, `${p.size}: a layout notice shows as an error`);
    for (const [event, text, how] of [
        ['dispatchEvent(new ErrorEvent("error", { message: "test failure" }))', "test failure", "Enter"],
        ['dispatchEvent(new PromiseRejectionEvent("unhandledrejection", { promise: Promise.resolve(), '
            + 'reason: new Error("test rejection") }))', "test rejection", "Space"],
        ['document.getElementById("tank-canvas").dispatchEvent(new Event("webglcontextlost"))', "WebGL context lost",
            "click"],
    ]) {
        await p.evaluate(event);
        const problem = await waitFor(p.page, shown, 1000);
        assert(problem && problem.includes(text) && problem.includes("JIT"), `${p.size}: ${text} not shown: ${problem}`);
        await p.screenshot("problem-" + normalize(text), ["Start tank"], 1);
        await dismissProblem(p, how, "tank-speech");
    }
    await p.close();
    console.log(`${p.size}: startup and error messages passed`);
}

// Tab from the page into the simulation, hear its controls and return through Speech settings.
async function keyboard({ size, page, evaluate, listen, key }) {
    await listen();
    await evaluate('document.getElementById("tank-speech").focus()');
    await key(" ", { code: "Space", windowsVirtualKeyCode: 32, text: " " });
    for (let index = 0; index < 2; index++) await key("Tab", { code: "Tab", windowsVirtualKeyCode: 9 });
    const focus = 'document.getElementById("tank-speech").checked && document.activeElement.id';
    assert.equal(await waitFor(page, focus, 1000), "tank-canvas", `${size}: Tab did not reach the simulation`);
    let heard;
    for (let index = 0; index < 16 && !heard; index++) {
        await key("Tab", { code: "Tab", windowsVirtualKeyCode: 9 });
        heard = await waitFor(page, 'spoken.some((text) => text.includes("Speech settings"))', 500);
    }
    assert(heard, `${size}: Speech settings was not announced: ${await waitFor(page, "spoken.join(' | ')", 0)}`);
    await key("Enter", { code: "Enter", windowsVirtualKeyCode: 13 });
    assert.equal(await waitFor(page, 'document.activeElement.id === "tank-speech" && "tank-speech"', 1000),
        "tank-speech", `${size}: Speech settings did not return focus to the checkbox`);
}

// Start tank plays at once. Pause, the speed, the clock and quick care are in
// view with nothing opened, quick care reaches the running tank, and Pause holds it.
async function autostart(p) {
    const { size, mobile, screenshot, click, tap } = p;
    const inView = ["Pause", "1 hour/s", "Feed 0.02 g", "5 shrimp", "Light off", "25% water change", "Air on"];
    const started = await screenshot("overview", mobile ? [...inView, "More", "More care"] : [...inView, "+1 day"]);
    if (mobile) assert(!find(started, "+1 day"), `${size}: secondary controls start open`);
    const pair = await sameClockPair(p, `${size}-autostart`, 200);
    const [a, b] = [pair.a, pair.b].map((png) => drawingPixels({ png }, `${size} autostart`));
    assert(difference(a, b, size) > 0, `${size}: the drawing did not animate after Start tank`);
    const first = hourOf(started, size);
    let later = first;
    for (let attempt = 0; attempt < 10 && later <= first; attempt++) {
        later = hourOf(await screenshot("autostart-later", ["Pause"]), size);
    }
    assert(later > first, `${size}: the clock did not advance after Start tank`);

    await click(await tap("1 hour/s", "speeds", ["1 day/s", "7 days/s"]), "1 day/s");
    await tap("Feed 0.02 g", "fed-playing", ["1 day/s", "Feed 0.02 g done at"]);
    return tap("Pause", "paused", ["Play", "Paused"]);
}

// Every quick action on the paused tank, then the hour that runs them.
async function quickCare(p, paused) {
    const { size, mobile, screenshot, click, tap, unhover } = p;
    const before = drawingPixels(paused, `${size} before quick care`);
    const hour = hourOf(paused, size);
    await tap("Feed 0.02 g", "quick-feed", ["Feed 0.02 g queued for the next hour", "Press Play"]);
    await tap("5 shrimp", "quick-shrimp", ["5 shrimp queued", "2 waiting"]);
    await tap("Light off", "quick-light", ["Light off queued", "3 waiting", "off next hour"]);
    // A second tap takes the first out of the queue, so the third waits in its place.
    const undone = await tap("Light on", "quick-light-undone", ["Light off undone", "Light off"]);
    assert(!find(undone, "off next hour"), `${size}: a second tap left the light change waiting`);
    await tap("Light off", "quick-light-again", ["Light off queued", "3 waiting", "off next hour"]);
    await tap("25% water change", "quick-water", ["water change soft acidic"]); // The setup water.
    let lines = await tap("Air on", "quick-air", ["Air on queued", "5 waiting"]);
    assert.equal(hourOf(lines, size), hour, `${size}: quick care moved a paused clock`);
    if (mobile) lines = await tap("More", "quick-more", ["+1 hour"]);
    await click(lines, "+1 hour");
    await unhover();
    lines = await screenshot("quick-hour", [clockAt(hour + 1), "Paused"]);
    if (mobile) await click(lines, "More");
    // Each toggle's button offers the opposite of what the status line reports.
    lines = await screenshot("quick-done", ["Air on done at", "Light on", "Light off Air on", "Air off"]);
    // All five together; drawing() checks the feed and water change cues one at a time.
    const change = strongChange(before, drawingPixels(lines, `${size} after quick care`), size);
    assert(change.share > 0.002, `${size}: quick care did not show in the drawing: ${JSON.stringify(change)}`);
    await tap("Light on", "quick-light-on", ["Light on queued", "on next hour"]);
    return hour + 1;
}

async function journey(width, height) {
    const p = await openPage(width, height);
    const { size, mobile, short, downloads, page, evaluate, resize, screenshot, click, tap, key, load, download, close } = p;
    const setup = await screenshot("setup", ["Start tank"], mobile ? 1 : 0);
    await click(setup, "Start tank");
    const hour = await quickCare(p, await autostart(p));
    if (mobile) await tap("More", "controls", ["+1 day", "Paused"]);
    const stepped = await tap("+1 day", "stepped", [clockAt(hour + 24), "Paused", "Tank care"]);
    if (mobile) {
        assert(!find(stepped, "Queue action"), `${size}: care takes space on Overview`);
        await click(stepped, "More");
        await tap("More care", "more-care", ["Grams"]);
    }
    let care = await screenshot("care", short ? ["Feed", "Grams"] : ["Feed", "Queue action"]);
    if (short) care = await screenshot("care-scroll", ["Queue action"], 1);
    let grams = 0.2;
    if (width === 390) {
        await resize(1280, 900);
        await screenshot("resize-wide", ["Water volume", "Tank care", "Queue action"]);
        await resize(width, height);
        care = await screenshot("resize-back", ["Grams", "Feed", "Queue action"]);
        await click(care, "Feed");
        await click(await screenshot("action-list", ["Water change"]), "Water change");
        await click(await screenshot("water-change", ["Percent", "Water change"]), "Water change");
        // The selected action appears once on the combo before opening, then again in its option list.
        await click(await screenshot("feed-option", ["Feed"]), "Feed");
        care = await screenshot("feed", ["Grams", "0.20"]);
        await click(care, "0.20");
        await key("a", { code: "KeyA", windowsVirtualKeyCode: 65, modifiers: 2 });
        await page("Input.insertText", { text: "0.35" });
        care = await screenshot("feed-edited", ["Queue action"]);
        grams = 0.35;
    }
    await click(care, "Queue action");
    const queued = await screenshot("queued", ["Feed queued for the next hour", "History"], short ? -1 : 0);
    if (short) await click(queued, "Dismiss");
    await click(queued, "History");
    // OCR reads the chart's legend more reliably than its heading.
    const history = await screenshot("history", ["Nitrite", mobile ? "More" : "Download JSON"]);
    assert.equal(Boolean(find(history, "Queue action")), !mobile, `${size}: misplaced care controls`);
    let saveControls = history;
    if (mobile) {
        const scrolled = await screenshot("history-scroll", ["Shrimp", "Events"], 1);
        await click(scrolled, "Events");
        const events = await screenshot("events", ["More", "Tank events"]);
        await click(events, "More");
        saveControls = await screenshot("save-controls", ["Download JSON", "+1 day"]);
    }
    const save = JSON.parse(await download(saveControls, "Download JSON", "tank-save.json"));
    const saved = await screenshot("saved", ["+1 day"]);
    const file = join(downloads, "tank-save.json");
    assert.deepEqual(save.queued_actions, [{ Feed: { grams } }]);
    const { hardware, animal } = save.state;
    assert.equal(hardware.light.photoperiod_hours, 6, `${size}: Light on did not restore the photoperiod`);
    assert.deepEqual([hardware.aeration.enabled, hardware.aeration.intensity], [true, 0.4], `${size}: air is off`);
    assert(animal.adult.count > 0 && animal.adult.count <= 5, `${size}: ${animal.adult.count} adult shrimp`);
    await click(saved, "+1 day");
    let advanced = await screenshot("advanced", [clockAt(hour + 48), "Load JSON"]);
    if (!mobile) {
        await click(await screenshot("care-feed", ["Feed", "Load JSON"]), "Feed");
        await click(await screenshot("care-actions", ["Water change"]), "Water change");
        advanced = await pickHardShrimp(p, "soft acidic");
        await click(advanced, "Overview");
        await tap("25% water change", "quick-picked", ["water change hard shrimp"]);
    }
    await load(advanced, file);
    // A loaded tank waits for Play, which needs nothing opened.
    const loaded = await screenshot("loaded", ["Save loaded", clockAt(hour + 24), "Play", "Paused", "Describe tank"]);
    if (!mobile) {
        assert(find(loaded, "moderate") && !find(loaded, "hard shrimp"), `${size}: loading kept the old water`);
    }
    if (width === 390) {
        await evaluate('document.getElementById("tank-speech").focus()');
        await key("Tab", { code: "Tab", windowsVirtualKeyCode: 9 });
        await key("End", { code: "End", windowsVirtualKeyCode: 35 });
        const zoom = await evaluate(
            '[document.activeElement.id, document.activeElement.value, sessionStorage.getItem("tank-scale")]');
        assert.deepEqual(zoom, ["tank-scale", "150", "150"]);
        const enlarged = await screenshot("enlarged", ["Describe tank", "Tank care", "Play"]);
        assert(find(enlarged, "Describe tank").height > find(loaded, "Describe tank").height,
            `${size}: interface size did not magnify the canvas text`);
    }
    if (width === 844) {
        const invalid = join(downloads, "invalid.json");
        await writeFile(invalid, "{");
        await click(loaded, "More");
        await load(await screenshot("load-controls", ["Load JSON"]), invalid);
        await click(await screenshot("load-error", ["Dismiss", "EOF"], 1), "Dismiss");
        const tabs = await screenshot("dismissed", ["History"]);
        assert(!find(tabs, "Dismiss"), `${size}: message stayed visible after dismissal`);
        await click(tabs, "History");
        // History keeps its earlier scroll offset, so scroll up to its top first.
        const top = await screenshot("history-after-error", ["More", "Nitrite"], -1);
        assert(!find(top, "+1 day"), `${size}: controls stayed open after switching tabs`);
        await screenshot("history-after-error-scroll", ["Shrimp"], 1);
        await pinnedPlayback(p, clockAt(hour + 24));
    }
    if (!mobile) {
        await setupWater(p, loaded, save);
        await keyboard(p);
    }
    await close();
    console.log(`${size}: browser journey passed with zero console errors`);
}

// Below 200 logical points of height the tabs scroll with History, but playback stays in view and works.
async function pinnedPlayback({ size, evaluate, resize, screenshot, scroll, tap }, clock) {
    await resize(844, 320);
    const height = await evaluate(`(() => {
        const scale = document.getElementById("tank-scale");
        scale.value = "150";
        scale.dispatchEvent(new Event("change"));
        return document.getElementById("tank-canvas").clientHeight / 1.5;
    })()`);
    assert(height < 200, `${size}: ${height} logical points is not a short window`);
    const row = ["Play", clock, "Paused", "1 day/s", "More"];
    // The larger text leaves the earlier scroll offset far down the tab.
    for (let index = 0; index < 5; index++) await scroll(-1);
    const top = await screenshot("pinned-top", [...row, "History"], -1);
    await scroll(1);
    const scrolled = await screenshot("pinned-scrolled", row);
    assert(!find(scrolled, "History"), `${size}: History did not scroll`);
    for (const label of row) {
        const moved = Math.abs(find(scrolled, label).y - find(top, label).y);
        assert(moved <= 3, `${size}: ${label} moved ${moved} px with the content`);
    }
    await tap("Play", "pinned-playing", ["Pause", "Playing"]);
    await tap("Pause", "pinned-paused", ["Play", "Paused"]);
}

// A paused single tank at day 0: a comparison opens paused, and Keep A leaves its side A.
async function openPaused({ size, mobile, screenshot, click, tap }) {
    await click(await screenshot("setup", ["Start a comparison"], mobile ? 1 : 0), "Start a comparison");
    const opened = await screenshot("opened", ["Day 0 00:00", "Play", "Paused", "Summary"]);
    assert(!find(opened, "Feed 0.02 g"), `${size}: quick care shows for a comparison`);
    if (mobile) await click(opened, "More");
    await tap("Keep A", "kept-a", ["Kept A", "Dismiss"]);
    await tap("Dismiss", "paused", ["Day 0 00:00", "Play", "Paused"]);
    if (mobile) await click(await screenshot("close-more", ["More"]), "More");
}

// With the browser asking for reduced motion the drawing holds still while
// paused and does not animate ambient motion while playing. It is described for
// speech, changes after a day, after a quick feed and after a quick water
// change, whose cues the description names, shows a feed at the fastest speed,
// stays still when Reduce motion is unticked while paused, animates on Play,
// and freezes again on Pause.
async function drawing(width, height) {
    const p = await openPage(width, height, "drawing-", { reduceMotion: true });
    const { size, mobile, page, evaluate, listen, toggleSpeech, screenshot, click, tap, unhover, close } = p;
    await openPaused(p);
    let lines = await screenshot("start", ["Describe tank", "Reduce motion"]);
    const start = drawingPixels(lines, `${size} start`);
    await delay(400);
    const still = drawingPixels(await screenshot("still", ["Describe tank"]), `${size} still`);
    assert.equal(difference(start, still, size), 0, `${size}: the drawing moved with reduced motion`);

    // Hear Describe tank, then click it again to put away the text it shows.
    async function describe(start) {
        await listen();
        await toggleSpeech();
        await click(lines, "Describe tank");
        const heard = await waitFor(page, `spoken.find((text) => text.startsWith("${start}"))`, 1000);
        await toggleSpeech();
        await click(lines, "Describe tank");
        return heard ?? "";
    }
    assert.match(await describe("Day 0"), /^Day 0, 00:00, lights off\. Water .*Stem plants .*No shrimp\./,
        `${size}: Describe tank did not speak the description`);

    async function step(label, clock) {
        if (mobile) await tap("More", `open-${label}`, [label]);
        lines = await tap(label, `stepped-${label}`, [clock, "Paused"]);
        if (mobile) await click(lines, "More");
        lines = await screenshot(`after-${label}`, ["Describe tank", "Reduce motion"]);
        return drawingPixels(lines, `${size} after ${label}`);
    }
    const day = await step("+1 day", "Day 1 00:00");
    assert(difference(still, day, size) > 0, `${size}: the drawing did not change after a day`);

    // Each cue alone: the day before it lets the last one end, no shrimp or
    // bubbles are in the tank, and both hours compared are dark and still.
    for (const [button, start, end, cue, least, left, right] of [
        ["Feed 0.02 g", "Day 1 00:00", "Day 1 01:00", "Food sinking.", 0.0008, 0.3, 0.7],
        // Fresh water pours in left of centre.
        ["25% water change", "Day 2 01:00", "Day 2 02:00", "Fresh water swirling in.", 0.002, 0.25, 0.5],
    ]) {
        const before = start === "Day 1 00:00" ? day : await step("+1 day", start);
        // "hour" wraps to a second line on the narrowest phone.
        await tap(button, `cue-${normalize(button)}`, ["queued for the next"]);
        const changed = strongChange(before, await step("+1 hour", end), size);
        assert(changed.share > least && changed.x > left && changed.x < right,
            `${size}: ${button} alone drew no cue: ${JSON.stringify(changed)}`);
        // The description names this cue and no other.
        const heard = await describe("Day");
        assert.deepEqual(heard.match(/Food sinking\.|Fresh water swirling in\./g), [cue],
            `${size}: the description after ${button}: ${heard}`);
    }

    async function togglePlayback(tag, button, status) {
        return tap(button, `toggled-${tag}`, [status, "Describe tank", "Reduce motion"]);
    }

    async function drawingPair(label, waitMs) {
        const pair = await sameClockPair(p, `${size}-drawing-${label}`, waitMs);
        return {
            clock: pair.clock,
            a: drawingPixels({ png: pair.a }, `${size} ${label} a`),
            b: drawingPixels({ png: pair.b }, `${size} ${label} b`),
        };
    }

    // At 7 days/s the hour that feeds is painted for a single frame, too short
    // for a screenshot, so copy every frame right after the app paints it.
    async function fastFeed() {
        await step("+1 day", "Day 3 02:00");
        await click(await tap("1 hour/s", "fast-speeds", ["7 days/s"]), "7 days/s");
        await tap("Feed 0.02 g", "fast-feed", ["7 days/s", "queued for the next"]);
        await evaluate(`
            window.painted = new Set();
            requestAnimationFrame(function copy() {
                if (!painted) return;
                // The canvas is partly transparent, so copy it over the page's background.
                const canvas = document.getElementById("tank-canvas");
                const frame = Object.assign(document.createElement("canvas"),
                    { width: canvas.width, height: canvas.height });
                const context = frame.getContext("2d");
                context.fillStyle = getComputedStyle(document.body).backgroundColor;
                context.fillRect(0, 0, frame.width, frame.height);
                context.drawImage(canvas, 0, 0);
                painted.add(frame.toDataURL());
                requestAnimationFrame(copy);
            });
        `);
        await togglePlayback("fast-play", "Play", "Pause");
        await togglePlayback("fast-pause", "Pause", "Paused");
        const frames = await evaluate("(() => { const all = [...painted]; painted = null; return all; })()");
        const clocks = [];
        let before, fed;
        for (const url of frames) {
            const png = Buffer.from(url.split(",")[1], "base64");
            const clock = clockOf(visibleText(png));
            clocks.push(clock);
            if (clock === "3:02") before = png;
            if (clock === "3:03") fed = png;
            if (fed) break;
        }
        assert(before && fed, `${size}: no frame showed the hour of a feed at 7 days/s: ${clocks}`);
        await writeFile(join(screenshots, `${size}-drawing-fast-fed.png`), fed);
        const changed = strongChange(...[before, fed].map((png) => drawingPixels({ png }, `${size} fast feed`)), size);
        assert(changed.share > 0.0008 && changed.x > 0.3 && changed.x < 0.7,
            `${size}: a feed at 7 days/s drew no cue: ${JSON.stringify(changed)}`);
        await click(await tap("7 days/s", "slow-speeds", ["1 hour/s"]), "1 hour/s");
        await unhover();
        return clockOf(await screenshot("slow-again", ["1 hour/s", "Paused"]));
    }
    const resting = mobile ? "2:02" : await fastFeed();
    assert(resting, `${size}: no clock in view`);

    // Playing with Reduce motion still ticked advances simulation time without
    // animating ambient motion between simulated ticks.
    lines = await togglePlayback("reduced-play", "Play", "Pause");
    const reducedPlay = await drawingPair("reduced-playing", 300);
    assert.notEqual(reducedPlay.clock, resting, `${size}: simulation did not advance on Play`);
    assert.equal(difference(reducedPlay.a, reducedPlay.b, size), 0,
        `${size}: ambient motion ran while playing with reduced motion`);
    lines = await togglePlayback("reduced-pause", "Pause", "Paused");

    // Unticking Reduce motion while paused keeps the drawing still.
    await click(lines, "Reduce motion");
    await unhover();
    const pausedBefore = drawingPixels(await screenshot("unreduced-paused", ["Reduce motion"]),
        `${size} unreduced paused`);
    await delay(400);
    const pausedAfter = drawingPixels(await screenshot("unreduced-still", ["Reduce motion"]),
        `${size} unreduced still`);
    assert.equal(difference(pausedBefore, pausedAfter, size), 0,
        `${size}: the drawing animated while paused`);

    // Clicking Play with Reduce motion unticked animates the drawing.
    lines = await togglePlayback("play", "Play", "Pause");
    const playing = await drawingPair("playing", 200);
    assert(difference(playing.a, playing.b, size) > 0,
        `${size}: the drawing did not animate while playing`);

    // Reduce motion takes effect in both directions while time keeps playing.
    async function toggleReduceMotion(label) {
        await click(lines, "Reduce motion");
        await unhover();
        const pair = await drawingPair(label, 200);
        return difference(pair.a, pair.b, size);
    }
    assert.equal(await toggleReduceMotion("ticked-while-playing"), 0,
        `${size}: ambient motion continued after Reduce motion was ticked while playing`);
    assert(await toggleReduceMotion("unticked-while-playing") > 0,
        `${size}: ambient motion did not resume after Reduce motion was unticked while playing`);

    // Clicking Pause freezes the animation again.
    lines = await togglePlayback("pause", "Pause", "Paused");
    const repausedBefore = drawingPixels(await screenshot("repaused", ["Reduce motion"]), `${size} repaused`);
    await delay(400);
    const repausedAfter = drawingPixels(await screenshot("repaused-still", ["Reduce motion"]),
        `${size} repaused still`);
    assert.equal(difference(repausedBefore, repausedAfter, size), 0,
        `${size}: the drawing kept animating after Pause`);
    await close();
    console.log(`${size}: tank drawing passed`);
}

// A replacement tank uses the water picked at setup and keeps the chosen speed.
// A save without moderate water loads with the first source it has.
async function setupWater({ downloads, screenshot, click, tap, load }, loaded, save) {
    await click(loaded, "New tank");
    await click(await screenshot("setup-again", ["soft acidic", "Replace tank"]), "soft acidic");
    await click(await screenshot("setup-water", ["hard shrimp"]), "hard shrimp");
    await click(await screenshot("setup-picked", ["hard shrimp", "Replace tank"]), "Replace tank");
    await screenshot("replaced", ["Pause", "1 day/s"]);
    const lines = await tap("25% water change", "replaced-water", ["water change hard shrimp"]);

    delete save.state.source_water_catalog.moderate;
    delete save.state.source_water_catalog.hard_shrimp;
    const file = join(downloads, "other-water.json");
    await writeFile(file, JSON.stringify(save));
    await load(lines, file);
    await screenshot("other-loaded", ["Save loaded", "Paused"]);
    await tap("25% water change", "other-water", ["water change ro like queued"]);
}

// Pick hard shrimp water in Tank care, where `current` is selected.
async function pickHardShrimp({ screenshot, click }, current) {
    await click(await screenshot("care-water", [current, "Source water"]), current);
    await click(await screenshot("care-sources", ["hard shrimp"]), "hard shrimp");
    return screenshot("care-hard-shrimp", ["hard shrimp", "Load JSON"]);
}

// Words whose centres sit in a band from half a line above `label` to `below` lines under it.
function near(lines, label, below) {
    const point = find(lines, label);
    assert(point, `missing ${label}`);
    return lines.flat().filter((word) => {
        const y = word.y + word.height / 2;
        return y > point.y - point.height / 2 && y < point.y + point.height * below;
    }).map((word) => word.text).join(" ");
}

async function addWeeklyWaterChange({ size, mobile, screenshot, click, key, page }) {
    await click(await screenshot("plans", ["Side B"]), "Side B");
    await click(await screenshot("side-b", ["Feed"], mobile ? 1 : 0), "Feed");
    let lines;
    await click(await screenshot("actions", ["Water change"]), "Water change");
    lines = await screenshot("water-change", ["Percent", "25.0"], mobile ? 1 : 0);
    await click(lines, "25.0");
    await key("a", { code: "KeyA", windowsVirtualKeyCode: 65, modifiers: 2 });
    await page("Input.insertText", { text: "30" });
    await click(await screenshot("percent", ["Add rule"], mobile ? 1 : 0), "Add rule");
    lines = await screenshot("rule", ["Rule added to B"], -1);
    assert(!find(lines, "No rules yet"), `${size}: rule list stayed empty`);
}

// Hide TAN in the single tank; a comparison forked from it must show side A's TAN.
async function hideTan({ screenshot, click }) {
    await click(await screenshot("solo-overview", ["History"]), "History");
    await click(await screenshot("solo-history", ["Nitrite", "TAN"]), "TAN");
}

async function comparison(width, height) {
    const p = await openPage(width, height, "compare-");
    const { size, mobile, short, downloads, screenshot, click, load, download, close } = p;
    // Phones fold the step and file controls under More.
    async function controls(state, labels) {
        await p.unhover();
        if (!mobile) return screenshot(state, labels);
        const lines = await screenshot(state + "-toggle", ["More"], -1);
        if (labels.every((label) => find(lines, label))) return lines;
        await click(lines, "More");
        return screenshot(state, labels);
    }

    await openPaused(p);
    await click(await controls("start", ["+1 day"]), "+1 day");
    if (!mobile) await hideTan(p);
    let lines = await controls("running", ["Day 1 00:00", "Compare from here", "Paused"]);
    await click(lines, "Compare from here");
    lines = await screenshot("compared", ["Comparison started", "Summary"], short ? 1 : 0);
    // Desktop left Overview to hide TAN; phones still show what More opened.
    await click(lines, mobile ? "More" : "Overview");
    // A proportionally clipped box can still have the correct aspect ratio.
    // Use the canvas height and comparison column width to check both dimensions.
    const canvasHeight = await p.evaluate('document.getElementById("tank-canvas").clientHeight');
    const maxHeight = Math.max(90, Math.min(300, canvasHeight * 0.3));
    const sidebar = width >= 720 && canvasHeight >= 500 ? 262 : 0;
    const columnWidth = (width - sidebar - 16 /* panel margins */ - 16 /* column gap */) / 2;
    const expectedWidth = Math.max(20 * 1.5, Math.min(columnWidth, maxHeight * DRAWING_RATIO)) * p.scale;
    const expectedHeight = expectedWidth / DRAWING_RATIO;
    const complete = (sides) => sides.length === 2
        && Math.abs(sides[0].width - sides[1].width) <= 2
        && Math.abs(sides[0].height - sides[1].height) <= 2
        && sides.every((side) =>
            Math.abs(side.width - expectedWidth) <= 4 && Math.abs(side.height - expectedHeight) <= 4
            && Math.abs(side.width - side.height * DRAWING_RATIO) <= 4);
    lines = await screenshot("compared-overview", ["Describe tank"]);
    let sides = woodRegions(lines.png);
    for (let attempt = 1; short && !complete(sides) && attempt <= 4; attempt++) {
        await p.scroll(0.5);
        await delay(300);
        lines = await screenshot(`compared-overview-${attempt}`, []);
        sides = woodRegions(lines.png);
    }
    assert(complete(sides), `${size}: expected two complete drawings near `
        + `${expectedWidth.toFixed(1)}×${expectedHeight.toFixed(1)} px: ${JSON.stringify(sides)}`);
    if (short) lines = await screenshot("compared-tabs", ["Care plans"], -1);
    if (mobile) await click(lines, "Care plans");
    await addWeeklyWaterChange(p);
    for (const [step, count] of [["+7 days", 4], ["+1 day", 2]]) {
        for (let index = 0; index < count; index++) {
            await click(await controls(`run-${index}-${step}`, [step, "Paused"]), step);
        }
    }
    lines = await controls("ran", ["Day 31 00:00", "Paused"]);
    await click(lines, "Summary");
    lines = await screenshot("summary", ["Water changed", "Food added"], mobile ? 1 : 0);
    const changed = near(lines, "Water changed", width < 440 ? 3.5 : 0.6);
    assert.match(changed, /\+ ?\d/, `${size}: summary shows no water change difference: ${changed}`);
    await click(lines, "History");
    lines = await screenshot("history", ["Side B is dashed", "Nitrite"]);
    if (!mobile) {
        // Clicking a legend entry speaks its state before the click toggles it.
        await p.listen();
        await p.toggleSpeech();
        await click(lines, "A · TAN");
        const heard = await waitFor(p.page, 'spoken.find((text) => text.startsWith("A · TAN"))', 1000);
        assert.equal(heard, "A · TAN: checked checkbox", `${size}: the single tank's hidden TAN hid side A's`);
        await p.toggleSpeech();
    }
    for (const type of mobile ? [] : ["mouseMoved", "mouseWheel", "mouseWheel", "mouseWheel"]) {
        await p.page("Input.dispatchMouseEvent", { type, x: 500, y: 600, deltaX: 0, deltaY: 400 });
        await delay(100);
    }
    for (const chart of mobile ? ["Temperature", "Shrimp count"] : []) {
        await screenshot(`chart-${chart}`, [chart], 1);
    }
    lines = await screenshot("care-actions", ["Care actions", "B care"], mobile ? 1 : 0);
    await click(lines, "Events");
    await screenshot("events", ["Events since day 1", "Tank events"]);

    lines = await controls("save", ["Download comparison", "Download CSV"]);
    const file = JSON.parse(await download(lines, "Download comparison", "tank-comparison.json"));
    const clocks = file.sides.map(({ save }) => [save.state.environment.day, save.state.environment.hour_of_day]);
    assert.deepEqual(clocks, [[31, 0], [31, 0]], `${size}: sides stopped at different hours`);
    assert.deepEqual(file.sides[1].rules, [{
        action: { WaterChangePercent: { percent: 30, source_profile_id: "soft_acidic" } }, // The setup water.
        every_days: 7, at_hour: 0, from_day: 1,
    }]);
    assert.equal(file.sides[0].totals.water_changed_l, 0);
    assert(file.sides[1].totals.water_changed_l > 0, `${size}: B changed no water`);
    const csv = (await download(lines, "Download CSV", "tank-comparison.csv")).trim().split("\n");
    assert.match(csv[0], /^hour,day,side,tan_mg_n_per_l,/);
    assert.deepEqual(csv.slice(-2).map((row) => row.split(",").slice(0, 3).join()), ["744,31,A", "744,31,B"]);

    await click(lines, "+1 day");
    lines = await controls("advanced", ["Day 32 00:00", "Load JSON"]);
    if (!mobile) {
        await click(lines, "Overview");
        await click(await controls("motion-play", ["Play", "1 hour/s", "Reduce motion"]), "Play");
        await controls("motion-playing", ["Pause"]);

        for (const playing of [true, false]) {
            if (!playing) {
                await click(await controls("motion-pause", ["Pause"]), "Pause");
                await controls("motion-paused", ["Paused"]);
            }
            const label = `${size}-compare-${playing ? "playing" : "paused"}`;
            const pair = await sameClockPair(p, label, 300);
            const [a, b] = [pair.a, pair.b].map((png) => {
                const boxes = woodRegions(png);
                assert(complete(boxes), `${label}: expected two complete drawings`);
                return boxes.map((box) => cropDrawing(png, box));
            });
            for (const [index, side] of ["A", "B"].entries()) {
                const changed = difference(a[index], b[index], `${label} side ${side}`);
                assert.equal(changed > 0, playing, `${label}: unexpected motion on side ${side}`);
            }
        }
        lines = await controls("motion-tested", ["Load JSON"]);
    }
    await load(lines, join(downloads, "tank-comparison.json"));
    await screenshot("loaded", ["Comparison loaded", "Day 31 00:00"], -1);
    await click(await controls("keep", ["Keep B"]), "Keep B");
    lines = await controls("kept", ["Kept B", "Compare from here", "Download JSON"]);
    const kept = JSON.parse(await download(lines, "Download JSON", "tank-save.json"));
    assert.deepEqual(kept, file.sides[1].save, `${size}: Keep B did not keep side B`);

    if (!mobile) {
        // Water picked in Tank care stays selected through a comparison whose kept side offers it.
        await click(await pickHardShrimp(p, "moderate"), "Compare from here");
        await click(await screenshot("compared-hard-shrimp", ["Comparison started", "Keep A"]), "Keep A");
        await click(await screenshot("kept-hard-shrimp", ["Kept A", "25% water change"]), "25% water change");
        await screenshot("queued-hard-shrimp", ["water change hard shrimp queued"]);
    }

    // Where B does not offer the water that A selected, Keep B selects one that it does.
    file.sides[1].rules = [];
    delete file.sides[1].save.state.source_water_catalog.moderate;
    const other = join(downloads, "other-water.json");
    await writeFile(other, JSON.stringify(file));
    await load(await controls("load-other-water", ["Load JSON"]), other);
    await screenshot("other-water", ["Comparison loaded"], -1);
    await click(await controls("keep-other-water", ["Keep B"]), "Keep B");
    lines = await controls("kept-other-water", ["Kept B"]);
    if (mobile) await click(lines, "More");
    await click(await screenshot("quick-other-water", ["25% water change"]), "25% water change");
    await screenshot("queued-other-water", ["water change hard shrimp queued"]);
    await close();
    console.log(`${size}: comparison journey passed with zero console errors`);
}

// Play to day 180 at the fastest speed and report the longest gap between frames,
// for a comparison and, as a baseline, a single tank.
async function measure(compare) {
    const p = await openPage(1280, 900, compare ? "measure-compare-" : "measure-single-");
    const { screenshot, click, page, evaluate, close } = p;
    const start = compare ? "Start a comparison" : "Start tank";
    await click(await screenshot("setup", [start]), start);
    if (compare) await addWeeklyWaterChange(p);
    await click(await screenshot("speed", ["1 hour/s"]), "1 hour/s");
    await click(await screenshot("speeds", ["7 days/s"]), "7 days/s");
    if (compare) await click(await screenshot("play", ["Play"]), "Play"); // A new tank already plays.
    await page("Input.dispatchMouseEvent", { type: "mouseMoved", x: 5, y: 895 });
    const frames = { slowest: 0, long: 0, count: 0 };
    let day = 0;
    for (let window = 0; window < 120 && day < 180; window++) {
        const [slowest, long, count] = await evaluate(`new Promise((resolve) => {
            let last = performance.now(), slowest = 0, long = 0, count = 0;
            const end = last + 4000;
            requestAnimationFrame(function tick(now) {
                slowest = Math.max(slowest, now - last);
                long += now - last > 50;
                count++;
                last = now;
                if (now < end) requestAnimationFrame(tick);
                else resolve([slowest, long, count]);
            });
        })`);
        Object.assign(frames, { slowest: Math.max(frames.slowest, slowest), long: frames.long + long, count: frames.count + count });
        const lines = await screenshot("playing", ["Playing"]);
        day = Number(lines.flat().map((word) => word.text).join(" ").match(/Day (\d+)/)?.[1] ?? 0);
    }
    assert(day >= 180, `comparison reached only day ${day}`);
    await click(await screenshot("playing", ["Pause"]), "Pause");
    await close();
    console.log(`180-day ${compare ? "comparison" : "single tank"} at 7 days/s: slowest frame ${frames.slowest.toFixed(1)} ms, `
        + `${frames.long} of ${frames.count} frames over 50 ms, reached day ${day}`);
}

try {
    checkClockParsing();
    workspace = await mkdtemp(join(screenshots, ".browser-"));
    server.listen(0, "127.0.0.1");
    await once(server, "listening", { signal: stop.signal });
    launchBrowser();
    // Allow cold Chromium startup before applying the regular command deadline.
    await cdp("Browser.getVersion", {}, undefined, 20_000);
    await startup(390, 844);
    const viewports = sizes.length ? sizes : ["1280x900", "360x780", "390x844", "412x915", "844x390", "915x412"];
    for (const visit of [journey, drawing]) {
        for (const size of viewports) {
            assert.match(size, /^\d+x\d+$/);
            await visit(...size.split("x").map(Number));
        }
    }
    for (const size of sizes.length ? sizes : ["1280x900", "390x844", "844x390"]) {
        await comparison(...size.split("x").map(Number));
    }
    if (measuring) {
        await measure(false);
        await measure(true);
    }
} catch (error) {
    if (!stop.signal.aborted) throw error;
    console.error(stop.signal.reason.message);
} finally {
    const serverClosed = new Promise((resolve) => server.close(resolve));
    server.closeAllConnections();
    try {
        if (browser) {
            const exited = () => Promise.race([browserExit, delay(2000, false, { ref: false })]);
            browser.stdio[3].write(JSON.stringify({ id: ++nextId, method: "Browser.close" }) + "\0");
            if (!await exited()) {
                signalBrowser("SIGTERM");
                await exited();
            }
            signalBrowser("SIGKILL");
            assert(await exited(), "Chromium did not exit after SIGKILL");
        }
    } finally {
        await serverClosed;
        if (workspace) await rm(workspace, { recursive: true, maxRetries: 10, retryDelay: 50 });
    }
}
