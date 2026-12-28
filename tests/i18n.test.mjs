import { activity } from "../src/i18n/activity.ts";
import test from "node:test";
import assert from "node:assert/strict";
import { catalogs, readPreference, resolveLanguage, savePreference } from "../src/i18n/index.ts";

test("system locale, regional variants and explicit overrides", () => {
  for (const [locale, expected] of [
    ["zh-Hant-TW", "zh"], ["DE_at", "de"], ["en-US", "en"], ["fr", "en"], ["", "en"],
  ]) {
    assert.equal(resolveLanguage("auto", locale), expected);
    assert.equal(resolveLanguage("de", locale), "de");
  }
});

test("saved selection, reset, invalid data and blocked storage", () => {
  const values = new Map();
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    value: {
      getItem: key => values.get(key),
      setItem: (key, value) => values.set(key, value),
      removeItem: key => values.delete(key),
    },
  });
  values.set("minstall.language", "invalid");
  assert.equal(readPreference(), "auto");
  savePreference("zh");
  assert.equal(readPreference(), "zh");
  savePreference("auto");
  assert.equal(values.size, 0);
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true, get() { throw new Error("blocked"); },
  });
  savePreference("de");
  assert.equal(readPreference(), "auto");
  delete globalThis.localStorage;
});

test("catalogs have the same keys and preserve user data", () => {
  for (const messages of Object.values(catalogs)) {
    assert.deepEqual(Object.keys(messages).sort(), Object.keys(catalogs.en).sort());
    const filename = "表盘 {name} Ä.bin";
    assert.ok(activity.selected(filename).includes(filename));
    assert.ok(messages.transferredName(messages.face, filename).includes(filename));
  }
});
