import "@fontsource/geist-sans/latin-400.css";
import "@fontsource/geist-sans/latin-500.css";
import "@fontsource/geist-sans/latin-700.css";
import "./styles/base.css";
import "./styles/home.css";
import "./styles/services.css";
import "./styles/heatmap.css";
import "./styles/genres.css";

const themes = new Set(["system", "light", "dark"]);
const themeKey = "sopi-theme";

function readTheme(): string {
  try {
    const saved = localStorage.getItem(themeKey);
    return saved && themes.has(saved) ? saved : "system";
  } catch {
    return "system";
  }
}

const theme = readTheme();
document.documentElement.dataset.theme = theme;

for (const input of document.querySelectorAll<HTMLInputElement>('input[name="theme"]')) {
  input.checked = input.value === theme;
  input.addEventListener("change", () => {
    document.documentElement.dataset.theme = input.value;
    try {
      localStorage.setItem(themeKey, input.value);
    } catch {
      // The selection still applies to this page.
    }
  });
}

if (document.querySelector("[data-mfm]")) {
  void import("./mfm");
}

if (document.querySelector("[data-chart]")) {
  void import("./charts");
}
