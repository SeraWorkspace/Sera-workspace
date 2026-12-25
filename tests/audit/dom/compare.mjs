const LAYOUT = new Set(["box", "shape", "pixels"]);

const shown = (key) => {
  const [, tag, cls, idx, , text] = key.split("|");
  const name = [tag, cls && `.${cls.split(" ")[0]}`, idx && `[${idx}]`].filter(Boolean).join("");

  return text ? `${name} "${text.slice(0, 40)}"` : name;
};

export class Scene {
  constructor(entries) {
    this.items = new Map(entries);
  }

  diff(next) {
    const effect = new Effect();

    for (const [key, props] of this.items) {
      const after = next.items.get(key);

      if (!after) {
        effect.removed.add(key);
        continue;
      }

      for (const [name, value] of Object.entries(props)) {
        if (after[name] !== value) {
          effect.change(key, name, value, after[name]);
        }
      }
    }

    for (const key of next.items.keys()) {
      if (!this.items.has(key)) {
        effect.added.add(key);
      }
    }

    return effect;
  }
}

export class Effect {
  constructor() {
    this.added = new Set();
    this.removed = new Set();
    this.changed = new Map();
  }

  change(key, name, from, to) {
    if (!this.changed.has(key)) {
      this.changed.set(key, new Map());
    }

    this.changed.get(key).set(name, [from, to]);
  }

  get empty() {
    return !this.added.size && !this.removed.size && !this.changed.size;
  }

  touches(key, name) {
    return (
      this.added.has(key) ||
      this.removed.has(key) ||
      this.changed.get(key)?.has(name) ||
      false
    );
  }

  summary(limit = 4) {
    const parts = [
      ...[...this.removed].map((key) => `- ${shown(key)}`),
      ...[...this.added].map((key) => `+ ${shown(key)}`),
      ...[...this.changed].flatMap(([key, props]) =>
        [...props].map(([name, [from, to]]) => {
          const values = LAYOUT.has(name) && name !== "box" ? "" : ` ${from} -> ${to}`;

          return `${shown(key)} ${name}${values}`;
        }),
      ),
    ];

    const more = parts.length > limit ? ` (+${parts.length - limit} more)` : "";

    return parts.slice(0, limit).join("; ").slice(0, 400) + more;
  }

  lostIn(final, others) {
    const elsewhere = (key, name) => others.some((other) => other.touches(key, name));

    for (const [key, props] of this.changed) {
      const after = final.items.get(key);

      for (const [name, [, wanted]] of props) {
        if (LAYOUT.has(name) || elsewhere(key, name)) {
          continue;
        }

        if (!after || after[name] !== wanted) {
          return `${shown(key)} ${name} should be ${wanted}, is ${after?.[name] ?? "gone"}`;
        }
      }
    }

    for (const key of this.added) {
      if (!final.items.has(key) && !elsewhere(key, "")) {
        return `${shown(key)} disappeared`;
      }
    }

    for (const key of this.removed) {
      if (final.items.has(key) && !elsewhere(key, "")) {
        return `${shown(key)} came back`;
      }
    }

    return null;
  }
}

export class Tally {
  constructor() {
    this.checked = {};
    this.findings = [];
    this.records = {};
  }

  holds(variant, name, metric, problem) {
    this.checked[metric] = (this.checked[metric] ?? 0) + 1;

    if (problem) {
      this.findings.push({ variant, case: name, metric, value: 0, note: String(problem).slice(0, 600) });
    }
  }
}
