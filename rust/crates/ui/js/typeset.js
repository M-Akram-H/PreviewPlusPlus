// Puts rendered notes on the page, with their math and diagrams.
//
// MathJax and Mermaid are large, so each is loaded the first time a note needs it.

const scripts = new Map();

function load(path) {
  // A preview for file managers has them in the page.
  if (document.querySelector(`script[data-path="${path}"]`)) return Promise.resolve();
  if (!scripts.has(path)) {
    scripts.set(path, new Promise((resolve, reject) => {
      const script = document.createElement("script");
      script.src = path;
      script.onload = resolve;
      script.onerror = () => reject(new Error(`${path} is missing`));
      document.head.append(script);
    }));
  }
  return scripts.get(path);
}

// Typing changes one formula at a time. The others come from here.
const formulas = new Map();
const pictures = new Map();
const MAX_KEPT = 2000;

function keep(cache, key, value) {
  if (cache.size > MAX_KEPT) cache.clear();
  cache.set(key, value);
  return value;
}

async function loadMathJax() {
  if (!window.MathJax) {
    window.MathJax = { startup: { typeset: false }, svg: { fontCache: "none" }, options: { enableMenu: false } };
  }
  await load("/vendor/mathjax-tex-svg.js");
  await window.MathJax.startup.promise;
  if (!document.getElementById("MJX-SVG-styles")) document.head.append(window.MathJax.svgStylesheet());
}

/** The picture of a formula, or nothing if that is impossible. */
async function pictureOf(source, display) {
  const key = `${display}${source}`;
  try {
    const formula = formulas.get(key)
      ?? keep(formulas, key, await window.MathJax.tex2svgPromise(source, { display }));
    return formula.cloneNode(true);
  } catch (error) {
    console.error(error);
  }
}

// MathJax remembers the labels of all formulas it has seen, also of those from before a change.
// So those of a note are drawn together and from scratch, first the ones that give labels.
const GIVES_LABEL = /\\label\b/;
const MENTIONS_LABEL = /\\(?:eq)?ref\b/;
let labelled = Promise.resolve();

const isLabelled = (source) => GIVES_LABEL.test(source) || MENTIONS_LABEL.test(source);

/** `places` are elements with the source of their formula and whether it has lines of its own. */
function drawLabelled(places) {
  const isGiver = ([, source]) => GIVES_LABEL.test(source);
  const ordered = [...places.filter(isGiver), ...places.filter((place) => !isGiver(place))];
  const draw = async () => {
    window.MathJax.texReset();
    for (const [place, source, display] of ordered) {
      place.replaceChildren(await window.MathJax.tex2svgPromise(source, { display }));
    }
  };
  // One note after the other, so that they do not mix up their labels.
  labelled = labelled.then(draw).catch(console.error);
  return labelled;
}

async function typesetMath(root) {
  // Those with a picture are done.
  const all = [...root.querySelectorAll(".math-inline, .math-display")]
    .filter((place) => !place.firstElementChild)
    .map((place) => [place, place.textContent, place.classList.contains("math-display")]);
  if (all.length === 0) return;
  await loadMathJax();
  const withLabels = all.filter(([, source]) => isLabelled(source));
  if (withLabels.length > 0) await drawLabelled(withLabels);
  for (const [place, source, display] of all.filter((place) => !withLabels.includes(place))) {
    const picture = await pictureOf(source, display);
    if (picture) place.replaceChildren(picture);
  }
}

// What a place shows, because lists use their rows again for something else.
const shown = new WeakMap();
// For so many milliseconds the page may stand still to draw pictures.
const MAX_BUSY = 12;

/** Lets the page show what it has so far and take what was typed. */
const breathe = () => new Promise((resolve) => {
  requestAnimationFrame(() => setTimeout(resolve));
  // Covered windows get hardly any frames.
  setTimeout(resolve, 30);
});

/** Draws the LaTeX in the `data-latex` of all elements below `root`, a few at a time. */
export async function drawPictures(root) {
  const waiting = [];
  const withLabels = [];
  let hasNewLabels = false;
  for (const place of root.querySelectorAll("[data-latex]")) {
    const source = place.dataset.latex;
    const display = place.dataset.inline === undefined;
    const key = `${display}${source}`;
    if (isLabelled(source)) withLabels.push([place, source, display]);
    if (shown.get(place) === key) continue;
    shown.set(place, key);
    const known = formulas.get(key);
    place.replaceChildren(...(known ? [known.cloneNode(true)] : []));
    if (isLabelled(source)) hasNewLabels = true;
    else if (!known) waiting.push([place, source, display, key]);
  }
  if (waiting.length === 0 && !hasNewLabels) return;
  await breathe();
  await loadMathJax();
  if (hasNewLabels) await drawLabelled(withLabels.filter(([place]) => place.isConnected));
  let start = performance.now();
  for (const [place, source, display, key] of waiting) {
    if (performance.now() - start > MAX_BUSY) {
      await breathe();
      start = performance.now();
    }
    // It may be gone or have become something else in the meantime.
    const isWanted = () => place.isConnected && shown.get(place) === key;
    const picture = isWanted() && await pictureOf(source, display);
    if (picture && isWanted()) place.replaceChildren(picture);
  }
}

/** Draws everything in the note editor that is not text. What was drawn before is there at once. */
export function dress(editor, dark) {
  for (const drawing of [drawPictures(editor), typesetMath(editor), drawDiagrams(editor, dark)]) {
    drawing.catch(console.error);
  }
}

let drawn = 0;

let isDark = false;

async function loadMermaid(dark) {
  isDark = dark;
  await load("/vendor/mermaid.min.js");
  const theme = dark ? "dark" : "neutral";
  window.mermaid.initialize({ startOnLoad: false, securityLevel: "strict", suppressErrorRendering: true, theme });
}

let workshop;

/**
 * Where Mermaid puts a diagram while it draws. Without such a place it uses the page itself, and
 * the whole app jumps for every picture. It is as large as the window, but takes no room and is
 * not seen. Not `display: none`, because Mermaid measures its texts.
 */
function placeToDraw() {
  if (!workshop) {
    workshop = document.createElement("div");
    workshop.setAttribute("aria-hidden", "true");
    Object.assign(workshop.style, { position: "fixed", inset: "0", contain: "strict", visibility: "hidden" });
  }
  if (!workshop.isConnected) document.body.append(workshop);
  return workshop;
}

/** The picture of a diagram. Throws if Mermaid does not understand it. */
async function diagramOf(source, dark) {
  const key = `${dark}${source}`;
  const draw = async () => (await window.mermaid.render(`diagram-${++drawn}`, source, placeToDraw())).svg;
  return pictures.get(key) ?? keep(pictures, key, await draw());
}

/** Where Mermaid gave up: a line, counted from 1, or 0 if it does not say. */
function lineOf(error) {
  return error?.hash?.loc?.first_line ?? Number(/line (\d+)/.exec(error?.message)?.[1] ?? 0);
}

/** `null` if Mermaid understands a diagram. Otherwise the line at which it gave up, or 0. */
export async function judgeDiagram(source) {
  await loadMermaid(isDark);
  try {
    await window.mermaid.parse(source);
    // Some mistakes only show when it is drawn. The picture is kept, so nothing is done twice.
    await diagramOf(source, isDark);
    return null;
  } catch (error) {
    return lineOf(error);
  }
}

// Below the diagram that is being written, its last picture stays until there is a new one.
const lastPictures = new WeakMap();
const writing = new WeakMap();
// A new picture for every letter would be restless.
const WRITING_PAUSE = 250;
const SEARCH_PAUSE = 120;

async function drawBelow(root, place, dark) {
  const source = place.textContent;
  const figure = document.createElement("figure");
  figure.className = "diagram old";
  figure.innerHTML = lastPictures.get(root) ?? "";
  place.replaceWith(figure);
  const turn = (writing.get(root) ?? 0) + 1;
  writing.set(root, turn);
  if (!pictures.has(`${dark}${source}`)) await new Promise((resolve) => setTimeout(resolve, WRITING_PAUSE));
  if (writing.get(root) !== turn) return;
  try {
    const svg = await diagramOf(source, dark);
    if (writing.get(root) !== turn) return;
    lastPictures.set(root, svg);
    figure.innerHTML = svg;
    figure.className = "diagram";
  } catch {
    // It is not finished. The bar at the lower edge says what is missing.
  }
}

async function drawDiagrams(root, dark) {
  const places = [...root.querySelectorAll("pre.diagram")];
  if (places.length === 0) return;
  // So that it is there at once, and nothing jumps.
  const below = places.filter((place) => place.parentElement?.className === "diagram-below");
  const drawings = below.map((place) => {
    const known = pictures.get(`${dark}${place.textContent}`);
    if (known) lastPictures.set(root, known);
    return async () => drawBelow(root, place, dark);
  });
  await loadMermaid(dark);
  for (const draw of drawings) draw().catch(console.error);
  for (const place of places.filter((place) => !below.includes(place))) {
    const figure = document.createElement("figure");
    figure.className = "diagram";
    try {
      figure.innerHTML = await diagramOf(place.textContent, dark);
    } catch (error) {
      const line = lineOf(error);
      figure.className = "diagram problem";
      figure.title = error.message;
      figure.textContent = root.closest?.(".editor")
        ? "This diagram cannot be drawn yet. Click here to see why."
        : `This diagram cannot be drawn. There is a mistake${line ? ` near its line ${line}` : ""}.`;
    }
    place.replaceWith(figure);
  }
}

const turns = new WeakMap();

/** Says whether what was started for an element is still wanted. A newer call overtakes an older one. */
function takeTurn(element) {
  const turn = (turns.get(element) ?? 0) + 1;
  turns.set(element, turn);
  return () => turns.get(element) === turn;
}

/**
 * Draws the Mermaid in the `data-mermaid` of all elements below `root`, one at a time.
 * What is known is there at once, and nothing shows a picture of something else.
 */
export async function drawSmallDiagrams(root, dark) {
  const isLatest = takeTurn(root);
  const isWanted = () => isLatest() && root.isConnected;
  const waiting = [];
  for (const place of root.querySelectorAll("[data-mermaid]")) {
    const source = place.dataset.mermaid;
    const key = `${dark}${source}`;
    // The page uses its elements again for something else.
    if (shown.get(place) === key) continue;
    const known = pictures.get(key);
    place.innerHTML = known ?? "";
    if (known) {
      shown.set(place, key);
    } else {
      shown.delete(place);
      waiting.push([place, source, key]);
    }
  }
  if (waiting.length === 0) return;
  // Pictures of diagrams take their time, so they wait until the search is written.
  await new Promise((resolve) => setTimeout(resolve, SEARCH_PAUSE));
  if (!isWanted()) return;
  await loadMermaid(dark);
  for (const [place, source, key] of waiting) {
    if (!isWanted()) return;
    try {
      const picture = await diagramOf(source, dark);
      if (!isWanted()) return;
      place.innerHTML = picture;
      shown.set(place, key);
    } catch (error) {
      console.error(error);
    }
    await breathe();
  }
}

// Replaces only the blocks that changed, so that nothing flickers or jumps while typing.
function update(container, content) {
  const before = [...container.childNodes];
  const after = [...content.childNodes];
  let start = 0;
  while (start < before.length && start < after.length && before[start].isEqualNode(after[start])) start++;
  let end = 0;
  while (
    end < before.length - start && end < after.length - start
    && before[before.length - 1 - end].isEqualNode(after[after.length - 1 - end])
  ) end++;
  const next = before[before.length - end] ?? null;
  for (const node of before.slice(start, before.length - end)) node.remove();
  for (const node of after.slice(start, after.length - end)) container.insertBefore(node, next);
}

/** Every block of code says its language and can be copied. */
function addCodeTools(root) {
  for (const code of root.querySelectorAll("pre.code")) {
    const block = document.createElement("div");
    block.className = "code-block";
    code.before(block);
    const language = document.createElement("span");
    language.className = "code-language";
    language.textContent = code.dataset.language ?? "";
    const button = document.createElement("button");
    button.type = "button";
    button.className = "copy-code";
    button.title = "Copy code";
    button.setAttribute("aria-label", "Copy code");
    block.append(code, language, button);
  }
}

/** Shows `html`, which the server has sanitised. A newer call overtakes an older one. */
export async function show(container, html, dark) {
  const isWanted = takeTurn(container);
  const draft = document.createElement("template");
  draft.innerHTML = html;
  const results = await Promise.allSettled([typesetMath(draft.content), drawDiagrams(draft.content, dark)]);
  for (const result of results) if (result.status === "rejected") console.error(result.reason);
  addCodeTools(draft.content);
  if (isWanted()) update(container, draft.content);
}
