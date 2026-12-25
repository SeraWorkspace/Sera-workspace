import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { chromium } from "playwright-core";

import { Scene } from "./compare.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const ORIGIN = "http://audit.invalid/";
const VIEWPORT = { width: 1000, height: 700 };
const PAGE_TIMEOUT = 30_000;

const script = (name) => readFileSync(join(HERE, name), "utf8");

const at = (gesture) => async (page) => {
  const target = await page.evaluate(() => window.__target());

  if (target) {
    await gesture(page, ...target);
  }
};

const drag = async (page, x, y) => {
  await page.mouse.move(x - 40, y - 30);
  await page.mouse.down();
  await page.mouse.move(x + 40, y + 30, { steps: 3 });
};

const GESTURES = {
  hover: at((page, x, y) => page.mouse.move(x, y, { steps: 2 })),

  wheel: at(async (page, x, y) => {
    await page.mouse.move(x, y);
    await page.mouse.wheel(0, -240);
  }),

  drag: at(drag),

  shift_drag: at(async (page, x, y) => {
    await page.keyboard.down("Shift");
    await drag(page, x, y);
  }),

  shift_click: at(async (page, x, y) => {
    await page.keyboard.down("Shift");
    await page.mouse.click(x, y);
  }),
};

export class Browser {
  static async open(executablePath) {
    const chrome = await chromium.launch({
      executablePath,
      args: ["--use-gl=swiftshader", "--enable-unsafe-swiftshader", "--force-device-scale-factor=1"],
    });

    const browser = new Browser(chrome);

    await browser.renew();

    return browser;
  }

  constructor(chrome) {
    this.chrome = chrome;
    this.html = "";
    this.errors = [];
    this.visits = 0;
  }

  async renew() {
    await this.context?.close();

    this.context = await this.chrome.newContext({ viewport: VIEWPORT });
    this.page = await this.context.newPage();

    this.page.setDefaultTimeout(PAGE_TIMEOUT);
    this.page.on("pageerror", (error) => this.errors.push(error.message));

    await this.context.addInitScript(script("clock.js"));
    await this.context.addInitScript(script("capture.js"));

    await this.context.route("**/*", (route) => this.serve(route));
  }

  serve(route) {
    if (!route.request().url().startsWith(ORIGIN)) {
      return route.abort();
    }

    return route.fulfill({ body: this.html, contentType: "text/html; charset=utf-8" });
  }

  async draw(html, gesture = "") {
    this.html = html;
    this.errors = [];
    this.visits += 1;

    try {
      await this.page.goto(ORIGIN + this.visits, { waitUntil: "load" });
      await this.page.evaluate(() => window.__settle());

      if (gesture) {
        await GESTURES[gesture](this.page);
        await this.page.evaluate(() => window.__settle());
      }

      const entries = await this.page.evaluate(() => window.__capture());

      if (gesture) {
        await this.page.mouse.up();
        await this.page.keyboard.up("Shift");
        await this.page.mouse.move(0, 0);
      }

      return { scene: new Scene(entries), errors: [...this.errors] };
    } catch (error) {
      await this.renew();

      return { scene: new Scene([]), errors: [], crash: error.message.split("\n")[0] };
    }
  }

  knows(gesture) {
    return gesture === "" || gesture in GESTURES;
  }

  close() {
    return this.chrome.close();
  }
}
