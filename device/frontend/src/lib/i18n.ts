// AeroRush Cast: Korean interface without touching every component.
//
// The app keeps rendering its English text. This layer watches the page and
// swaps any text node or label attribute whose English text is in the
// dictionary (exact match, then patterns for text with values in it). The
// English original is kept per node, so switching back restores it, and when
// the app changes a label the new English text is translated again.
//
// Elements with `data-no-i18n` (and their children), inputs, code and the
// terminal are left alone.

import { KO, KO_PATTERNS } from "@/lib/i18n-ko";

export type Lang = "ko" | "en";

const KEY = "aerorush.lang";
const ATTRS = ["placeholder", "title", "aria-label", "alt"] as const;
const SKIP_TAGS = new Set([
  "SCRIPT",
  "STYLE",
  "CODE",
  "PRE",
  "TEXTAREA",
  "KBD",
  "SAMP",
]);

/** English original of each text node we changed */
const originalText = new WeakMap<Text, string>();
/** What we last wrote, to tell our own writes from the app's. Renewed on every
 * language switch, so text we restored to English is looked at again */
let written = new WeakMap<Node, string>();
let writtenAttr = new WeakMap<Element, Map<string, string>>();
const originalAttr = new WeakMap<Element, Map<string, string>>();

let current: Lang = load();
let observer: MutationObserver | null = null;

function load(): Lang {
  try {
    const saved = localStorage.getItem(KEY);
    if (saved === "ko" || saved === "en") return saved;
  } catch {}
  return "ko";
}

export function getLang(): Lang {
  return current;
}

/** Korean for an English string, or null when there is none */
export function translate(english: string): string | null {
  const trimmed = english.trim();
  if (!trimmed || !/[A-Za-z]/.test(trimmed)) return null;
  const key = trimmed.replace(/\s+/g, " ");
  let ko: string | undefined = KO[key];
  if (ko === undefined) {
    for (const [pattern, replace] of KO_PATTERNS) {
      const m = key.match(pattern);
      if (m) {
        ko = replace(...m.slice(1));
        break;
      }
    }
  }
  if (ko === undefined) return null;
  // keep the spacing around the text, which the layout may rely on
  const lead = english.match(/^\s*/)![0];
  const trail = english.match(/\s*$/)![0];
  return lead + ko + trail;
}

function skipped(el: Element | null): boolean {
  for (let e = el; e; e = e.parentElement) {
    if (SKIP_TAGS.has(e.tagName)) return true;
    if (e.hasAttribute("data-no-i18n")) return true;
    if (e.classList.contains("xterm")) return true;
  }
  return false;
}

function doText(node: Text) {
  const data = node.data;
  if (written.get(node) === data) return; // our own write
  // the app wrote new text (or this is the first look): that's the English
  originalText.set(node, data);
  if (current !== "ko" || skipped(node.parentElement)) return;
  const ko = translate(data);
  if (ko !== null && ko !== data) {
    written.set(node, ko);
    node.data = ko;
  }
}

function doAttrs(el: Element) {
  if (skipped(el)) return;
  let saved = originalAttr.get(el);
  let ours = writtenAttr.get(el);
  for (const name of ATTRS) {
    const value = el.getAttribute(name);
    if (value === null) continue;
    if (ours?.get(name) === value) continue; // our own write
    if (!saved) originalAttr.set(el, (saved = new Map()));
    saved.set(name, value);
    if (current !== "ko") continue;
    const ko = translate(value);
    if (ko !== null && ko !== value) {
      if (!ours) writtenAttr.set(el, (ours = new Map()));
      ours.set(name, ko);
      el.setAttribute(name, ko);
    }
  }
}

function walk(root: Node) {
  if (root.nodeType === Node.TEXT_NODE) return doText(root as Text);
  if (
    root.nodeType !== Node.ELEMENT_NODE &&
    root.nodeType !== Node.DOCUMENT_FRAGMENT_NODE
  )
    return;
  if (root.nodeType === Node.ELEMENT_NODE) doAttrs(root as Element);
  const it = document.createTreeWalker(
    root,
    NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT,
  );
  for (let n = it.nextNode(); n; n = it.nextNode()) {
    if (n.nodeType === Node.TEXT_NODE) doText(n as Text);
    else doAttrs(n as Element);
  }
}

/** Put every node we changed back to the app's English */
function restore(root: Node) {
  const it = document.createTreeWalker(
    root,
    NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT,
  );
  for (let n = it.nextNode(); n; n = it.nextNode()) {
    if (n.nodeType === Node.TEXT_NODE) {
      const t = n as Text;
      const en = originalText.get(t);
      if (en !== undefined && t.data !== en) {
        written.set(t, en);
        t.data = en;
      }
    } else {
      const el = n as Element;
      const saved = originalAttr.get(el);
      if (!saved) continue;
      for (const name of ATTRS) {
        const en = saved.get(name);
        if (en !== undefined && el.getAttribute(name) !== en) {
          let ours = writtenAttr.get(el);
          if (!ours) writtenAttr.set(el, (ours = new Map()));
          ours.set(name, en);
          el.setAttribute(name, en);
        }
      }
    }
  }
}

export function startI18n(root: HTMLElement = document.body) {
  document.documentElement.lang = current;
  walk(root);
  observer?.disconnect();
  observer = new MutationObserver((records) => {
    for (const r of records) {
      if (r.type === "characterData") doText(r.target as Text);
      else if (r.type === "attributes") doAttrs(r.target as Element);
      else r.addedNodes.forEach(walk);
    }
  });
  observer.observe(root, {
    subtree: true,
    childList: true,
    characterData: true,
    attributes: true,
    attributeFilter: [...ATTRS],
  });
}

export function setLang(lang: Lang, root: HTMLElement = document.body) {
  if (lang === current) return;
  current = lang;
  try {
    localStorage.setItem(KEY, lang);
  } catch {}
  document.documentElement.lang = lang;
  if (lang === "ko") {
    // what we restored to English is the app's text again
    written = new WeakMap();
    writtenAttr = new WeakMap();
    walk(root);
  } else {
    restore(root);
  }
}
