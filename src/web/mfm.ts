import { createElement } from "react";
import { createRoot } from "react-dom/client";
import { MfmRenderer, type MfmEmojis } from "mfm-renderer/react";
import "mfm-renderer/react/style.css";

for (const section of document.querySelectorAll<HTMLElement>("[data-emoji-map]")) {
  const emojis: MfmEmojis = JSON.parse(section.dataset.emojiMap ?? "{}");
  for (const element of section.querySelectorAll("[data-mfm]")) {
    const text = element.textContent ?? "";
    createRoot(element).render(
      createElement(MfmRenderer, {
        text,
        emojis,
        domain: "misskey.io",
        emojiStyle: "native",
        advancedMfm: false,
        animatedMfm: false,
      }),
    );
  }
}
