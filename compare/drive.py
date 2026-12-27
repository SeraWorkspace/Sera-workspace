import base64
from io import BytesIO

from PIL import Image

PERFORMANCE_CAVEAT = "failIfMajorPerformanceCaveat: true"

HELPERS = """
  const w = document.querySelector('.c3w'), c = w.querySelector('canvas'), b = w.getBoundingClientRect();
  const raf = () => new Promise(r => requestAnimationFrame(r));
  const pause = t => new Promise(r => setTimeout(r, t));
  let x = b.left + 300, y = b.top + 250;
  const at = () => ({bubbles: true, cancelable: true, clientX: x, clientY: y});
  const mouse = (t, el) => el.dispatchEvent(new MouseEvent(t, at()));
  const wheel = d => w.dispatchEvent(new WheelEvent('wheel', {...at(), deltaY: d}));
"""

STILLS = """async () => {""" + HELPERS + """
  const out = [];
  const shot = async () => { await raf(); await raf(); out.push(c.toDataURL()); };

  await pause(500); await shot();

  mouse('mousedown', w);
  for (let i = 0; i < 6; i++) { x += 12; y += 3; mouse('mousemove', window); await raf(); }
  out.push(c.toDataURL());
  mouse('mouseup', window); mouse('mouseleave', w);
  await pause(700); await shot();

  for (let i = 0; i < 3; i++) { wheel(-50); await raf(); }
  await pause(700); await shot();

  return out;
}"""

FRAMES = """async kind => {""" + HELPERS + """
  const gaps = [];
  let last = 0;

  await pause(300);
  if (kind === 'drag') mouse('mousedown', w);

  for (let i = 0; i < 34; i++) {
    x += i % 20 < 10 ? 4 : -4;
    y += i % 8 < 4 ? 1 : -1;
    if (kind === 'drag') mouse('mousemove', window); else wheel(i % 12 < 6 ? -50 : 50);
    const now = await raf();
    if (last && i > 8) gaps.push(now - last);
    last = now;
  }

  if (kind === 'drag') mouse('mouseup', window);

  return gaps;
}"""


def opened(browser, html):
    page = browser.new_page(viewport={"width": 1280, "height": 800})
    page.set_default_timeout(120_000)
    errors = []

    page.on("pageerror", lambda e: errors.append(str(e)[:200]))
    page.set_content(html, wait_until="load")

    return page, errors


def stills(browser, html):
    page, errors = opened(browser, html)
    urls = page.evaluate(STILLS)
    page.close()

    return [Image.open(BytesIO(base64.b64decode(u.split(",")[1]))).convert("RGB") for u in urls], errors


def frames(browser, html, kind):
    page, errors = opened(browser, html)
    gaps = page.evaluate(FRAMES, kind)
    page.close()

    return gaps, errors
