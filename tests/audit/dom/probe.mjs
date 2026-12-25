import { spawn } from "node:child_process";
import { createInterface } from "node:readline";

import { Browser } from "./browser.mjs";
import { Tally } from "./compare.mjs";

const PLACEBO = "<script>window.__placebo = 1;</script>";
const SOURCE = "source";

const withPlacebo = (html) => {
  const at = html.lastIndexOf("</body>");

  return html.slice(0, at) + PLACEBO + html.slice(at);
};

const fresh = (after, before) => after.errors.filter((error) => !before.errors.includes(error));

class Probe {
  constructor(browser) {
    this.browser = browser;
    this.tally = new Tally();
    this.bases = new Map();
  }

  async base(gesture) {
    if (!this.bases.has(gesture)) {
      this.bases.set(gesture, await this.browser.draw(this.html, gesture));
    }

    return this.bases.get(gesture);
  }

  async start({ variant, html }) {
    this.variant = variant;
    this.html = html;
    this.bases.clear();

    const base = await this.base("");
    const again = await this.browser.draw(html);
    const drift = base.scene.diff(again.scene);

    this.usable = !base.crash && drift.empty;

    this.tally.holds(
      variant,
      "base",
      "effect.stable",
      base.crash ?? (drift.empty ? null : `two loads differ: ${drift.summary()}`),
    );

    const placebo = await this.browser.draw(withPlacebo(html));
    const seen = base.scene.diff(placebo.scene);

    this.tally.holds(
      variant,
      "placebo",
      "effect.control",
      seen.empty ? null : `a script that does nothing was counted as an effect: ${seen.summary()}`,
    );
  }

  async rewrite({ case: name, html }) {
    const { scene } = await this.base("");
    const after = await this.browser.draw(html);
    const gap = scene.diff(after.scene);

    this.tally.holds(this.variant, name, "effect.errors", after.crash ?? after.errors[0]);
    this.tally.holds(this.variant, name, "effect.same_picture", gap.empty ? null : gap.summary());
  }

  async method(entry) {
    const { case: name, shows, html } = entry;

    if (shows === SOURCE) {
      await this.rewrite(entry);
      return;
    }

    if (!this.browser.knows(shows)) {
      this.tally.holds(this.variant, name, "effect.visible", `unknown gesture \`${shows}\``);
      return;
    }

    const before = await this.base(shows);
    const after = await this.browser.draw(html, shows);
    const errors = fresh(after, before);
    const effect = before.scene.diff(after.scene);

    this.tally.holds(this.variant, name, "effect.errors", after.crash ?? errors[0]);

    this.tally.holds(
      this.variant,
      name,
      "effect.visible",
      effect.empty ? `nothing drawn changes${shows ? ` on ${shows}` : ""}` : null,
    );
  }

  async chain({ case: name, steps, html }) {
    const { scene } = await this.base("");
    const effects = [];

    for (const step of steps) {
      const alone = await this.browser.draw(step.html);

      effects.push([step.name, scene.diff(alone.scene)]);
    }

    const final = await this.browser.draw(html);

    const lost = effects
      .map(([step, effect]) => {
        const others = effects.filter(([, other]) => other !== effect).map(([, other]) => other);
        const missing = effect.lostIn(final.scene, others);

        return missing && `\`${step}\`: ${missing}`;
      })
      .filter(Boolean);

    this.tally.holds(this.variant, name, "effect.chain", final.crash ?? lost[0]);
  }

  async setting({ case: name, expected, html }) {
    const called = await this.browser.draw(expected);
    const passed = await this.browser.draw(html);
    const gap = called.scene.diff(passed.scene);

    this.tally.holds(
      this.variant,
      name,
      "effect.setting",
      passed.crash ?? (gap.empty ? null : `method -> parameter: ${gap.summary()}`),
    );
  }

  async take(entry) {
    if (entry.kind === "base") {
      await this.start(entry);
      return;
    }

    if (this.usable) {
      await this[entry.kind](entry);
    }
  }
}

const [exe, family, depth, chrome] = process.argv.slice(2);

const browser = await Browser.open(chrome);
const probe = new Probe(browser);

const feed = spawn(exe, ["--pages", family, depth], { stdio: ["ignore", "pipe", "ignore"] });
const ended = new Promise((done) => feed.on("close", done));

try {
  for await (const line of createInterface({ input: feed.stdout })) {
    if (line.trim()) {
      await probe.take(JSON.parse(line));
    }
  }

  const code = await ended;

  console.log(code === 0 ? JSON.stringify(probe.tally) : `!the page feed ended with code ${code}`);
} finally {
  await browser.close();
}
