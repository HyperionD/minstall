import type english from "../../locales/en.json";
import { createI18n } from "./index";

// Import only UI data. Cargo embeds the backend messages separately.
const names = import.meta.glob<string>("../../locales/*.json", { eager: true, import: "name" });
const ui = import.meta.glob<typeof english.ui>("../../locales/*.json", { eager: true, import: "ui" });

export const { catalogs, languages, readPreference, resolveLanguage } = createI18n(
  Object.fromEntries(Object.entries(ui).map(([path, messages]) => [
    path, { name: names[path], ui: messages },
  ])),
);
