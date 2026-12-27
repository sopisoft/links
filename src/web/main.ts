import { loadPageContent } from "./page-content";
import "@fontsource/geist-sans/latin-400.css";
import "@fontsource/geist-sans/latin-500.css";
import "@fontsource/geist-sans/latin-700.css";
import "./styles/base.css";
import "./styles/home.css";
import "./styles/services.css";
import "./styles/heatmap.css";
import "./styles/genres.css";
import "./styles/stats.css";
import "./theme";
import "./navigation";
import "./view-transitions";

void loadPageContent().then(() => {
  if (document.querySelector("[data-mfm]")) {
    void import("./mfm");
  }
  if (document.querySelector("[data-chart]")) {
    void import("./charts");
  }
});
