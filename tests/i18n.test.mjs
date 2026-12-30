import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { activity } from "../src/i18n/activity.ts";
import { createI18n, savePreference } from "../src/i18n/index.ts";

const dir = new URL("../locales/", import.meta.url);
const files = Object.fromEntries(readdirSync(dir).filter(name => name.endsWith(".json"))
  .map(name => [name, JSON.parse(readFileSync(new URL(name, dir), "utf8"))]));
const { catalogs, readPreference, resolveLanguage } = createI18n(files);

test("system locale, regional variants and explicit overrides", () => {
  for (const code of Object.keys(catalogs)) {
    assert.equal(resolveLanguage("auto", code), code);
  }
  // Test parent matching separately so adding e.g. fr-CA remains valid.
  const base = createI18n(Object.fromEntries(
    Object.entries(files).filter(([file]) => !file.includes("-"))
  ));
  for (const [locale, expected] of [
    ["zh-Hant-TW", "zh"], ["DE_at", "de"], ["en-US", "en"], ["fr-CA", "fr"], ["es_MX.UTF-8", "es"], ["zz", "en"], ["", "en"],
  ]) {
    assert.equal(base.resolveLanguage("auto", locale), expected);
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
  for (const code of Object.keys(catalogs)) {
    savePreference(code);
    assert.equal(readPreference(), code);
  }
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

test("every locale has a name, all messages and the original placeholders", () => {
  const tokens = text => (text.match(/\{[^{}]+\}/g) ?? []).sort();
  for (const [file, catalog] of Object.entries(files)) {
    assert.match(file, /^[a-z]{2,3}(-[a-zA-Z0-9]+)*\.json$/);
    assert.notEqual(file, "auto.json");
    assert.ok(catalog.name.trim(), file);
    for (const section of ["ui", "backend"]) {
      const source = files["en.json"][section];
      assert.deepEqual(Object.keys(catalog[section]).sort(), Object.keys(source).sort(), file);
      for (const [key, text] of Object.entries(catalog[section])) {
        const path = [file, section, key].join(".");
        assert.ok(text.trim(), path);
        assert.deepEqual(tokens(text), tokens(source[key]), path);
      }
    }
  }
});

test("a new file registers a regional language without a code change", () => {
  const extra = { ...files["en.json"], name: "Test" };
  const registry = createI18n({ ...files, "zz-ZZ.json": extra });
  assert.equal(registry.resolveLanguage("auto", "zz_ZZ.UTF-8"), "zz-ZZ");
  assert.equal(registry.resolveLanguage("zz-ZZ", "de"), "zz-ZZ");
  assert.equal(registry.resolveLanguage("auto", "zz-AA"), "en");
});
