import en from "./en.ts";
import de from "./de.ts";
import zh from "./zh.ts";

export type Language = "en" | "de" | "zh";
export type Preference = Language | "auto";
export const catalogs: Record<Language, typeof en> = { en, de, zh };
const storageKey = "minstall.language";

export function resolveLanguage(preference: Preference, system: string): Language {
  if (preference !== "auto") return preference;
  const primary = system.toLowerCase().split(/[-_.]/)[0];
  return primary === "zh" || primary === "de" ? primary : "en";
}

export function readPreference(): Preference {
  try {
    const value = localStorage.getItem(storageKey);
    if (value === "zh" || value === "de" || value === "en") return value;
  } catch {
    // Storage can be disabled by the WebView.
  }
  return "auto";
}

export function savePreference(value: Preference) {
  try {
    if (value === "auto") localStorage.removeItem(storageKey);
    else localStorage.setItem(storageKey, value);
  } catch {
    // Keep the selection for this session.
  }
}
