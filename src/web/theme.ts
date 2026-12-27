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
