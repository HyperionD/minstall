import type english from "../../locales/en.json";

const storageKey = "minstall.language";

function format(template: string, values: Record<string, unknown>) {
  // Replace placeholders once, even if a filename contains braces or dollar signs.
  return template.replace(/\{(\w+)\}/g, (_, key) => String(values[key]));
}

function messages(ui: typeof english.ui) {
  return {
    ...ui,
    sending: (sent: string, total: string) => format(ui.sending, { sent, total }),
    saveFailed: (error: unknown) => format(ui.saveFailed, { error }),
    removeFailed: (error: unknown) => format(ui.removeFailed, { error }),
    installedName: (label: string, name: string) => format(ui.installedName, { label, name }),
    transferredName: (label: string, name: string) => format(ui.transferredName, { label, name }),
    used: (used: string, total: string) => format(ui.used, { used, total }),
    free: (available: string) => format(ui.free, { available }),
  };
}

export function createI18n(files: Record<string, Pick<typeof english, "name" | "ui">>) {
  const catalogs: Record<string, ReturnType<typeof messages>> = Object.create(null);
  const languages = Object.entries(files).map(([path, { name, ui }]) => {
    const code = path.slice(path.lastIndexOf("/") + 1, -5);
    catalogs[code] = messages(ui);
    return { code, name };
  });

  function resolveLanguage(preference: string, system: string) {
    if (preference !== "auto" && catalogs[preference]) return preference;
    const parts = system.split(/[.@]/)[0].replace(/_/g, "-").toLowerCase().split("-");
    while (parts.length) {
      const tag = parts.join("-");
      const match = languages.find(({ code }) => code.toLowerCase() === tag);
      if (match) return match.code;
      parts.pop();
    }
    return "en";
  }

  function readPreference() {
    try {
      const value = localStorage.getItem(storageKey);
      if (value && catalogs[value]) return value;
    } catch {
      // Storage can be disabled by the WebView.
    }
    return "auto";
  }

  return { catalogs, languages, readPreference, resolveLanguage };
}

export function savePreference(value: string) {
  try {
    if (value === "auto") localStorage.removeItem(storageKey);
    else localStorage.setItem(storageKey, value);
  } catch {
    // Keep the selection for this session.
  }
}
