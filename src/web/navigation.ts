const settingsReturnKey = "sopi-settings-return";

function settingsDestination(link: HTMLAnchorElement): string {
  if (link.getAttribute("aria-current") !== "page") {
    const current = location.pathname + location.search + location.hash;
    const secure = location.protocol === "https:" ? "; Secure" : "";
    document.cookie = `${settingsReturnKey}=${encodeURIComponent(current)}; Path=/; SameSite=Lax${secure}`;
    return link.href;
  }

  const prefix = `${settingsReturnKey}=`;
  const saved = document.cookie
    .split(";")
    .map((cookie) => cookie.trim())
    .find((cookie) => cookie.startsWith(prefix));
  if (saved) {
    try {
      const url = new URL(decodeURIComponent(saved.slice(prefix.length)), location.origin);
      if (url.origin === location.origin && url.pathname !== "/settings") return url.href;
    } catch {
      // Fall back to the home link if the cookie is malformed.
    }
  }
  return link.href;
}

document.addEventListener("click", (event) => {
  if (
    event.defaultPrevented ||
    event.button !== 0 ||
    event.metaKey ||
    event.ctrlKey ||
    event.shiftKey ||
    event.altKey ||
    !(event.target instanceof Element)
  )
    return;

  const link = event.target.closest<HTMLAnchorElement>("a[data-replace-navigation]");
  if (!link || link.target || link.origin !== location.origin) return;
  event.preventDefault();
  const destination = link.hasAttribute("data-settings-toggle")
    ? settingsDestination(link)
    : link.href;
  if (destination !== location.href) location.replace(destination);
});

document.addEventListener("submit", async (event) => {
  const form = event.target;
  const button = event.submitter;
  if (
    !(form instanceof HTMLFormElement) ||
    !form.hasAttribute("data-replace-language") ||
    !(button instanceof HTMLButtonElement) ||
    button.name !== "language"
  )
    return;

  event.preventDefault();
  for (const option of form.querySelectorAll("button")) option.disabled = true;
  try {
    const response = await fetch(form.action, {
      method: "POST",
      headers: { Accept: "application/json" },
      body: new URLSearchParams({ language: button.value }),
    });
    if (response.status === 204) {
      location.replace("/settings");
      return;
    }
  } catch {
    // Allow the browser's native submission if the request fails.
  }

  for (const option of form.querySelectorAll("button")) option.disabled = false;
  form.removeAttribute("data-replace-language");
  form.requestSubmit(button);
});
